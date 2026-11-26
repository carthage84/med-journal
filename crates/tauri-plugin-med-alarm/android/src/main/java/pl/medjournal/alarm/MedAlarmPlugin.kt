package pl.medjournal.alarm

import android.app.Activity
import android.content.Intent
import android.media.AudioAttributes
import android.media.MediaPlayer
import android.media.RingtoneManager
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import androidx.activity.result.ActivityResult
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
    private var previewPlayer: MediaPlayer? = null
    private val previewHandler = Handler(Looper.getMainLooper())
    private val stopPreviewRunnable = Runnable { stopPreviewInternal() }

    @Command
    fun pickAlarmSound(invoke: Invoke) {
        val args = invoke.parseArgs(PickSoundArgs::class.java)
        val existingUri: Uri? = args.currentUri
            ?.takeIf { it.isNotBlank() }
            ?.let { Uri.parse(it) }
            ?: RingtoneManager.getDefaultUri(RingtoneManager.TYPE_ALARM)

        val intent = Intent(RingtoneManager.ACTION_RINGTONE_PICKER).apply {
            putExtra(
                RingtoneManager.EXTRA_RINGTONE_TYPE,
                RingtoneManager.TYPE_ALARM or RingtoneManager.TYPE_RINGTONE,
            )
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
        startActivityForResult(invoke, intent, "onSoundPicked")
    }

    @ActivityCallback
    fun onSoundPicked(invoke: Invoke, result: ActivityResult) {
        if (result.resultCode != Activity.RESULT_OK || result.data == null) {
            invoke.resolve(null)
            return
        }
        val uri: Uri? = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            result.data?.getParcelableExtra(RingtoneManager.EXTRA_RINGTONE_PICKED_URI, Uri::class.java)
        } else {
            @Suppress("DEPRECATION")
            result.data?.getParcelableExtra(RingtoneManager.EXTRA_RINGTONE_PICKED_URI)
        }

        if (uri == null) {
            invoke.resolve(null)
            return
        }

        val ringtone = RingtoneManager.getRingtone(activity, uri)
        val title = ringtone?.getTitle(activity) ?: uri.lastPathSegment ?: "System alarm"
        val ret = JSObject().apply {
            put("uri", uri.toString())
            put("title", title)
            put("isSystem", true)
        }
        invoke.resolve(ret)
    }

    @Command
    fun previewAlarmSound(invoke: Invoke) {
        val args = invoke.parseArgs(PreviewSoundArgs::class.java)
        stopPreviewInternal()
        val uri = args.soundUri?.takeIf { it.isNotBlank() }?.let { Uri.parse(it) }
            ?: RingtoneManager.getDefaultUri(RingtoneManager.TYPE_ALARM)
            ?: RingtoneManager.getDefaultUri(RingtoneManager.TYPE_RINGTONE)

        if (uri == null) {
            invoke.resolve()
            return
        }

        try {
            val attrs = AudioAttributes.Builder()
                .setUsage(AudioAttributes.USAGE_ALARM)
                .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                .build()
            previewPlayer = MediaPlayer().apply {
                setAudioAttributes(attrs)
                setDataSource(activity, uri)
                isLooping = false
                prepare()
                start()
            }
            previewHandler.postDelayed(stopPreviewRunnable, 3500L)
            invoke.resolve()
        } catch (err: Exception) {
            invoke.reject("Failed to play alarm sound: ${err.message}")
        }
    }

    @Command
    fun stopPreviewSound(invoke: Invoke) {
        stopPreviewInternal()
        invoke.resolve()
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

    private fun stopPreviewInternal() {
        previewHandler.removeCallbacks(stopPreviewRunnable)
        previewPlayer?.let {
            try {
                if (it.isPlaying) it.stop()
                it.release()
            } catch (_: Exception) {
            }
        }
        previewPlayer = null
    }
}
