package pl.medjournal.alarm

import android.app.AlarmManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import java.util.Calendar
import java.util.GregorianCalendar
import java.util.TimeZone

object AlarmScheduler {
    const val ACTION_FIRE_ALARM = "pl.medjournal.alarm.ACTION_FIRE_ALARM"
    const val ACTION_TAKE_NOW = "pl.medjournal.alarm.ACTION_TAKE_NOW"
    const val ACTION_SNOOZE = "pl.medjournal.alarm.ACTION_SNOOZE"
    const val ACTION_DISMISS = "pl.medjournal.alarm.ACTION_DISMISS"

    const val EXTRA_ALARM_ID = "alarm_id"
    const val EXTRA_MED_ID = "medication_id"
    const val EXTRA_MED_NAME = "medication_name"
    const val EXTRA_DOSAGE = "dosage"
    const val EXTRA_SCHEDULED_TIME = "scheduled_time"
    const val EXTRA_SOUND_URI = "sound_uri"
    const val EXTRA_VIBRATE = "vibrate"
    const val EXTRA_SNOOZE_MIN = "snooze_minutes"
    const val EXTRA_LABEL_TITLE = "label_title"
    const val EXTRA_LABEL_TAKE = "label_take"
    const val EXTRA_LABEL_SNOOZE = "label_snooze"
    const val EXTRA_LABEL_DISMISS = "label_dismiss"
    const val EXTRA_IS_SNOOZE = "is_snooze"

    fun buildAlarmIntent(context: Context, alarm: StoredAlarm, isSnooze: Boolean = false): Intent =
        Intent(context, MedAlarmReceiver::class.java).apply {
            action = ACTION_FIRE_ALARM
            putExtra(EXTRA_ALARM_ID, alarm.id)
            putExtra(EXTRA_MED_ID, alarm.medicationId)
            putExtra(EXTRA_MED_NAME, alarm.medicationName)
            putExtra(EXTRA_DOSAGE, alarm.dosage)
            putExtra(EXTRA_SCHEDULED_TIME, alarm.scheduledTime)
            putExtra(EXTRA_SOUND_URI, alarm.soundUri)
            putExtra(EXTRA_VIBRATE, alarm.vibrate)
            putExtra(EXTRA_SNOOZE_MIN, alarm.snoozeMinutes)
            putExtra(EXTRA_LABEL_TITLE, alarm.labelTitle)
            putExtra(EXTRA_LABEL_TAKE, alarm.labelTake)
            putExtra(EXTRA_LABEL_SNOOZE, alarm.labelSnooze)
            putExtra(EXTRA_LABEL_DISMISS, alarm.labelDismiss)
            putExtra(EXTRA_IS_SNOOZE, isSnooze)
        }

    private fun utcEpochDay(year: Int, monthZeroBased: Int, dayOfMonth: Int): Long {
        val cal = GregorianCalendar(TimeZone.getTimeZone("UTC")).apply {
            clear()
            set(year, monthZeroBased, dayOfMonth, 0, 0, 0)
        }
        return cal.timeInMillis / 86_400_000L
    }

    private fun parseIsoDate(dateStr: String): Triple<Int, Int, Int>? {
        val parts = dateStr.trim().split("-")
        if (parts.size != 3) return null
        val year = parts[0].toIntOrNull() ?: return null
        val month = parts[1].toIntOrNull() ?: return null
        val day = parts[2].toIntOrNull() ?: return null
        if (month !in 1..12 || day !in 1..31) return null
        return Triple(year, month, day)
    }

    private fun matchesRecurrenceDate(cal: Calendar, alarm: StoredAlarm): Boolean {
        return when (alarm.frequency) {
            "weekdays" -> {
                if (alarm.weekdays.isEmpty()) {
                    true
                } else {
                    // Calendar.DAY_OF_WEEK: Sun=1, Mon=2..Sat=7 -> ISO Mon=1..Sun=7
                    val isoDay = ((cal.get(Calendar.DAY_OF_WEEK) + 5) % 7) + 1
                    alarm.weekdays.contains(isoDay)
                }
            }
            "every_n_days" -> {
                val interval = alarm.intervalDays.coerceAtLeast(2).toLong()
                val anchor = parseIsoDate(alarm.startDate) ?: return true
                val anchorDay = utcEpochDay(anchor.first, anchor.second - 1, anchor.third)
                val targetDay = utcEpochDay(
                    cal.get(Calendar.YEAR),
                    cal.get(Calendar.MONTH),
                    cal.get(Calendar.DAY_OF_MONTH),
                )
                val diff = targetDay - anchorDay
                diff >= 0L && (diff % interval == 0L)
            }
            else -> true
        }
    }

