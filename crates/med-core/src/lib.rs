//! Core domain logic, SQLite storage, and report exporters for Med Journal.

pub mod classification;
pub mod error;
pub mod export;
pub mod models;
pub mod storage;

pub use classification::BpCategory;
pub use error::{CoreError, CoreResult};
pub use export::{BackupBundle, ExportOptions, ImportSummary};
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
                symptoms: vec!["ból głowy".into()],
                notes: "Przed śniadaniem".into(),
            })
            .unwrap();

        assert_eq!(created.measured_at, "2026-11-26T07:30:00");
        assert_eq!(created.avg_systolic, 136);
        assert_eq!(created.avg_diastolic, 85);
        assert_eq!(created.avg_pulse, Some(71));
        assert_eq!(created.category, BpCategory::HypertensionGrade1);

        let list = db.list_blood_pressure(&DateRangeFilter::default()).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].symptoms, vec!["ból głowy"]);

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
    fn bp_rejects_invalid_values() {
        let db = Database::open_in_memory().unwrap();
        let bad = db.create_blood_pressure(&NewBloodPressureEntry {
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
        });
        assert!(matches!(bad, Err(CoreError::Validation(_))));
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
                seizure_types: vec!["ogniskowy ruchowy".into(), "automatyzmy".into()],
                aura_present: true,
                aura_symptoms: vec!["uczucie w żołądku".into()],
                triggers: vec!["niedobór snu".into(), "silny stres".into()],
                post_ictal_symptoms: vec!["senność".into(), "ból głowy".into()],
                recovery_minutes: Some(20),
                injury_occurred: false,
                injury_details: String::new(),
                rescue_med_given: false,
                rescue_med_details: String::new(),
                emergency_called: false,
                reporter: Reporter::Witness,
                notes: "Obserwował mąż".into(),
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
                side_effects: vec!["senność".into()],
                cycle_phase: Some(CyclePhase::Follicular),
                notes: "Spokojny dzień".into(),
            })
            .unwrap();
        assert_eq!(log.cycle_phase, Some(CyclePhase::Follicular));

        let med = db
            .create_medication(&NewMedication {
                name: "Levetiracetam".into(),
                dosage: "500 mg".into(),
                schedule: "2x dziennie (rano i wieczorem)".into(),
                category: MedicationCategory::Epilepsy,
                active: true,
                started_at: Some("2025-05-01".into()),
                changed_at: None,
                notes: String::new(),
            })
            .unwrap();
        assert_eq!(med.category, MedicationCategory::Epilepsy);

        let settings = db
            .save_settings(&AppSettings {
                theme: ThemePreference::Dark,
                default_arm: Arm::Right,
                default_posture: Posture::Sitting,
                show_cycle_tracking: true,
                patient_label: "J.K.".into(),
                diagnosis_note: "Padaczka ogniskowa, nadciśnienie I st.".into(),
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
    fn export_csv_json_import_and_pdf_with_polish_chars() {
        let db = Database::open_in_memory().unwrap();
        db.save_settings(&AppSettings {
            patient_label: "Żaneta Łącka".into(),
            diagnosis_note: "Padaczka ogniskowa, nadciśnienie tętnicze".into(),
            ..AppSettings::default()
        })
        .unwrap();
        db.create_medication(&NewMedication {
            name: "Lamotrygina".into(),
            dosage: "100 mg".into(),
            schedule: "rano i wieczorem".into(),
            category: MedicationCategory::Epilepsy,
            active: true,
            started_at: Some("2026-01-10".into()),
            changed_at: None,
            notes: "Dobrze tolerowana".into(),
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
            symptoms: vec!["ból głowy".into()],
            notes: "Śniadanie po pomiarze".into(),
        })
        .unwrap();
        db.create_seizure(&NewSeizureEntry {
            occurred_at: "2026-11-25T22:10:00".into(),
            duration_seconds: Some(75),
            used_stopwatch: true,
            consciousness: ConsciousnessState::Impaired,
            seizure_types: vec!["ogniskowy ruchowy".into()],
            aura_present: true,
            aura_symptoms: vec!["uczucie w żołądku".into()],
            triggers: vec!["niedobór snu".into()],
            post_ictal_symptoms: vec!["senność".into(), "splątanie".into()],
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
            side_effects: vec!["senność".into()],
            cycle_phase: Some(CyclePhase::Luteal),
            notes: "Późne pójście spać".into(),
        })
        .unwrap();

        let opts = ExportOptions::default();

        // CSV checks (UTF-8 BOM + Polish headers/content)
        let bp_csv = db.export_blood_pressure_csv(&opts.date_filter()).unwrap();
        assert!(bp_csv.starts_with('\u{FEFF}'));
        assert!(bp_csv.contains("Średnia SYS"));
        assert!(bp_csv.contains("ból głowy"));

        let sz_csv = db.export_seizures_csv(&opts.date_filter()).unwrap();
        assert!(sz_csv.contains("niedobór snu"));

        let daily_csv = db.export_daily_logs_csv(&opts.date_filter()).unwrap();
        assert!(daily_csv.contains("Faza lutealna"));

        // JSON backup + restore into clean DB
        let json = db.export_json(&opts).unwrap();
        let mut restored = Database::open_in_memory().unwrap();
        let summary = restored.import_json(&json, true).unwrap();
        assert_eq!(summary.blood_pressure_imported, 1);
        assert_eq!(summary.seizures_imported, 1);
        assert_eq!(summary.daily_logs_imported, 1);
        assert_eq!(summary.medications_imported, 1);
        assert!(summary.settings_restored);
        assert_eq!(restored.get_settings().unwrap().patient_label, "Żaneta Łącka");

        // PDF generation check
        let pdf = db.export_pdf(&opts).unwrap();
        assert!(pdf.starts_with(b"%PDF-"));
        assert!(pdf.len() > 2_000);
    }
}
