//! Core domain logic, SQLite storage, i18n, and report exporters for Med Journal.

pub mod classification;
pub mod error;
pub mod export;
pub mod i18n;
pub mod models;
pub mod storage;

pub use classification::BpCategory;
pub use error::{CoreError, CoreResult};
pub use export::{BackupBundle, ExportOptions, ImportSummary};
pub use i18n::Locale;
pub use models::*;
pub use storage::Database;

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn bp_crud_averages_and_stats() {
        let db = Database::open_in_memory().unwrap();

        let created = db
            .create_blood_pressure(&NewBloodPressureEntry {
                measured_at: "2026-11-26T07:30".into(),
                systolic: 138,
                diastolic: 86,
                pulse: Some(72),
                systolic_2: Some(134),
                diastolic_2: Some(84),
                pulse_2: Some(70),
                day_period: DayPeriod::Morning,
                arm: Arm::Left,
                posture: Posture::Sitting,
                medication_relation: MedicationRelation::BeforeMeds,
                arrhythmia_detected: false,
                symptoms: vec!["headache".into()],
                notes: "Before breakfast".into(),
            })
            .unwrap();

        assert_eq!(created.measured_at, "2026-11-26T07:30:00");
        assert_eq!(created.avg_systolic, 136);
        assert_eq!(created.avg_diastolic, 85);
        assert_eq!(created.avg_pulse, Some(71));
        assert_eq!(created.category, BpCategory::HypertensionGrade1);

        let list = db.list_blood_pressure(&DateRangeFilter::default()).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].symptoms, vec!["headache"]);

        let summary = db
            .dashboard_summary(NaiveDate::from_ymd_opt(2026, 11, 26).unwrap())
            .unwrap();
        assert_eq!(summary.bp_7d.count, 1);
        assert_eq!(summary.bp_7d.elevated_home_count, 1);
        assert_eq!(summary.bp_7d.morning_avg_systolic, Some(136));

        db.delete_blood_pressure(&created.id).unwrap();
        assert!(
            db.list_blood_pressure(&DateRangeFilter::default())
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn bp_rejects_invalid_values_with_localized_errors() {
        let db = Database::open_in_memory().unwrap();
        let bad = db
            .create_blood_pressure(&NewBloodPressureEntry {
                measured_at: "2026-11-26T08:00:00".into(),
                systolic: 80,
                diastolic: 90,
                pulse: Some(70),
                systolic_2: None,
                diastolic_2: None,
                pulse_2: None,
                day_period: DayPeriod::Morning,
                arm: Arm::Left,
                posture: Posture::Sitting,
                medication_relation: MedicationRelation::BeforeMeds,
                arrhythmia_detected: false,
                symptoms: vec![],
                notes: String::new(),
            })
            .unwrap_err();

        assert!(matches!(bad, CoreError::Validation(_)));
        let en = bad.localize(Locale::En);
        let pl = bad.localize(Locale::Pl);
        assert!(en.contains("Reading 1") && en.contains("systolic"));
        assert!(pl.contains("1. pomiar") && pl.contains("skurczowe"));
    }

    #[test]
    fn seizure_daily_log_meds_and_settings_roundtrip() {
        let db = Database::open_in_memory().unwrap();

        let seizure = db
            .create_seizure(&NewSeizureEntry {
                occurred_at: "2026-11-24T21:15:00".into(),
                duration_seconds: Some(95),
                used_stopwatch: true,
                consciousness: ConsciousnessState::Impaired,
                seizure_types: vec!["focal_motor".into(), "automatisms".into()],
                aura_present: true,
                aura_symptoms: vec!["epigastric".into()],
                triggers: vec!["sleep_deprivation".into(), "high_stress".into()],
                post_ictal_symptoms: vec!["drowsiness".into(), "headache".into()],
                recovery_minutes: Some(20),
                injury_occurred: false,
                injury_details: String::new(),
                rescue_med_given: false,
                rescue_med_details: String::new(),
                emergency_called: false,
                reporter: Reporter::Witness,
                notes: "Observed by spouse".into(),
            })
            .unwrap();
        assert_eq!(seizure.duration_seconds, Some(95));

        let log = db
            .upsert_daily_log(&DailyLogEntry {
                date: "2026-11-26".into(),
                meds_taken: true,
                missed_meds_note: String::new(),
                sleep_hours: Some(7.5),
                sleep_quality: Some(SleepQuality::Good),
                stress_level: Some(2),
                side_effects: vec!["daytime_drowsiness".into()],
                cycle_phase: Some(CyclePhase::Follicular),
                notes: "Calm day".into(),
            })
            .unwrap();
        assert_eq!(log.cycle_phase, Some(CyclePhase::Follicular));

        let med = db
            .create_medication(&NewMedication {
                name: "Levetiracetam".into(),
                dosage: "500 mg".into(),
                schedule: "2x daily (12h)".into(),
                category: MedicationCategory::Epilepsy,
                active: true,
                started_at: Some("2025-05-01".into()),
                changed_at: None,
                notes: String::new(),
                reminder_enabled: true,
                reminder_times: vec!["20:00".into(), "08:00".into()],
                reminder_frequency: ReminderFrequency::Daily,
                reminder_weekdays: vec![],
                reminder_interval_days: 2,
                reminder_start_date: None,
            })
            .unwrap();
        assert_eq!(med.category, MedicationCategory::Epilepsy);
        assert_eq!(med.reminder_times, vec!["08:00", "20:00"]);

        let schedule = db.get_daily_dose_schedule("2026-11-26").unwrap();
        assert_eq!(schedule.len(), 2);
        assert_eq!(schedule[0].scheduled_time, "08:00");
        assert!(schedule[0].intake.is_none());

        let intake = db
            .record_medication_intake(&NewMedicationIntake {
                medication_id: med.id.clone(),
                scheduled_date: "2026-11-26".into(),
                scheduled_time: Some("08:00".into()),
                status: IntakeStatus::Taken,
                taken_at: "2026-11-26T08:03:15".into(),
                notes: String::new(),
            })
            .unwrap();
        assert_eq!(intake.taken_at, "2026-11-26T08:03:15");

        let updated_schedule = db.get_daily_dose_schedule("2026-11-26").unwrap();
        assert!(updated_schedule[0].intake.is_some());
        assert!(updated_schedule[1].intake.is_none());

        let settings = db
            .save_settings(&AppSettings {
                theme: ThemePreference::Dark,
                language: LanguagePreference::Pl,
                default_arm: Arm::Right,
                default_posture: Posture::Sitting,
                show_cycle_tracking: true,
                patient_label: "J.K.".into(),
                diagnosis_note: "Focal epilepsy, hypertension".into(),
                alarm_mode: true,
                alarm_sound_uri: "content://media/internal/audio/media/42".into(),
                alarm_sound_name: "Argon".into(),
                alarm_snooze_minutes: 15,
                alarm_vibrate: true,
            })
            .unwrap();
        assert_eq!(db.get_settings().unwrap(), settings);

        let summary = db
            .dashboard_summary(NaiveDate::from_ymd_opt(2026, 11, 26).unwrap())
            .unwrap();
        assert_eq!(summary.seizure_stats.total_count, 1);
        assert_eq!(summary.seizure_stats.days_since_last, Some(2));
        assert_eq!(summary.active_medications_count, 1);
        assert!(summary.today_log.is_some());
    }

    #[test]
    fn export_csv_json_import_and_pdf_in_en_and_pl() {
        let db = Database::open_in_memory().unwrap();
        db.save_settings(&AppSettings {
            patient_label: "Żaneta Łącka".into(),
            diagnosis_note: "Focal epilepsy, hypertension".into(),
            ..AppSettings::default()
        })
        .unwrap();
        let med = db
            .create_medication(&NewMedication {
                name: "Lamotrigine".into(),
                dosage: "100 mg".into(),
                schedule: "morning & evening".into(),
                category: MedicationCategory::Epilepsy,
                active: true,
                started_at: Some("2026-01-10".into()),
                changed_at: None,
                notes: "Well tolerated".into(),
                reminder_enabled: true,
                reminder_times: vec!["08:00".into(), "20:00".into()],
                reminder_frequency: ReminderFrequency::Daily,
                reminder_weekdays: vec![],
                reminder_interval_days: 2,
                reminder_start_date: None,
            })
            .unwrap();
        db.record_medication_intake(&NewMedicationIntake {
            medication_id: med.id,
            scheduled_date: "2026-11-25".into(),
            scheduled_time: Some("08:00".into()),
            status: IntakeStatus::Taken,
            taken_at: "2026-11-25T08:02:10".into(),
            notes: String::new(),
        })
        .unwrap();
        db.create_blood_pressure(&NewBloodPressureEntry {
            measured_at: "2026-11-25T08:00:00".into(),
            systolic: 128,
            diastolic: 82,
            pulse: Some(68),
            systolic_2: Some(124),
            diastolic_2: Some(80),
            pulse_2: Some(66),
            day_period: DayPeriod::Morning,
            arm: Arm::Left,
            posture: Posture::Sitting,
            medication_relation: MedicationRelation::BeforeMeds,
            arrhythmia_detected: false,
            symptoms: vec!["headache".into()],
            notes: "Before breakfast".into(),
        })
        .unwrap();
        db.create_seizure(&NewSeizureEntry {
            occurred_at: "2026-11-25T22:10:00".into(),
            duration_seconds: Some(75),
            used_stopwatch: true,
            consciousness: ConsciousnessState::Impaired,
            seizure_types: vec!["focal_motor".into()],
            aura_present: true,
            aura_symptoms: vec!["epigastric".into()],
            triggers: vec!["sleep_deprivation".into()],
            post_ictal_symptoms: vec!["drowsiness".into(), "confusion".into()],
            recovery_minutes: Some(15),
            injury_occurred: false,
            injury_details: String::new(),
            rescue_med_given: false,
            rescue_med_details: String::new(),
            emergency_called: false,
            reporter: Reporter::Witness,
            notes: "Żółć gęślą jaźń".into(),
        })
        .unwrap();
        db.upsert_daily_log(&DailyLogEntry {
            date: "2026-11-25".into(),
            meds_taken: true,
            missed_meds_note: String::new(),
            sleep_hours: Some(6.5),
            sleep_quality: Some(SleepQuality::Fair),
            stress_level: Some(3),
            side_effects: vec!["daytime_drowsiness".into()],
            cycle_phase: Some(CyclePhase::Luteal),
            notes: "Late bedtime".into(),
        })
        .unwrap();

        let opts_pl = ExportOptions {
            locale: Locale::Pl,
            ..ExportOptions::default()
        };
        let opts_en = ExportOptions {
            locale: Locale::En,
            ..ExportOptions::default()
        };

        // Polish CSV checks
        let bp_csv_pl = db
            .export_blood_pressure_csv(&opts_pl.date_filter(), Locale::Pl)
            .unwrap();
        assert!(bp_csv_pl.starts_with('\u{FEFF}'));
        assert!(bp_csv_pl.contains("Średnia SYS"));
        assert!(bp_csv_pl.contains("ból głowy"));

        // English CSV checks
        let bp_csv_en = db
            .export_blood_pressure_csv(&opts_en.date_filter(), Locale::En)
            .unwrap();
        assert!(bp_csv_en.contains("Mean SYS"));
        assert!(bp_csv_en.contains("headache"));

        let sz_csv_en = db
            .export_seizures_csv(&opts_en.date_filter(), Locale::En)
            .unwrap();
        assert!(sz_csv_en.contains("sleep deprivation"));

        let daily_csv_pl = db
            .export_daily_logs_csv(&opts_pl.date_filter(), Locale::Pl)
            .unwrap();
        assert!(daily_csv_pl.contains("Faza lutealna"));

        let intakes_csv_pl = db
            .export_medication_intakes_csv(&opts_pl.date_filter(), Locale::Pl)
            .unwrap();
        assert!(intakes_csv_pl.contains("Lamotrigine"));
        assert!(intakes_csv_pl.contains("Przyjęto"));

        // JSON backup + restore
        let json = db.export_json(&opts_en).unwrap();
        let mut restored = Database::open_in_memory().unwrap();
        let summary = restored.import_json(&json, true).unwrap();
        assert_eq!(summary.blood_pressure_imported, 1);
        assert_eq!(summary.seizures_imported, 1);
        assert_eq!(summary.daily_logs_imported, 1);
        assert_eq!(summary.medications_imported, 1);
        assert_eq!(summary.medication_intakes_imported, 1);
        assert!(summary.settings_restored);

        // PDF generation in both locales (add extra readings to exercise all vector charts)
        db.create_blood_pressure(&NewBloodPressureEntry {
            measured_at: "2026-11-26T20:00:00".into(),
            systolic: 142,
            diastolic: 88,
            pulse: Some(74),
            systolic_2: None,
            diastolic_2: None,
            pulse_2: None,
            day_period: DayPeriod::Evening,
            arm: Arm::Left,
            posture: Posture::Sitting,
            medication_relation: MedicationRelation::AfterMeds,
            arrhythmia_detected: false,
            symptoms: vec![],
            notes: String::new(),
        })
        .unwrap();
        db.upsert_daily_log(&DailyLogEntry {
            date: "2026-11-26".into(),
            meds_taken: false,
            missed_meds_note: "Delayed evening dose".into(),
            sleep_hours: Some(5.5),
            sleep_quality: Some(SleepQuality::Poor),
            stress_level: Some(4),
            side_effects: vec![],
            cycle_phase: None,
            notes: String::new(),
        })
        .unwrap();

        let pdf_pl = db.export_pdf(&opts_pl).unwrap();
        let pdf_en = db.export_pdf(&opts_en).unwrap();
        assert!(pdf_pl.starts_with(b"%PDF-") && pdf_pl.len() > 2_500);
        assert!(pdf_en.starts_with(b"%PDF-") && pdf_en.len() > 2_500);
    }

    #[test]
    fn medication_recurrence_weekdays_and_every_n_days() {
        let db = Database::open_in_memory().unwrap();

        // 2x per week: Monday (1) and Thursday (4)
        let weekly = db
            .create_medication(&NewMedication {
                name: "Vitamin D3".into(),
                dosage: "4000 IU".into(),
                schedule: "Mon & Thu".into(),
                category: MedicationCategory::Other,
                active: true,
                started_at: None,
                changed_at: None,
                notes: String::new(),
                reminder_enabled: true,
                reminder_times: vec!["09:00".into()],
                reminder_frequency: ReminderFrequency::Weekdays,
                reminder_weekdays: vec![4, 1, 4],
                reminder_interval_days: 2,
                reminder_start_date: None,
            })
            .unwrap();
        assert_eq!(weekly.reminder_weekdays, vec![1, 4]);
        assert_eq!(weekly.frequency_label(Locale::Pl), "Pn, Cz");
        assert_eq!(weekly.frequency_label(Locale::En), "Mon, Thu");

        // Every 2 days anchored on 2026-11-26 (Thursday)
        let every_two = db
            .create_medication(&NewMedication {
                name: "Iron".into(),
                dosage: "100 mg".into(),
                schedule: "Every other day".into(),
                category: MedicationCategory::Other,
                active: true,
                started_at: None,
                changed_at: None,
                notes: String::new(),
                reminder_enabled: true,
                reminder_times: vec!["08:00".into()],
                reminder_frequency: ReminderFrequency::EveryNDays,
                reminder_weekdays: vec![],
                reminder_interval_days: 2,
                reminder_start_date: Some("2026-11-26".into()),
            })
            .unwrap();
        assert_eq!(every_two.frequency_label(Locale::Pl), "Co 2 dni");

        // 2026-11-26 is Thursday: both Mon/Thu and Every-2-days(start 11-26) match
        let thu = db.get_daily_dose_schedule("2026-11-26").unwrap();
        assert_eq!(thu.len(), 2);

        // 2026-11-27 is Friday: neither matches
        let fri = db.get_daily_dose_schedule("2026-11-27").unwrap();
        assert!(fri.is_empty());

        // 2026-11-28 is Saturday: only Every-2-days matches (+2 days)
        let sat = db.get_daily_dose_schedule("2026-11-28").unwrap();
        assert_eq!(sat.len(), 1);
        assert_eq!(sat[0].medication_name, "Iron");

        // 2026-11-30 is Monday: both Mon/Thu and Every-2-days (+4 days) match
        let mon = db.get_daily_dose_schedule("2026-11-30").unwrap();
        assert_eq!(mon.len(), 2);

        // 2026-11-25 is Wednesday (before anchor 11-26): neither matches
        let wed = db.get_daily_dose_schedule("2026-11-25").unwrap();
        assert!(wed.is_empty());
    }
}
