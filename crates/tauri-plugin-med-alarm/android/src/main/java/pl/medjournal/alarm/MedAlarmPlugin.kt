package pl.medjournal.alarm

import android.app.Activity
import android.content.Intent
import android.media.AudioAttributes
import android.media.MediaPlayer
import android.media.Ringtone
import android.media.RingtoneManager
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.provider.MediaStore
import android.provider.OpenableColumns
import androidx.activity.result.ActivityResult
import androidx.appcompat.app.AppCompatActivity
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import org.json.JSONObject

@InvokeArg
class PickSoundArgs {
    var currentUri: String? = null
    var pickerTitle: String? = null
}

@InvokeArg
class PreviewSoundArgs {
    var soundUri: String? = null
}

@InvokeArg
class SnoozeArgs {
    var minutes: Int = 10
}

@TauriPlugin
class MedAlarmPlugin(private val activity: Activity) : Plugin(activity) {
    private val lock = Any()
    private var previewRingtone: Ringtone? = null
    private var previewPlayer: MediaPlayer? = null
    private val previewHandler = Handler(Looper.getMainLooper())
    private val stopPreviewRunnable = Runnable { stopPreviewInternal() }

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

        previewHandler.post {
            stopPreviewInternal()
            val attrs = AudioAttributes.Builder()
                .setUsage(AudioAttributes.USAGE_ALARM)
                .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                .build()

            var lastErr: Exception? = null
            val appCtx = activity.applicationContext

            // 1. Prefer Android Ringtone API (uses system IRingtonePlayer; works reliably with system URIs)
            for (uri in uris) {
                try {
                    val rt = RingtoneManager.getRingtone(appCtx, uri)
                    if (rt != null) {
                        rt.audioAttributes = attrs
                        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
                            rt.isLooping = false
                        }
                        rt.play()
                        synchronized(lock) {
                            previewRingtone = rt
                        }
                        previewHandler.postDelayed(stopPreviewRunnable, 3500L)
                        invoke.resolve()
                        return@post
                    }
                } catch (err: Exception) {
                    lastErr = err
                }
            }

            // 2. Fallback to MediaPlayer with guaranteed release on error/completion
            for (uri in uris) {
                var mp: MediaPlayer? = null
                try {
                    mp = MediaPlayer().apply {
                        setAudioAttributes(attrs)
                        setDataSource(appCtx, uri)
                        isLooping = false
                        setOnCompletionListener { stopPreviewInternal() }
                        setOnErrorListener { _, _, _ ->
                            stopPreviewInternal()
                            true
                        }
                        prepare()
                        start()
                    }
                    synchronized(lock) {
                        previewPlayer = mp
                    }
                    previewHandler.postDelayed(stopPreviewRunnable, 3500L)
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
        activity.stopService(Intent(activity, MedAlarmService::class.java))
        invoke.resolve()
    }

    @Command
    fun snoozeRingingAlarm(invoke: Invoke) {
        val args = invoke.parseArgs(SnoozeArgs::class.java)
        val alarm = MedAlarmService.currentAlarm
        activity.stopService(Intent(activity, MedAlarmService::class.java))
        if (alarm != null) {
            AlarmScheduler.scheduleSnooze(activity.applicationContext, alarm, args.minutes)
        }
        invoke.resolve()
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

    override fun onPause(activity: AppCompatActivity) {
        stopPreviewInternal()
        super.onPause(activity)
    }

    override fun onDestroy(activity: AppCompatActivity) {
        stopPreviewInternal()
        super.onDestroy(activity)
    }

    private fun releasePlayerSafely(mp: MediaPlayer) {
        try {
            mp.setOnCompletionListener(null)
            mp.setOnErrorListener(null)
        } catch (_: Exception) {
        }
        try {
            if (mp.isPlaying) mp.stop()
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
        val rt: Ringtone?
        val mp: MediaPlayer?
        synchronized(lock) {
            rt = previewRingtone
            previewRingtone = null
            mp = previewPlayer
            previewPlayer = null
        }
        rt?.let {
            try {
                if (it.isPlaying) it.stop()
            } catch (_: Exception) {
            }
        }
        mp?.let { releasePlayerSafely(it) }
    }
}
