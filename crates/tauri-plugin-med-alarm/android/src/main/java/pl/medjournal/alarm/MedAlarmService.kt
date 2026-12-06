package pl.medjournal.alarm

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.media.AudioAttributes
import android.media.MediaPlayer
import android.media.Ringtone
import android.media.RingtoneManager
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.VibrationEffect
import android.os.Vibrator
import android.os.VibratorManager
import androidx.core.app.NotificationCompat

class MedAlarmService : Service() {

    companion object {
        private const val CHANNEL_ID = "med_journal_alarm_clock"
        private const val NOTIFICATION_ID = 9401
        private const val AUTO_STOP_MS = 10 * 60 * 1000L

        @Volatile
        var currentAlarm: StoredAlarm? = null

        @Volatile
        private var activeInstance: MedAlarmService? = null

        private val mainHandler = Handler(Looper.getMainLooper())

        fun stopImmediately(context: Context) {
            currentAlarm = null
            val instance = activeInstance
            if (instance != null) {
                if (Looper.myLooper() == Looper.getMainLooper()) {
                    instance.silenceAndStopSelf()
                } else {
                    mainHandler.post { instance.silenceAndStopSelf() }
                }
            }
            val appCtx = context.applicationContext
            try {
                appCtx.stopService(Intent(appCtx, MedAlarmService::class.java))
            } catch (_: Exception) {
            }
            try {
                val nm = appCtx.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
                nm.cancel(NOTIFICATION_ID)
            } catch (_: Exception) {
            }
        }
    }

    private var ringtone: Ringtone? = null
    private var player: MediaPlayer? = null
    private var vibrator: Vibrator? = null
    private val handler = Handler(Looper.getMainLooper())
    private val autoStopRunnable = Runnable { silenceAndStopSelf() }
    private val keepLoopingRunnable = object : Runnable {
        override fun run() {
            // Only used on API < 28 where Ringtone.isLooping is unavailable.
            val rt = ringtone ?: return
            try {
                if (!rt.isPlaying) {
                    rt.play()
                }
            } catch (_: Exception) {
            }
            handler.postDelayed(this, 2000L)
        }
    }

    private fun silenceAndStopSelf() {
        handler.removeCallbacks(autoStopRunnable)
        stopAlarmAudio()
        stopVibration()
        currentAlarm = null
        try {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N) {
                stopForeground(STOP_FOREGROUND_REMOVE)
            } else {
                @Suppress("DEPRECATION")
                stopForeground(true)
            }
        } catch (_: Exception) {
        }
        stopSelf()
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        activeInstance = this
        if (intent == null) {
            silenceAndStopSelf()
            return START_NOT_STICKY
        }

        val alarm = StoredAlarm(
            id = intent.getIntExtra(AlarmScheduler.EXTRA_ALARM_ID, 1),
            medicationId = intent.getStringExtra(AlarmScheduler.EXTRA_MED_ID) ?: "",
            medicationName = intent.getStringExtra(AlarmScheduler.EXTRA_MED_NAME) ?: "Medication",
            dosage = intent.getStringExtra(AlarmScheduler.EXTRA_DOSAGE) ?: "",
            scheduledTime = intent.getStringExtra(AlarmScheduler.EXTRA_SCHEDULED_TIME) ?: "",
            hour = 0,
            minute = 0,
            soundUri = intent.getStringExtra(AlarmScheduler.EXTRA_SOUND_URI) ?: "",
            vibrate = intent.getBooleanExtra(AlarmScheduler.EXTRA_VIBRATE, true),
            snoozeMinutes = intent.getIntExtra(AlarmScheduler.EXTRA_SNOOZE_MIN, 10),
            labelTitle = intent.getStringExtra(AlarmScheduler.EXTRA_LABEL_TITLE) ?: "Medication alarm",
            labelTake = intent.getStringExtra(AlarmScheduler.EXTRA_LABEL_TAKE) ?: "Taken now",
            labelSnooze = intent.getStringExtra(AlarmScheduler.EXTRA_LABEL_SNOOZE) ?: "Snooze",
            labelDismiss = intent.getStringExtra(AlarmScheduler.EXTRA_LABEL_DISMISS) ?: "Dismiss",
        )
        currentAlarm = alarm
        MedAlarmPlugin.stopActivePreview?.invoke()

        ensureNotificationChannel()
        startForeground(NOTIFICATION_ID, buildAlarmNotification(alarm))
        startAlarmAudio(alarm.soundUri)
        if (alarm.vibrate) {
            startVibration()
        }

