package pl.medjournal.alarm

import android.app.KeyguardManager
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.graphics.Typeface
import android.os.Build
import android.os.Bundle
import android.view.Gravity
import android.view.WindowManager
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity

class MedAlarmActivity : AppCompatActivity() {

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O_MR1) {
            setShowWhenLocked(true)
            setTurnScreenOn(true)
            val km = getSystemService(Context.KEYGUARD_SERVICE) as KeyguardManager
            km.requestDismissKeyguard(this, null)
        } else {
            @Suppress("DEPRECATION")
            window.addFlags(
                WindowManager.LayoutParams.FLAG_SHOW_WHEN_LOCKED or
                    WindowManager.LayoutParams.FLAG_TURN_SCREEN_ON or
                    WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON
            )
        }
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)

        val alarmId = intent.getIntExtra(AlarmScheduler.EXTRA_ALARM_ID, 1)
        val medId = intent.getStringExtra(AlarmScheduler.EXTRA_MED_ID) ?: ""
        val medName = intent.getStringExtra(AlarmScheduler.EXTRA_MED_NAME) ?: "Medication"
        val dosage = intent.getStringExtra(AlarmScheduler.EXTRA_DOSAGE) ?: ""
        val scheduledTime = intent.getStringExtra(AlarmScheduler.EXTRA_SCHEDULED_TIME) ?: ""
        val snoozeMin = intent.getIntExtra(AlarmScheduler.EXTRA_SNOOZE_MIN, 10)
        val labelTitle = intent.getStringExtra(AlarmScheduler.EXTRA_LABEL_TITLE) ?: "Medication alarm"
        val labelTake = intent.getStringExtra(AlarmScheduler.EXTRA_LABEL_TAKE) ?: "Taken now"
        val labelSnooze = intent.getStringExtra(AlarmScheduler.EXTRA_LABEL_SNOOZE) ?: "Snooze"
        val labelDismiss = intent.getStringExtra(AlarmScheduler.EXTRA_LABEL_DISMISS) ?: "Dismiss"

        val density = resources.displayMetrics.density
        fun dp(v: Int) = (v * density).toInt()

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER
            setBackgroundColor(Color.parseColor("#0F1417"))
            setPadding(dp(28), dp(48), dp(28), dp(48))
        }

        val titleView = TextView(this).apply {
            text = labelTitle
            setTextColor(Color.parseColor("#FBBF24"))
            textSize = 18f
            typeface = Typeface.DEFAULT_BOLD
            gravity = Gravity.CENTER
        }

        val timeView = TextView(this).apply {
            text = scheduledTime
            setTextColor(Color.WHITE)
            textSize = 54f
            typeface = Typeface.DEFAULT_BOLD
            gravity = Gravity.CENTER
            setPadding(0, dp(16), 0, dp(8))
        }

        val medView = TextView(this).apply {
            text = "$medName\n$dosage".trim()
            setTextColor(Color.parseColor("#EEF3F5"))
            textSize = 26f
            typeface = Typeface.DEFAULT_BOLD
            gravity = Gravity.CENTER
            setPadding(0, dp(8), 0, dp(36))
        }

        val takeBtn = Button(this).apply {
            text = labelTake
            textSize = 20f
            typeface = Typeface.DEFAULT_BOLD
            setTextColor(Color.parseColor("#062825"))
            setBackgroundColor(Color.parseColor("#2DD4BF"))
            minimumHeight = dp(64)
            setOnClickListener {
                AlarmStorage.recordPendingAction(this@MedAlarmActivity, medId, scheduledTime, "taken")
                stopService(Intent(this@MedAlarmActivity, MedAlarmService::class.java))
                packageManager.getLaunchIntentForPackage(packageName)?.let { launch ->
                    launch.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
                    startActivity(launch)
                }
                finish()
            }
        }

        val snoozeBtn = Button(this).apply {
            text = "$labelSnooze ($snoozeMin min)"
            textSize = 17f
            setTextColor(Color.WHITE)
            setBackgroundColor(Color.parseColor("#2E3B46"))
            minimumHeight = dp(56)
            setOnClickListener {
                val snoozeIntent = Intent(this@MedAlarmActivity, MedAlarmReceiver::class.java).apply {
                    action = AlarmScheduler.ACTION_SNOOZE
                    putExtra(AlarmScheduler.EXTRA_ALARM_ID, alarmId)
                    putExtra(AlarmScheduler.EXTRA_SNOOZE_MIN, snoozeMin)
                }
                sendBroadcast(snoozeIntent)
                finish()
            }
        }

        val dismissBtn = Button(this).apply {
            text = labelDismiss
            textSize = 15f
            setTextColor(Color.parseColor("#A2B2BD"))
            setBackgroundColor(Color.TRANSPARENT)
            minimumHeight = dp(48)
            setOnClickListener {
                stopService(Intent(this@MedAlarmActivity, MedAlarmService::class.java))
                finish()
            }
        }

        val btnParams = LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT,
            LinearLayout.LayoutParams.WRAP_CONTENT,
        ).apply {
            bottomMargin = dp(14)
        }

        root.addView(titleView)
        root.addView(timeView)
        root.addView(medView)
        root.addView(takeBtn, btnParams)
        root.addView(snoozeBtn, btnParams)
        root.addView(dismissBtn, btnParams)

        setContentView(root)
    }
}
