package pl.medjournal.alarm

import android.app.Activity
import android.content.ClipData
import android.content.Context
import android.content.Intent
import android.media.AudioAttributes
import android.media.MediaPlayer
import android.media.Ringtone
import android.media.RingtoneManager
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.VibrationEffect
import android.os.Vibrator
import android.os.VibratorManager
import android.provider.MediaStore
import android.provider.OpenableColumns
import android.text.format.DateFormat as AndroidDateFormat
import androidx.activity.result.ActivityResult
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.FileProvider
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import org.json.JSONObject
import java.io.File
import java.text.SimpleDateFormat
import java.util.Calendar
import java.util.Locale
import java.util.concurrent.atomic.AtomicLong

@InvokeArg
class PickSoundArgs {
    var currentUri: String? = null
    var pickerTitle: String? = null
}

@InvokeArg
class PreviewSoundArgs {
    var soundUri: String? = null
    var looping: Boolean = false
    var vibrate: Boolean = false
}

@InvokeArg
class SnoozeArgs {
    var minutes: Int = 10
}

@InvokeArg
class ShareFileArgs {
    var filePath: String? = null
    var mimeType: String? = null
    var title: String? = null
}

@InvokeArg
class SaveFileArgs {
    var sourcePath: String? = null
    var filename: String? = null
    var mimeType: String? = null
}

@TauriPlugin
class MedAlarmPlugin(private val activity: Activity) : Plugin(activity) {
    companion object {
        @Volatile
        var stopActivePreview: (() -> Unit)? = null
    }

    private val lock = Any()
    private val playbackSeq = AtomicLong(0L)
    private var previewRingtone: Ringtone? = null
    private var previewPlayer: MediaPlayer? = null
    private var previewVibrator: Vibrator? = null
    private var isLoopingPlayback: Boolean = false
    @Volatile
    private var pendingSaveSourcePath: String? = null
    @Volatile
    private var pendingSaveFilename: String = "export"
    private val previewHandler = Handler(Looper.getMainLooper())
    private val stopPreviewRunnable = Runnable { stopPreviewInternal() }
    private val keepLoopingRunnable = object : Runnable {
        override fun run() {
            // Only used on API < 28 where Ringtone.isLooping is unavailable.
            val rt: Ringtone?
            val shouldLoop: Boolean
            synchronized(lock) {
                rt = previewRingtone
                shouldLoop = isLoopingPlayback
            }
            if (!shouldLoop || rt == null) return
            try {
                if (!rt.isPlaying) {
                    rt.play()
                }
            } catch (_: Exception) {
            }
            previewHandler.postDelayed(this, 2000L)
        }
    }

    init {
        stopActivePreview = {
            playbackSeq.incrementAndGet()
            previewHandler.post { stopPreviewInternal() }
        }
    }

    private fun parseAndroidUri(raw: String?): Uri? {
        val trimmed = raw?.trim().orEmpty()
        if (trimmed.isEmpty()) return null
        if (!trimmed.startsWith("content://") &&
            !trimmed.startsWith("file://") &&
            !trimmed.startsWith("android.resource://")
        ) {
            return null
        }
        return try {
            Uri.parse(trimmed)
        } catch (_: Exception) {
            null
        }
    }

    private fun candidateSoundUris(raw: String?): List<Uri> {
        val result = mutableListOf<Uri>()
        parseAndroidUri(raw)?.let { result.add(it) }
        RingtoneManager.getDefaultUri(RingtoneManager.TYPE_ALARM)?.let { result.add(it) }
        RingtoneManager.getDefaultUri(RingtoneManager.TYPE_RINGTONE)?.let { result.add(it) }
        RingtoneManager.getDefaultUri(RingtoneManager.TYPE_NOTIFICATION)?.let { result.add(it) }
        return result.distinct()
    }

