//! Core domain logic, SQLite storage, and report exporters for Med Journal.

pub mod classification;
pub mod error;
pub mod models;
pub mod storage;

pub use classification::BpCategory;
pub use error::{CoreError, CoreResult};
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
}
