package pl.medjournal.alarm

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import androidx.core.content.ContextCompat

class MedAlarmReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        when (intent.action) {
            AlarmScheduler.ACTION_FIRE_ALARM -> {
                val alarmId = intent.getIntExtra(AlarmScheduler.EXTRA_ALARM_ID, -1)
                val isSnooze = intent.getBooleanExtra(AlarmScheduler.EXTRA_IS_SNOOZE, false)

                // Immediately re-schedule tomorrow's exact daily occurrence so it never drops.
                if (!isSnooze && alarmId > 0) {
                    AlarmStorage.findAlarm(context, alarmId)?.let { saved ->
                        AlarmScheduler.scheduleNextOccurrence(context, saved)
                    }
                }

                val serviceIntent = Intent(context, MedAlarmService::class.java).apply {
                    putExtras(intent)
                }
                ContextCompat.startForegroundService(context, serviceIntent)
            }

            AlarmScheduler.ACTION_TAKE_NOW -> {
                val medId = intent.getStringExtra(AlarmScheduler.EXTRA_MED_ID) ?: ""
                val schedTime = intent.getStringExtra(AlarmScheduler.EXTRA_SCHEDULED_TIME) ?: ""
                AlarmStorage.recordPendingAction(context, medId, schedTime, "taken")
                context.stopService(Intent(context, MedAlarmService::class.java))
            }

            AlarmScheduler.ACTION_SNOOZE -> {
                val alarmId = intent.getIntExtra(AlarmScheduler.EXTRA_ALARM_ID, -1)
                val minutes = intent.getIntExtra(AlarmScheduler.EXTRA_SNOOZE_MIN, 10)
                val alarm = MedAlarmService.currentAlarm ?: AlarmStorage.findAlarm(context, alarmId)
                context.stopService(Intent(context, MedAlarmService::class.java))
                if (alarm != null) {
                    AlarmScheduler.scheduleSnooze(context, alarm, minutes)
                }
            }

            AlarmScheduler.ACTION_DISMISS -> {
                context.stopService(Intent(context, MedAlarmService::class.java))
            }
        }
    }
}