    @Command
    fun pickAlarmSound(invoke: Invoke) {
        val args = invoke.parseArgs(PickSoundArgs::class.java)
        val existingUri: Uri? = parseAndroidUri(args.currentUri)
            ?: RingtoneManager.getDefaultUri(RingtoneManager.TYPE_ALARM)

        val intent = Intent(RingtoneManager.ACTION_RINGTONE_PICKER).apply {
            putExtra(RingtoneManager.EXTRA_RINGTONE_TYPE, RingtoneManager.TYPE_ALARM)
            putExtra(RingtoneManager.EXTRA_RINGTONE_SHOW_DEFAULT, true)
            putExtra(RingtoneManager.EXTRA_RINGTONE_SHOW_SILENT, false)
            putExtra(
                RingtoneManager.EXTRA_RINGTONE_DEFAULT_URI,
                RingtoneManager.getDefaultUri(RingtoneManager.TYPE_ALARM),
            )
            if (existingUri != null) {
                putExtra(RingtoneManager.EXTRA_RINGTONE_EXISTING_URI, existingUri)
            }
            args.pickerTitle?.takeIf { it.isNotBlank() }?.let {
                putExtra(RingtoneManager.EXTRA_RINGTONE_TITLE, it)
            }
        }

        playbackSeq.incrementAndGet()
        activity.runOnUiThread {
            stopPreviewInternal()
            try {
                startActivityForResult(invoke, intent, "onSoundPicked")
            } catch (err: Exception) {
                invoke.reject("Failed to open sound picker: ${err.message}")
            }
        }
    }

    @ActivityCallback
    fun onSoundPicked(invoke: Invoke, result: ActivityResult) {
        if (result.resultCode != Activity.RESULT_OK || result.data == null) {
            invoke.resolve()
            return
        }
        val uri: Uri? = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            result.data?.getParcelableExtra(RingtoneManager.EXTRA_RINGTONE_PICKED_URI, Uri::class.java)
        } else {
            @Suppress("DEPRECATION")
            result.data?.getParcelableExtra(RingtoneManager.EXTRA_RINGTONE_PICKED_URI)
        }

        if (uri == null) {
            invoke.resolve()
            return
        }

        val title = resolveSoundTitle(uri)

