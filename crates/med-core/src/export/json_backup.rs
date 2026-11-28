use crate::error::{CoreError, CoreResult};
use crate::export::ExportOptions;
use crate::models::{
    AppSettings, BloodPressureEntry, DailyLogEntry, Medication, MedicationIntake,
    NewBloodPressureEntry, NewMedication, NewMedicationIntake, NewSeizureEntry, SeizureEntry,
};
use crate::storage::Database;
use serde::{Deserialize, Serialize};

pub const BACKUP_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupBundle {
    pub schema_version: u32,
    pub exported_at: String,
    pub settings: Option<AppSettings>,
    pub medications: Vec<Medication>,
    #[serde(default)]
    pub medication_intakes: Vec<MedicationIntake>,
    pub blood_pressure: Vec<BloodPressureEntry>,
    pub seizures: Vec<SeizureEntry>,
    pub daily_logs: Vec<DailyLogEntry>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportSummary {
    pub blood_pressure_imported: usize,
    pub seizures_imported: usize,
    pub daily_logs_imported: usize,
    pub medications_imported: usize,
    pub medication_intakes_imported: usize,
    pub settings_restored: bool,
}

impl Database {
    pub fn export_json(&self, options: &ExportOptions) -> CoreResult<String> {
        let filter = options.date_filter();
        let bundle = BackupBundle {
            schema_version: BACKUP_SCHEMA_VERSION,
            exported_at: chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string(),
            settings: Some(self.get_settings()?),
            medications: if options.include_medications {
                self.list_medications(false)?
            } else {
                Vec::new()
            },
            medication_intakes: if options.include_medications {
                self.list_medication_intakes(&filter)?
            } else {
                Vec::new()
            },
            blood_pressure: if options.include_blood_pressure {
                self.list_blood_pressure(&filter)?
            } else {
                Vec::new()
            },
            seizures: if options.include_seizures {
                self.list_seizures(&filter)?
            } else {
                Vec::new()
            },
            daily_logs: if options.include_daily_logs {
                self.list_daily_logs(&filter)?
            } else {
                Vec::new()
            },
        };
        Ok(serde_json::to_string_pretty(&bundle)?)
    }

    pub fn import_json(
        &mut self,
        json_content: &str,
        restore_settings: bool,
    ) -> CoreResult<ImportSummary> {
        let bundle: BackupBundle = serde_json::from_str(json_content)?;
        if bundle.schema_version == 0 || bundle.schema_version > BACKUP_SCHEMA_VERSION {
            return Err(CoreError::validation_params(
                "err.backup.unsupported_version",
                vec![("version", bundle.schema_version.to_string())],
            ));
        }

        // Validate all entries before writing anything.
        for bp in &bundle.blood_pressure {
            NewBloodPressureEntry {
                measured_at: bp.measured_at.clone(),
                systolic: bp.systolic,
                diastolic: bp.diastolic,
                pulse: bp.pulse,
                systolic_2: bp.systolic_2,
                diastolic_2: bp.diastolic_2,
                pulse_2: bp.pulse_2,
                day_period: bp.day_period,
                arm: bp.arm,
                posture: bp.posture,
                medication_relation: bp.medication_relation,
                arrhythmia_detected: bp.arrhythmia_detected,
                symptoms: bp.symptoms.clone(),
                notes: bp.notes.clone(),
            }
            .validate()?;
        }
        for sz in &bundle.seizures {
            NewSeizureEntry {
                occurred_at: sz.occurred_at.clone(),
                duration_seconds: sz.duration_seconds,
                used_stopwatch: sz.used_stopwatch,
                consciousness: sz.consciousness,
                seizure_types: sz.seizure_types.clone(),
                aura_present: sz.aura_present,
                aura_symptoms: sz.aura_symptoms.clone(),
                triggers: sz.triggers.clone(),
                post_ictal_symptoms: sz.post_ictal_symptoms.clone(),
                recovery_minutes: sz.recovery_minutes,
                injury_occurred: sz.injury_occurred,
                injury_details: sz.injury_details.clone(),
                rescue_med_given: sz.rescue_med_given,
                rescue_med_details: sz.rescue_med_details.clone(),
                emergency_called: sz.emergency_called,
                reporter: sz.reporter,
                notes: sz.notes.clone(),
            }
            .validate()?;
        }
        for log in &bundle.daily_logs {
            log.validate()?;
        }
        for med in &bundle.medications {
            NewMedication {
                name: med.name.clone(),
                dosage: med.dosage.clone(),
                schedule: med.schedule.clone(),
                category: med.category,
                active: med.active,
                started_at: med.started_at.clone(),
                changed_at: med.changed_at.clone(),
                notes: med.notes.clone(),
                reminder_enabled: med.reminder_enabled,
                reminder_times: med.reminder_times.clone(),
                reminder_frequency: med.reminder_frequency,
                reminder_weekdays: med.reminder_weekdays.clone(),
                reminder_interval_days: med.reminder_interval_days,
                reminder_start_date: med.reminder_start_date.clone(),
            }
            .validate()?;
        }
        for intake in &bundle.medication_intakes {
            NewMedicationIntake {
                medication_id: intake.medication_id.clone(),
                scheduled_date: intake.scheduled_date.clone(),
                scheduled_time: intake.scheduled_time.clone(),
                status: intake.status,
                taken_at: intake.taken_at.clone(),
                notes: intake.notes.clone(),
            }
            .validate()?;
        }

        self.conn.execute_batch("BEGIN IMMEDIATE;")?;
        let apply_result: CoreResult<ImportSummary> = (|| {
            let mut summary = ImportSummary::default();

            for bp in &bundle.blood_pressure {
                self.upsert_blood_pressure(bp)?;
                summary.blood_pressure_imported += 1;
            }
            for sz in &bundle.seizures {
                self.upsert_seizure(sz)?;
                summary.seizures_imported += 1;
            }
            for log in &bundle.daily_logs {
                self.upsert_daily_log(log)?;
                summary.daily_logs_imported += 1;
            }
            for med in &bundle.medications {
                self.upsert_medication(med)?;
                summary.medications_imported += 1;
            }
            for intake in &bundle.medication_intakes {
                self.upsert_medication_intake(intake)?;
                summary.medication_intakes_imported += 1;
            }
            if restore_settings
                && let Some(settings) = &bundle.settings
            {
                self.save_settings(settings)?;
                summary.settings_restored = true;
            }
            Ok(summary)
        })();

        match apply_result {
            Ok(summary) => {
                self.conn.execute_batch("COMMIT;")?;
                Ok(summary)
            }
            Err(err) => {
                let _ = self.conn.execute_batch("ROLLBACK;");
                Err(err)
            }
        }
    }
}