    fun scheduleNextOccurrence(context: Context, alarm: StoredAlarm) {
        val now = Calendar.getInstance()
        val next = Calendar.getInstance().apply {
            set(Calendar.HOUR_OF_DAY, alarm.hour)
            set(Calendar.MINUTE, alarm.minute)
            set(Calendar.SECOND, 0)
            set(Calendar.MILLISECOND, 0)
            if (timeInMillis <= now.timeInMillis + 1500L) {
                add(Calendar.DAY_OF_YEAR, 1)
            }
        }

        // If every_n_days starts in the future, jump straight to the anchor date.
        if (alarm.frequency == "every_n_days") {
            parseIsoDate(alarm.startDate)?.let { (y, m, d) ->
                val anchorDay = utcEpochDay(y, m - 1, d)
                val candidateDay = utcEpochDay(
                    next.get(Calendar.YEAR),
                    next.get(Calendar.MONTH),
                    next.get(Calendar.DAY_OF_MONTH),
                )
                if (anchorDay > candidateDay) {
                    next.set(Calendar.YEAR, y)
                    next.set(Calendar.MONTH, m - 1)
                    next.set(Calendar.DAY_OF_MONTH, d)
                    next.set(Calendar.HOUR_OF_DAY, alarm.hour)
                    next.set(Calendar.MINUTE, alarm.minute)
                    next.set(Calendar.SECOND, 0)
                    next.set(Calendar.MILLISECOND, 0)
                }
            }
        }

        var matched = false
        for (offset in 0..366) {
            if (matchesRecurrenceDate(next, alarm)) {
                matched = true
                break
            }
            next.add(Calendar.DAY_OF_YEAR, 1)
        }
        if (matched) {
            scheduleExactAt(context, alarm, next.timeInMillis, isSnooze = false)
        }
    }

    fun scheduleSnooze(context: Context, alarm: StoredAlarm, minutes: Int) {
        val triggerAt = System.currentTimeMillis() + minutes.coerceIn(1, 60) * 60_000L
        val snoozeAlarm = alarm.copy(id = alarm.id + 500_000)
        scheduleExactAt(context, snoozeAlarm, triggerAt, isSnooze = true)
    }

    private fun scheduleExactAt(
        context: Context,
        alarm: StoredAlarm,
        triggerAtMillis: Long,
        isSnooze: Boolean,
    ) {
        val alarmManager = context.getSystemService(Context.ALARM_SERVICE) as AlarmManager
        val intent = buildAlarmIntent(context, alarm, isSnooze)
        val pending = PendingIntent.getBroadcast(
            context,
            alarm.id,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )

        val launchIntent = context.packageManager.getLaunchIntentForPackage(context.packageName)
        val showPending = if (launchIntent != null) {
            PendingIntent.getActivity(
                context,
                alarm.id,
                launchIntent,
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
        } else {
            pending
        }

        // setAlarmClock is Android's highest-priority alarm API: wakes through Doze mode
        // and displays the native system alarm clock indicator.
        val info = AlarmManager.AlarmClockInfo(triggerAtMillis, showPending)
        try {
            alarmManager.setAlarmClock(info, pending)
        } catch (_: SecurityException) {
            alarmManager.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, triggerAtMillis, pending)
        }
    }

    fun cancelAll(context: Context) {
        val alarmManager = context.getSystemService(Context.ALARM_SERVICE) as AlarmManager
        for (alarm in AlarmStorage.loadAlarms(context)) {
            for (reqId in listOf(alarm.id, alarm.id + 500_000)) {
                val intent = Intent(context, MedAlarmReceiver::class.java).apply {
                    action = ACTION_FIRE_ALARM
                }
                val pending = PendingIntent.getBroadcast(
                    context,
                    reqId,
                    intent,
                    PendingIntent.FLAG_NO_CREATE or PendingIntent.FLAG_IMMUTABLE,
                )
                if (pending != null) {
                    alarmManager.cancel(pending)
                    pending.cancel()
                }
            }
        }
    }

    fun syncAll(context: Context, alarms: List<StoredAlarm>) {
        cancelAll(context)
        AlarmStorage.saveAlarms(context, alarms)
        for (alarm in alarms) {
            scheduleNextOccurrence(context, alarm)
        }
    }
}