        handler.removeCallbacks(autoStopRunnable)
        handler.postDelayed(autoStopRunnable, AUTO_STOP_MS)

        // Also launch lock-screen alarm UI directly when allowed.
        val activityIntent = buildActivityIntent(alarm)
        try {
            startActivity(activityIntent)
        } catch (_: Exception) {
            // Full-screen notification intent covers Android 14+ restrictions cleanly.
        }

        return START_NOT_STICKY
    }

    private fun ensureNotificationChannel() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val nm = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
            if (nm.getNotificationChannel(CHANNEL_ID) == null) {
                val channel = NotificationChannel(
                    CHANNEL_ID,
                    "Medication Alarm Clock",
                    NotificationManager.IMPORTANCE_HIGH,
                ).apply {
                    description = "Full-screen alarm reminders for scheduled medication doses"
                    lockscreenVisibility = Notification.VISIBILITY_PUBLIC
                    setSound(null, null) // Audio is played by MediaPlayer on USAGE_ALARM stream
                    enableVibration(false)
                    setBypassDnd(true)
                }
                nm.createNotificationChannel(channel)
            }
        }
    }

    private fun buildActivityIntent(alarm: StoredAlarm): Intent =
        Intent(this, MedAlarmActivity::class.java).apply {
            addFlags(
                Intent.FLAG_ACTIVITY_NEW_TASK or
                    Intent.FLAG_ACTIVITY_CLEAR_TOP or
                    Intent.FLAG_ACTIVITY_SINGLE_TOP
            )
            putExtra(AlarmScheduler.EXTRA_ALARM_ID, alarm.id)
            putExtra(AlarmScheduler.EXTRA_MED_ID, alarm.medicationId)
            putExtra(AlarmScheduler.EXTRA_MED_NAME, alarm.medicationName)
            putExtra(AlarmScheduler.EXTRA_DOSAGE, alarm.dosage)
            putExtra(AlarmScheduler.EXTRA_SCHEDULED_TIME, alarm.scheduledTime)
            putExtra(AlarmScheduler.EXTRA_SOUND_URI, alarm.soundUri)
            putExtra(AlarmScheduler.EXTRA_VIBRATE, alarm.vibrate)
            putExtra(AlarmScheduler.EXTRA_SNOOZE_MIN, alarm.snoozeMinutes)
            putExtra(AlarmScheduler.EXTRA_LABEL_TITLE, alarm.labelTitle)
            putExtra(AlarmScheduler.EXTRA_LABEL_TAKE, alarm.labelTake)
            putExtra(AlarmScheduler.EXTRA_LABEL_SNOOZE, alarm.labelSnooze)
            putExtra(AlarmScheduler.EXTRA_LABEL_DISMISS, alarm.labelDismiss)
        }

    private fun buildAlarmNotification(alarm: StoredAlarm): Notification {
        val fullScreenPending = PendingIntent.getActivity(
            this,
            alarm.id,
            buildActivityIntent(alarm),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )

        val takeIntent = Intent(this, MedAlarmReceiver::class.java).apply {
            action = AlarmScheduler.ACTION_TAKE_NOW
            putExtra(AlarmScheduler.EXTRA_ALARM_ID, alarm.id)
            putExtra(AlarmScheduler.EXTRA_MED_ID, alarm.medicationId)
            putExtra(AlarmScheduler.EXTRA_SCHEDULED_TIME, alarm.scheduledTime)
        }
        val takePending = PendingIntent.getBroadcast(
            this,
            alarm.id + 100_000,
            takeIntent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )

        val snoozeIntent = Intent(this, MedAlarmReceiver::class.java).apply {
            action = AlarmScheduler.ACTION_SNOOZE
            putExtra(AlarmScheduler.EXTRA_ALARM_ID, alarm.id)
            putExtra(AlarmScheduler.EXTRA_SNOOZE_MIN, alarm.snoozeMinutes)
        }
        val snoozePending = PendingIntent.getBroadcast(
            this,
            alarm.id + 200_000,
            snoozeIntent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )

        val content = "${alarm.medicationName} ${alarm.dosage} (${alarm.scheduledTime})".trim()

        return NotificationCompat.Builder(this, CHANNEL_ID)
            .setSmallIcon(android.R.drawable.ic_lock_idle_alarm)
            .setContentTitle(alarm.labelTitle)
            .setContentText(content)
            .setCategory(NotificationCompat.CATEGORY_ALARM)
            .setPriority(NotificationCompat.PRIORITY_MAX)
            .setVisibility(NotificationCompat.VISIBILITY_PUBLIC)
            .setOngoing(true)
            .setAutoCancel(false)
            .setFullScreenIntent(fullScreenPending, true)
            .setContentIntent(fullScreenPending)
            .addAction(0, alarm.labelTake, takePending)
            .addAction(0, "${alarm.labelSnooze} (${alarm.snoozeMinutes}m)", snoozePending)
            .build()
    }

    private fun startAlarmAudio(soundUriStr: String) {
        stopAlarmAudio()
        val trimmed = soundUriStr.trim()
        val chosenUri: Uri? = if (trimmed.startsWith("content://") ||
            trimmed.startsWith("file://") ||
            trimmed.startsWith("android.resource://")
        ) {
            try {
                Uri.parse(trimmed)
            } catch (_: Exception) {
                null
            }
        } else {
            null
        }
        val fallbackUris = listOfNotNull(
            chosenUri,
            RingtoneManager.getDefaultUri(RingtoneManager.TYPE_ALARM),
            RingtoneManager.getDefaultUri(RingtoneManager.TYPE_RINGTONE),
            RingtoneManager.getDefaultUri(RingtoneManager.TYPE_NOTIFICATION),
        ).distinct()

        val attrs = AudioAttributes.Builder()
            .setUsage(AudioAttributes.USAGE_ALARM)
            .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
            .build()

        // 1. Prefer Ringtone API (reliable for user-selected system/soundpicker URIs on USAGE_ALARM)
        for (uri in fallbackUris) {
            try {
                val rt = RingtoneManager.getRingtone(applicationContext, uri)
                if (rt != null) {
                    rt.audioAttributes = attrs
                    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
                        rt.isLooping = true
                    }
                    rt.play()
                    ringtone = rt
                    // On API 28+ native rt.isLooping handles looping; polling rt.isPlaying
                    // on Xiaomi HyperOS / remote IRingtonePlayer returns false and stacks playbacks.
                    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.P) {
                        handler.postDelayed(keepLoopingRunnable, 2000L)
                    }
                    return
                }
            } catch (_: Exception) {
            }
        }

        // 2. Fallback to MediaPlayer
        for (uri in fallbackUris) {
            var mp: MediaPlayer? = null
            try {
                mp = MediaPlayer().apply {
                    setAudioAttributes(attrs)
                    setDataSource(this@MedAlarmService, uri)
                    isLooping = true
                    setOnErrorListener { _, _, _ -> true }
                    prepare()
                    start()
                }
                player = mp
                return
            } catch (_: Exception) {
                mp?.let { releaseMediaPlayer(it) }
            }
        }
    }

    private fun releaseMediaPlayer(mp: MediaPlayer) {
        try {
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

    private fun stopAlarmAudio() {
        handler.removeCallbacks(keepLoopingRunnable)
        ringtone?.let { rt ->
            try {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
                    rt.isLooping = false
                }
            } catch (_: Exception) {
            }
            // Always call stop() unconditionally: Ringtone.isPlaying is unreliable for
            // remote IRingtonePlayer on Android 13-15 / Xiaomi HyperOS and often returns false
            // while audio is still playing.
            try {
                rt.stop()
            } catch (_: Exception) {
            }
        }
        ringtone = null
        player?.let { releaseMediaPlayer(it) }
        player = null
    }

    private fun startVibration() {
        val pattern = longArrayOf(0, 750, 450, 750, 1000)
        vibrator = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            val vm = getSystemService(Context.VIBRATOR_MANAGER_SERVICE) as VibratorManager
            vm.defaultVibrator
        } else {
            @Suppress("DEPRECATION")
            getSystemService(Context.VIBRATOR_SERVICE) as Vibrator
        }
        vibrator?.let { vib ->
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                vib.vibrate(VibrationEffect.createWaveform(pattern, 0))
            } else {
                @Suppress("DEPRECATION")
                vib.vibrate(pattern, 0)
            }
        }
    }

    private fun stopVibration() {
        vibrator?.cancel()
        vibrator = null
    }

    override fun onDestroy() {
        if (activeInstance === this) {
            activeInstance = null
        }
        handler.removeCallbacks(autoStopRunnable)
        stopAlarmAudio()
        stopVibration()
        currentAlarm = null
        super.onDestroy()
    }
}
