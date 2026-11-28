package pl.medjournal.alarm

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

data class StoredAlarm(
    val id: Int,
    val medicationId: String,
    val medicationName: String,
    val dosage: String,
    val scheduledTime: String,
    val hour: Int,
    val minute: Int,
    val frequency: String = "daily",
    val weekdays: List<Int> = emptyList(),
    val intervalDays: Int = 2,
    val startDate: String = "",
    val soundUri: String,
    val vibrate: Boolean,
    val snoozeMinutes: Int,
    val labelTitle: String,
    val labelTake: String,
    val labelSnooze: String,
    val labelDismiss: String,
) {
    fun toJson(): JSONObject = JSONObject().apply {
        put("id", id)
        put("medicationId", medicationId)
        put("medicationName", medicationName)
        put("dosage", dosage)
        put("scheduledTime", scheduledTime)
        put("hour", hour)
        put("minute", minute)
        put("frequency", frequency)
        put("weekdays", JSONArray().apply { weekdays.forEach { put(it) } })
        put("intervalDays", intervalDays)
        put("startDate", startDate)
        put("soundUri", soundUri)
        put("vibrate", vibrate)
        put("snoozeMinutes", snoozeMinutes)
        put("labelTitle", labelTitle)
        put("labelTake", labelTake)
        put("labelSnooze", labelSnooze)
        put("labelDismiss", labelDismiss)
    }

    companion object {
        fun fromJson(obj: JSONObject): StoredAlarm {
            val parsedWeekdays = mutableListOf<Int>()
            obj.optJSONArray("weekdays")?.let { arr ->
                for (i in 0 until arr.length()) {
                    val day = arr.optInt(i, -1)
                    if (day in 1..7) parsedWeekdays.add(day)
                }
            }
            return StoredAlarm(
                id = obj.optInt("id", 1),
                medicationId = obj.optString("medicationId", ""),
                medicationName = obj.optString("medicationName", ""),
                dosage = obj.optString("dosage", ""),
                scheduledTime = obj.optString("scheduledTime", "08:00"),
                hour = obj.optInt("hour", 8),
                minute = obj.optInt("minute", 0),
                frequency = obj.optString("frequency", "daily"),
                weekdays = parsedWeekdays.distinct().sorted(),
                intervalDays = obj.optInt("intervalDays", 2).coerceIn(2, 365),
                startDate = obj.optString("startDate", ""),
                soundUri = obj.optString("soundUri", ""),
                vibrate = obj.optBoolean("vibrate", true),
                snoozeMinutes = obj.optInt("snoozeMinutes", 10).coerceIn(1, 60),
                labelTitle = obj.optString("labelTitle", "Medication alarm"),
                labelTake = obj.optString("labelTake", "Taken now"),
                labelSnooze = obj.optString("labelSnooze", "Snooze"),
                labelDismiss = obj.optString("labelDismiss", "Dismiss"),
            )
        }
    }
}

object AlarmStorage {
    private const val PREFS_NAME = "med_journal_alarms"
    private const val KEY_ALARMS = "alarms_json"
    private const val KEY_PENDING_ACTIONS = "pending_actions_json"

    private fun prefs(context: Context) =
        context.applicationContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)

    fun saveAlarms(context: Context, alarms: List<StoredAlarm>) {
        val arr = JSONArray()
        alarms.forEach { arr.put(it.toJson()) }
        prefs(context).edit().putString(KEY_ALARMS, arr.toString()).apply()
    }

    fun loadAlarms(context: Context): List<StoredAlarm> {
        val raw = prefs(context).getString(KEY_ALARMS, null) ?: return emptyList()
        return try {
            val arr = JSONArray(raw)
            (0 until arr.length()).map { StoredAlarm.fromJson(arr.getJSONObject(it)) }
        } catch (_: Exception) {
            emptyList()
        }
    }

    fun findAlarm(context: Context, id: Int): StoredAlarm? =
        loadAlarms(context).firstOrNull { it.id == id }

    fun recordPendingAction(
        context: Context,
        medicationId: String,
        scheduledTime: String,
        status: String,
    ) {
        if (medicationId.isBlank()) return
        val now = Date()
        val dateStr = SimpleDateFormat("yyyy-MM-dd", Locale.US).format(now)
        val tsStr = SimpleDateFormat("yyyy-MM-dd'T'HH:mm:ss", Locale.US).format(now)

        val arr = try {
            JSONArray(prefs(context).getString(KEY_PENDING_ACTIONS, "[]"))
        } catch (_: Exception) {
            JSONArray()
        }
        arr.put(
            JSONObject().apply {
                put("medicationId", medicationId)
                put("scheduledDate", dateStr)
                put("scheduledTime", scheduledTime)
                put("status", status)
                put("actedAt", tsStr)
            }
        )
        prefs(context).edit().putString(KEY_PENDING_ACTIONS, arr.toString()).apply()
    }

    fun drainPendingActions(context: Context): JSONArray {
        val p = prefs(context)
        val raw = p.getString(KEY_PENDING_ACTIONS, "[]") ?: "[]"
        p.edit().putString(KEY_PENDING_ACTIONS, "[]").apply()
        return try {
            JSONArray(raw)
        } catch (_: Exception) {
            JSONArray()
        }
    }
}