        val ret = JSObject().apply {
            put("uri", uri.toString())
            put("title", title)
            put("isSystem", true)
        }
        invoke.resolve(ret)
    }

    private fun resolveSoundTitle(uri: Uri): String {
        val appCtx = activity.applicationContext
        try {
            appCtx.contentResolver.query(
                uri,
                arrayOf(MediaStore.MediaColumns.TITLE, OpenableColumns.DISPLAY_NAME),
                null,
                null,
                null,
            )?.use { cursor ->
                if (cursor.moveToFirst()) {
                    val titleIdx = cursor.getColumnIndex(MediaStore.MediaColumns.TITLE)
                    val titleVal = if (titleIdx >= 0) cursor.getString(titleIdx) else null
                    if (!titleVal.isNullOrBlank()) return titleVal
                    val nameIdx = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                    val nameVal = if (nameIdx >= 0) cursor.getString(nameIdx) else null
                    if (!nameVal.isNullOrBlank()) return nameVal
                }
            }
        } catch (_: Exception) {
        }
        return uri.lastPathSegment ?: "System alarm"
    }

    @Command
    fun previewAlarmSound(invoke: Invoke) {
        val args = invoke.parseArgs(PreviewSoundArgs::class.java)
        val uris = candidateSoundUris(args.soundUri)
        if (uris.isEmpty()) {
            invoke.resolve()
            return
        }

        // Capture a monotonic generation token synchronously so any subsequent stop/dismiss
        // immediately invalidates an in-flight start queued on another thread.
        val mySeq = playbackSeq.incrementAndGet()

        previewHandler.post {
            if (playbackSeq.get() != mySeq) {
                invoke.resolve()
                return@post
            }

            // If native foreground service is already ringing for a looping alarm, avoid double audio
            if (args.looping && MedAlarmService.currentAlarm != null) {
                invoke.resolve()
                return@post
            }

            stopPreviewInternal()
            val attrs = AudioAttributes.Builder()
                .setUsage(AudioAttributes.USAGE_ALARM)
                .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                .build()

            var lastErr: Exception? = null
            val appCtx = activity.applicationContext

            // 1. Prefer Android Ringtone API (uses system IRingtonePlayer on USAGE_ALARM stream)
            for (uri in uris) {
                if (playbackSeq.get() != mySeq) {
                    invoke.resolve()
                    return@post
                }
                try {
                    val rt = RingtoneManager.getRingtone(appCtx, uri)
                    if (rt != null) {
                        if (playbackSeq.get() != mySeq) {
                            invoke.resolve()
                            return@post
                        }
                        rt.audioAttributes = attrs
                        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
                            rt.isLooping = args.looping
                        }
                        synchronized(lock) {
                            previewRingtone = rt
                            isLoopingPlayback = args.looping
                        }
                        rt.play()
                        // If a stop raced with rt.play(), immediately silence it.
                        if (playbackSeq.get() != mySeq) {
                            stopPreviewInternal()
                            invoke.resolve()
                            return@post
                        }
                        if (args.looping) {
                            if (args.vibrate) startPreviewVibration(appCtx)
                            // Only poll isPlaying on API < 28 where rt.isLooping is unavailable.
                            if (Build.VERSION.SDK_INT < Build.VERSION_CODES.P) {
                                previewHandler.postDelayed(keepLoopingRunnable, 2000L)
                            }
                        } else {
                            previewHandler.postDelayed(stopPreviewRunnable, 3500L)
                        }
                        invoke.resolve()
                        return@post
                    }
                } catch (err: Exception) {
                    lastErr = err
                }
            }

            // 2. Fallback to MediaPlayer with guaranteed release on error/completion
            for (uri in uris) {
                if (playbackSeq.get() != mySeq) {
                    invoke.resolve()
                    return@post
                }
                var mp: MediaPlayer? = null
                try {
                    mp = MediaPlayer().apply {
                        setAudioAttributes(attrs)
                        setDataSource(appCtx, uri)
                        isLooping = args.looping
                        if (!args.looping) {
                            setOnCompletionListener { stopPreviewInternal() }
                        }
                        setOnErrorListener { _, _, _ ->
                            stopPreviewInternal()
                            true
                        }
                        prepare()
                    }
                    if (playbackSeq.get() != mySeq) {
                        releasePlayerSafely(mp)
                        invoke.resolve()
                        return@post
                    }
                    synchronized(lock) {
                        previewPlayer = mp
                        isLoopingPlayback = args.looping
                    }
                    mp.start()
                    if (args.looping) {
                        if (args.vibrate) startPreviewVibration(appCtx)
                    } else {
                        previewHandler.postDelayed(stopPreviewRunnable, 3500L)
                    }
                    invoke.resolve()
                    return@post
                } catch (err: Exception) {
                    lastErr = err
                    mp?.let { releasePlayerSafely(it) }
                }
            }

            invoke.reject("Failed to play alarm sound: ${lastErr?.message ?: "no playable sound"}")
        }
    }

    @Command
    fun stopPreviewSound(invoke: Invoke) {
        playbackSeq.incrementAndGet()
        previewHandler.post {
            stopPreviewInternal()
            invoke.resolve()
        }
    }

    @Command
    fun syncAlarms(invoke: Invoke) {
        try {
            val raw = invoke.getArgs()
            val alarmsJson = raw.getJSONArray("alarms")
            val alarms = (0 until alarmsJson.length()).map { idx ->
                StoredAlarm.fromJson(alarmsJson.getJSONObject(idx))
            }
            AlarmScheduler.syncAll(activity.applicationContext, alarms)
            invoke.resolve()
        } catch (err: Exception) {
            invoke.reject("Failed to sync native alarms: ${err.message}")
        }
    }

    @Command
    fun stopRingingAlarm(invoke: Invoke) {
        playbackSeq.incrementAndGet()
        previewHandler.post {
            stopPreviewInternal()
            MedAlarmService.stopImmediately(activity.applicationContext)
            invoke.resolve()
        }
    }

    @Command
    fun snoozeRingingAlarm(invoke: Invoke) {
        val args = invoke.parseArgs(SnoozeArgs::class.java)
        playbackSeq.incrementAndGet()
        previewHandler.post {
            stopPreviewInternal()
            val alarm = MedAlarmService.currentAlarm
            MedAlarmService.stopImmediately(activity.applicationContext)
            if (alarm != null) {
                AlarmScheduler.scheduleSnooze(activity.applicationContext, alarm, args.minutes)
            }
            invoke.resolve()
        }
    }

    @Command
    fun takePendingAlarmActions(invoke: Invoke) {
        val drained = AlarmStorage.drainPendingActions(activity.applicationContext)
        val arr = JSArray()
        for (i in 0 until drained.length()) {
            val obj: JSONObject = drained.getJSONObject(i)
            arr.put(
                JSObject().apply {
                    put("medicationId", obj.optString("medicationId"))
                    put("scheduledDate", obj.optString("scheduledDate"))
                    put("scheduledTime", obj.optString("scheduledTime"))
                    put("status", obj.optString("status"))
                    put("actedAt", obj.optString("actedAt"))
                }
            )
        }
        invoke.resolve(JSObject().apply { put("actions", arr) })
    }

    private fun cleanMimeType(raw: String?): String {
        val base = raw?.substringBefore(';')?.trim().orEmpty()
        return if (base.isNotEmpty()) base else "*/*"
    }

    private fun resolveAllowedExportFile(rawPath: String?): File? {
        val trimmed = rawPath?.trim().orEmpty()
        if (trimmed.isEmpty()) return null
        return try {
            val candidate = File(trimmed).canonicalFile
            if (!candidate.isFile) return null
            val appCtx = activity.applicationContext
            val allowedDirs = listOf(
                File(appCtx.cacheDir, "exports").canonicalFile,
                File(appCtx.filesDir, "exports").canonicalFile,
            )
            val candidatePath = candidate.path
            val isInsideAllowed = allowedDirs.any { dir ->
                val prefix = dir.path.trimEnd(File.separatorChar) + File.separatorChar
                candidatePath.startsWith(prefix)
            }
            if (isInsideAllowed) candidate else null
        } catch (_: Exception) {
            null
        }
    }

    private fun resolveDisplayName(uri: Uri, fallback: String): String {
        val appCtx = activity.applicationContext
        try {
            appCtx.contentResolver.query(
                uri,
                arrayOf(OpenableColumns.DISPLAY_NAME),
                null,
                null,
                null,
            )?.use { cursor ->
                if (cursor.moveToFirst()) {
                    val idx = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                    val value = if (idx >= 0) cursor.getString(idx) else null
                    if (!value.isNullOrBlank()) return value
                }
            }
        } catch (_: Exception) {
        }
        return uri.lastPathSegment ?: fallback
    }

    @Command
    fun shareFile(invoke: Invoke) {
        val args = invoke.parseArgs(ShareFileArgs::class.java)
        val file = resolveAllowedExportFile(args.filePath)
        if (file == null) {
            invoke.reject("Exported file not found or outside allowed exports directory")
            return
        }

        val mime = cleanMimeType(args.mimeType)
        val appCtx = activity.applicationContext
        val authority = "${appCtx.packageName}.fileprovider"

        activity.runOnUiThread {
            try {
                val contentUri = FileProvider.getUriForFile(appCtx, authority, file)
                val sendIntent = Intent(Intent.ACTION_SEND).apply {
                    type = mime
                    putExtra(Intent.EXTRA_STREAM, contentUri)
                    putExtra(Intent.EXTRA_SUBJECT, file.name)
                    putExtra(Intent.EXTRA_TITLE, file.name)
                    clipData = ClipData.newRawUri(file.name, contentUri)
                    addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                }
                val chooserTitle = args.title?.takeIf { it.isNotBlank() } ?: file.name
                val chooser = Intent.createChooser(sendIntent, chooserTitle).apply {
                    addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                }
                activity.startActivity(chooser)
                invoke.resolve()
            } catch (err: Exception) {
                invoke.reject("Failed to share file: ${err.message}")
            }
        }
    }

    @Command
    fun saveFile(invoke: Invoke) {
        val args = invoke.parseArgs(SaveFileArgs::class.java)
        val srcFile = resolveAllowedExportFile(args.sourcePath)
        if (srcFile == null) {
            invoke.reject("Source export file not found or outside allowed exports directory")
            return
        }
        val filename = args.filename?.takeIf { it.isNotBlank() } ?: srcFile.name
        val mime = cleanMimeType(args.mimeType)

        pendingSaveSourcePath = srcFile.path
        pendingSaveFilename = filename

        val intent = Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = mime
            putExtra(Intent.EXTRA_TITLE, filename)
        }

        activity.runOnUiThread {
            try {
                startActivityForResult(invoke, intent, "onDocumentCreated")
            } catch (err: Exception) {
                pendingSaveSourcePath = null
                invoke.reject("Failed to open Android save dialog: ${err.message}")
            }
        }
    }

    @ActivityCallback
    fun onDocumentCreated(invoke: Invoke, result: ActivityResult) {
        val srcPath = pendingSaveSourcePath
        val fallbackName = pendingSaveFilename
        pendingSaveSourcePath = null

        if (result.resultCode != Activity.RESULT_OK || result.data?.data == null) {
            invoke.resolve()
            return
        }
        val destUri = result.data!!.data!!
        val srcFile = resolveAllowedExportFile(srcPath)
        if (srcFile == null) {
            invoke.reject("Exported file no longer exists or is outside allowed exports directory")
            return
        }

        try {
            val out = activity.applicationContext.contentResolver.openOutputStream(destUri, "wt")
                ?: activity.applicationContext.contentResolver.openOutputStream(destUri)
                ?: throw IllegalStateException("Cannot open destination file for writing")
            out.use { output ->
                srcFile.inputStream().use { input ->
                    input.copyTo(output)
                }
                output.flush()
            }
            val displayName = resolveDisplayName(destUri, fallbackName)
            val ret = JSObject().apply {
                put("uri", destUri.toString())
                put("displayName", displayName)
            }
            invoke.resolve(ret)
        } catch (err: Exception) {
            invoke.reject("Failed to write exported file: ${err.message}")
        }
    }

    @Command
    fun pickJsonFile(invoke: Invoke) {
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "*/*"
            putExtra(
                Intent.EXTRA_MIME_TYPES,
                arrayOf("application/json", "text/plain", "application/octet-stream"),
            )
        }

        activity.runOnUiThread {
            try {
                startActivityForResult(invoke, intent, "onJsonFilePicked")
            } catch (err: Exception) {
                invoke.reject("Failed to open document picker: ${err.message}")
            }
        }
    }

    @ActivityCallback
    fun onJsonFilePicked(invoke: Invoke, result: ActivityResult) {
        if (result.resultCode != Activity.RESULT_OK || result.data?.data == null) {
            invoke.resolve()
            return
        }
        val uri = result.data!!.data!!
        try {
            val stream = activity.applicationContext.contentResolver.openInputStream(uri)
                ?: throw IllegalStateException("Cannot open selected file")
            val text = stream.use { it.bufferedReader(Charsets.UTF_8).readText() }
            val displayName = resolveDisplayName(uri, "backup.json")
            val ret = JSObject().apply {
                put("displayName", displayName)
                put("content", text)
            }
            invoke.resolve(ret)
        } catch (err: Exception) {
            invoke.reject("Failed to read backup file: ${err.message}")
        }
    }

    @Command
    fun getSystemDateFormat(invoke: Invoke) {
        val appCtx = activity.applicationContext
        val formatLocale = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N) {
            Locale.getDefault(Locale.Category.FORMAT)
        } else {
            Locale.getDefault()
        }

        val rawPattern = (AndroidDateFormat.getDateFormat(appCtx) as? SimpleDateFormat)?.toPattern()
            ?.takeIf { it.isNotBlank() }
            ?: AndroidDateFormat.getBestDateTimePattern(formatLocale, "yMd")
            ?: ""

        var inQuotes = false
        val strippedPattern = buildString {
            for (ch in rawPattern) {
                if (ch == '\'') {
                    inQuotes = !inQuotes
                } else if (!inQuotes) {
                    append(ch)
                }
            }
        }

        val orderFromAndroid = try {
            String(AndroidDateFormat.getDateFormatOrder(appCtx))
        } catch (_: Exception) {
            ""
        }

        val order = buildString {
            val source = if (orderFromAndroid.isNotEmpty()) orderFromAndroid else strippedPattern
            for (ch in source) {
                when (ch) {
                    'd', 'D' -> if (!contains('d')) append('d')
                    'M', 'L' -> if (!contains('M')) append('M')
                    'y', 'Y' -> if (!contains('y')) append('y')
                }
            }
        }.let { if (it.length == 3) it else "dMy" }

        val separator = strippedPattern.firstOrNull { it == '.' || it == '/' || it == '-' }?.toString()
            ?: when (order) {
                "Mdy" -> "/"
                "yMd" -> "-"
                else -> "."
            }

        val is24Hour = AndroidDateFormat.is24HourFormat(appCtx)
        val calFirstDay = Calendar.getInstance(formatLocale).firstDayOfWeek
        // Calendar.DAY_OF_WEEK: Sun=1, Mon=2..Sat=7 -> ISO: Mon=1..Sun=7
        val isoFirstDay = ((calFirstDay + 5) % 7) + 1

        invoke.resolve(
            JSObject().apply {
                put("localeTag", formatLocale.toLanguageTag())
                put("datePattern", rawPattern)
                put("dateOrder", order)
                put("dateSeparator", separator)
                put("is24Hour", is24Hour)
                put("firstDayOfWeek", isoFirstDay)
            }
        )
    }

    override fun onPause(activity: AppCompatActivity) {
        val looping = synchronized(lock) { isLoopingPlayback }
        if (!looping) {
            playbackSeq.incrementAndGet()
            stopPreviewInternal()
        }
        super.onPause(activity)
    }

    override fun onDestroy(activity: AppCompatActivity) {
        playbackSeq.incrementAndGet()
        stopPreviewInternal()
        stopActivePreview = null
        super.onDestroy(activity)
    }

    private fun startPreviewVibration(appCtx: Context) {
        try {
            val pattern = longArrayOf(0, 750, 450, 750, 1000)
            val vib = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                val vm = appCtx.getSystemService(Context.VIBRATOR_MANAGER_SERVICE) as VibratorManager
                vm.defaultVibrator
            } else {
                @Suppress("DEPRECATION")
                appCtx.getSystemService(Context.VIBRATOR_SERVICE) as Vibrator
            }
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                vib.vibrate(VibrationEffect.createWaveform(pattern, 0))
            } else {
                @Suppress("DEPRECATION")
                vib.vibrate(pattern, 0)
            }
            synchronized(lock) {
                previewVibrator = vib
            }
        } catch (_: Exception) {
        }
    }

    private fun releasePlayerSafely(mp: MediaPlayer) {
        try {
            mp.setOnCompletionListener(null)
            mp.setOnErrorListener(null)
            mp.isLooping = false
        } catch (_: Exception) {
        }
        try {
            mp.stop()
        } catch (_: Exception) {
        }
        try {
            mp.reset()
        } catch (_: Exception) {
        }
        try {
            mp.release()
        } catch (_: Exception) {
        }
    }

    private fun stopPreviewInternal() {
        previewHandler.removeCallbacks(stopPreviewRunnable)
        previewHandler.removeCallbacks(keepLoopingRunnable)
        val rt: Ringtone?
        val mp: MediaPlayer?
        val vib: Vibrator?
        synchronized(lock) {
            rt = previewRingtone
            previewRingtone = null
            mp = previewPlayer
            previewPlayer = null
            vib = previewVibrator
            previewVibrator = null
            isLoopingPlayback = false
        }
        rt?.let { ring ->
            try {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
                    ring.isLooping = false
                }
            } catch (_: Exception) {
            }
            // Always call stop() unconditionally: Ringtone.isPlaying frequently returns false
            // on Android 13-15 / Xiaomi HyperOS remote IRingtonePlayer while audio is still playing.
            try {
                ring.stop()
            } catch (_: Exception) {
            }
        }
        mp?.let { releasePlayerSafely(it) }
        vib?.let {
            try {
                it.cancel()
            } catch (_: Exception) {
            }
        }
    }
}
