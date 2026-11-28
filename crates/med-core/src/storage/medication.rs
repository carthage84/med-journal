use crate::error::{CoreError, CoreResult};
use crate::models::{
    DateRangeFilter, IntakeStatus, Medication, MedicationCategory, MedicationIntake, NewMedication,
    NewMedicationIntake, ReminderFrequency, ScheduledDoseItem, normalize_reminder_times,
    normalize_timestamp, normalize_weekdays,
};
use crate::storage::Database;
use chrono::NaiveDate;
use rusqlite::{OptionalExtension, Row, params};
use uuid::Uuid;

impl Database {
    pub fn create_medication(&self, input: &NewMedication) -> CoreResult<Medication> {
        input.validate()?;
        let med = build_medication(Uuid::new_v4().to_string(), input);
        self.upsert_medication(&med)?;
        Ok(med)
    }

    pub fn update_medication(&self, id: &str, input: &NewMedication) -> CoreResult<Medication> {
        input.validate()?;
        let existing: i64 = self.conn.query_row(
            "SELECT COUNT(1) FROM medications WHERE id = ?1",
            [id],
            |row| row.get(0),
        )?;
        if existing == 0 {
            return Err(CoreError::not_found("err.not_found.medication", id));
        }
        let med = build_medication(id.to_string(), input);
        self.upsert_medication(&med)?;
        Ok(med)
    }

    pub(crate) fn upsert_medication(&self, med: &Medication) -> CoreResult<()> {
        let times_json = serde_json::to_string(&med.reminder_times)?;
        let weekdays_json = serde_json::to_string(&med.reminder_weekdays)?;
        self.conn.execute(
            r#"
            INSERT INTO medications (
                id, name, dosage, schedule, category, active, started_at, changed_at, notes,
                reminder_enabled, reminder_times_json,
                reminder_frequency, reminder_weekdays_json, reminder_interval_days, reminder_start_date
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                dosage = excluded.dosage,
                schedule = excluded.schedule,
                category = excluded.category,
                active = excluded.active,
                started_at = excluded.started_at,
                changed_at = excluded.changed_at,
                notes = excluded.notes,
                reminder_enabled = excluded.reminder_enabled,
                reminder_times_json = excluded.reminder_times_json,
                reminder_frequency = excluded.reminder_frequency,
                reminder_weekdays_json = excluded.reminder_weekdays_json,
                reminder_interval_days = excluded.reminder_interval_days,
                reminder_start_date = excluded.reminder_start_date
            "#,
            params![
                med.id,
                med.name,
                med.dosage,
                med.schedule,
                med.category.as_str(),
                i32::from(med.active),
                med.started_at,
                med.changed_at,
                med.notes,
                i32::from(med.reminder_enabled),
                times_json,
                med.reminder_frequency.as_str(),
                weekdays_json,
                i32::from(med.reminder_interval_days.max(1)),
                med.reminder_start_date,
            ],
        )?;
        Ok(())
    }

    pub fn get_medication(&self, id: &str) -> CoreResult<Option<Medication>> {
        let med = self
            .conn
            .query_row(
                r#"
                SELECT id, name, dosage, schedule, category, active, started_at, changed_at, notes,
                       reminder_enabled, reminder_times_json,
                       reminder_frequency, reminder_weekdays_json, reminder_interval_days, reminder_start_date
                FROM medications
                WHERE id = ?1
                "#,
                [id],
                map_medication_row,
            )
            .optional()?;
        Ok(med)
    }

    pub fn list_medications(&self, active_only: bool) -> CoreResult<Vec<Medication>> {
        let sql = if active_only {
            r#"
            SELECT id, name, dosage, schedule, category, active, started_at, changed_at, notes,
                   reminder_enabled, reminder_times_json,
                   reminder_frequency, reminder_weekdays_json, reminder_interval_days, reminder_start_date
            FROM medications
            WHERE active = 1
            ORDER BY category ASC, name ASC
            "#
        } else {
            r#"
            SELECT id, name, dosage, schedule, category, active, started_at, changed_at, notes,
                   reminder_enabled, reminder_times_json,
                   reminder_frequency, reminder_weekdays_json, reminder_interval_days, reminder_start_date
            FROM medications
            ORDER BY active DESC, category ASC, name ASC
            "#
        };
        let mut stmt = self.conn.prepare(sql)?;
        let rows = stmt.query_map([], map_medication_row)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn delete_medication(&self, id: &str) -> CoreResult<()> {
        let affected = self
            .conn
            .execute("DELETE FROM medications WHERE id = ?1", [id])?;
        if affected == 0 {
            return Err(CoreError::not_found("err.not_found.medication", id));
        }
        Ok(())
    }

    /// Record taking or skipping a medication dose with an exact timestamp.
    /// If a record already exists for the same `(medication_id, scheduled_date, scheduled_time)`,
    /// it is updated in-place to avoid duplicate logs for a scheduled slot.
    pub fn record_medication_intake(
        &self,
        input: &NewMedicationIntake,
    ) -> CoreResult<MedicationIntake> {
        input.validate()?;
        let med = self
            .get_medication(&input.medication_id)?
            .ok_or_else(|| CoreError::not_found("err.not_found.medication", &input.medication_id))?;

        let scheduled_date = input.scheduled_date.trim().to_string();
        let scheduled_time = input
            .scheduled_time
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string);

        let existing_id: Option<String> = if let Some(ref slot_time) = scheduled_time {
            self.conn
                .query_row(
                    r#"
                    SELECT id FROM medication_intakes
                    WHERE medication_id = ?1 AND scheduled_date = ?2 AND scheduled_time = ?3
                    LIMIT 1
                    "#,
                    params![med.id, scheduled_date, slot_time],
                    |row| row.get(0),
                )
                .optional()?
        } else {
            None
        };

        let intake = MedicationIntake {
            id: existing_id.unwrap_or_else(|| Uuid::new_v4().to_string()),
            medication_id: med.id,
            medication_name: med.name,
            dosage: med.dosage,
            scheduled_date,
            scheduled_time,
            status: input.status,
            taken_at: normalize_timestamp(&input.taken_at),
            notes: input.notes.trim().to_string(),
        };
        self.upsert_medication_intake(&intake)?;
        Ok(intake)
    }

    pub(crate) fn upsert_medication_intake(&self, intake: &MedicationIntake) -> CoreResult<()> {
        self.conn.execute(
            r#"
            INSERT INTO medication_intakes (
                id, medication_id, medication_name, dosage,
                scheduled_date, scheduled_time, status, taken_at, notes
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
            ON CONFLICT(id) DO UPDATE SET
                medication_id = excluded.medication_id,
                medication_name = excluded.medication_name,
                dosage = excluded.dosage,
                scheduled_date = excluded.scheduled_date,
                scheduled_time = excluded.scheduled_time,
                status = excluded.status,
                taken_at = excluded.taken_at,
                notes = excluded.notes
            "#,
            params![
                intake.id,
                intake.medication_id,
                intake.medication_name,
                intake.dosage,
                intake.scheduled_date,
                intake.scheduled_time,
                intake.status.as_str(),
                intake.taken_at,
                intake.notes,
            ],
        )?;
        Ok(())
    }

    pub fn list_medication_intakes(
        &self,
        filter: &DateRangeFilter,
    ) -> CoreResult<Vec<MedicationIntake>> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT id, medication_id, medication_name, dosage,
                   scheduled_date, scheduled_time, status, taken_at, notes
            FROM medication_intakes
            WHERE (?1 IS NULL OR scheduled_date >= ?1)
              AND (?2 IS NULL OR scheduled_date <= ?2)
            ORDER BY scheduled_date DESC, taken_at DESC
            "#,
        )?;
        let rows = stmt.query_map(params![filter.from, filter.to], map_intake_row)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn delete_medication_intake(&self, id: &str) -> CoreResult<()> {
        let affected = self
            .conn
            .execute("DELETE FROM medication_intakes WHERE id = ?1", [id])?;
        if affected == 0 {
            return Err(CoreError::not_found("err.not_found.intake", id));
        }
        Ok(())
    }

    /// Build the ordered list of scheduled doses for a given date (`YYYY-MM-DD`),
    /// pairing each slot with its recorded intake if already logged.
    pub fn get_daily_dose_schedule(&self, date: &str) -> CoreResult<Vec<ScheduledDoseItem>> {
        let target_date = NaiveDate::parse_from_str(date.trim(), "%Y-%m-%d").map_err(|_| {
            CoreError::validation_params(
                "err.daily.date_format",
                vec![("value", date.to_string())],
            )
        })?;
        let active_meds = self.list_medications(true)?;
        let day_intakes = self.list_medication_intakes(&DateRangeFilter {
            from: Some(date.to_string()),
            to: Some(date.to_string()),
        })?;

        let mut schedule = Vec::new();
        for med in active_meds {
            if !med.is_scheduled_on(target_date) {
                continue;
            }
            for time in &med.reminder_times {
                let matched_intake = day_intakes
                    .iter()
                    .find(|i| {
                        i.medication_id == med.id
                            && i.scheduled_time.as_deref() == Some(time.as_str())
                    })
                    .cloned();

                schedule.push(ScheduledDoseItem {
                    medication_id: med.id.clone(),
                    medication_name: med.name.clone(),
                    dosage: med.dosage.clone(),
                    category: med.category,
                    scheduled_date: date.to_string(),
                    scheduled_time: time.clone(),
                    intake: matched_intake,
                });
            }
        }

        schedule.sort_by(|a, b| {
            a.scheduled_time
                .cmp(&b.scheduled_time)
                .then_with(|| a.medication_name.cmp(&b.medication_name))
        });
        Ok(schedule)
    }
}

fn clean_opt_date(date: &Option<String>) -> Option<String> {
    date.as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
}

fn build_medication(id: String, input: &NewMedication) -> Medication {
    let reminder_times = normalize_reminder_times(&input.reminder_times);
    let reminder_weekdays = normalize_weekdays(&input.reminder_weekdays);
    let started_at = clean_opt_date(&input.started_at);
    let reminder_start_date = clean_opt_date(&input.reminder_start_date).or_else(|| {
        if input.reminder_frequency == ReminderFrequency::EveryNDays {
            started_at
                .clone()
                .or_else(|| Some(chrono::Local::now().format("%Y-%m-%d").to_string()))
        } else {
            None
        }
    });
    Medication {
        id,
        name: input.name.trim().to_string(),
        dosage: input.dosage.trim().to_string(),
        schedule: input.schedule.trim().to_string(),
        category: input.category,
        active: input.active,
        started_at,
        changed_at: clean_opt_date(&input.changed_at),
        notes: input.notes.trim().to_string(),
        reminder_enabled: input.reminder_enabled && !reminder_times.is_empty(),
        reminder_times,
        reminder_frequency: input.reminder_frequency,
        reminder_weekdays,
        reminder_interval_days: input.reminder_interval_days.clamp(2, 365),
        reminder_start_date,
    }
}

fn map_medication_row(row: &Row<'_>) -> rusqlite::Result<Medication> {
    let category_str: String = row.get(4)?;
    let reminder_enabled_int: i32 = row.get(9)?;
    let reminder_times_json: String = row.get(10)?;
    let reminder_times: Vec<String> =
        serde_json::from_str(&reminder_times_json).unwrap_or_default();
    let freq_str: String = row.get(11)?;
    let weekdays_json: String = row.get(12)?;
    let reminder_weekdays: Vec<u8> =
        normalize_weekdays(&serde_json::from_str::<Vec<u8>>(&weekdays_json).unwrap_or_default());
    let interval_raw: i32 = row.get(13)?;
    let reminder_interval_days = u16::try_from(interval_raw).unwrap_or(2).clamp(2, 365);

    Ok(Medication {
        id: row.get(0)?,
        name: row.get(1)?,
        dosage: row.get(2)?,
        schedule: row.get(3)?,
        category: MedicationCategory::from_db(&category_str),
        active: row.get::<_, i32>(5)? != 0,
        started_at: row.get(6)?,
        changed_at: row.get(7)?,
        notes: row.get(8)?,
        reminder_enabled: reminder_enabled_int != 0,
        reminder_times,
        reminder_frequency: ReminderFrequency::from_db(&freq_str),
        reminder_weekdays,
        reminder_interval_days,
        reminder_start_date: row.get(14)?,
    })
}

fn map_intake_row(row: &Row<'_>) -> rusqlite::Result<MedicationIntake> {
    let status_str: String = row.get(6)?;
    Ok(MedicationIntake {
        id: row.get(0)?,
        medication_id: row.get(1)?,
        medication_name: row.get(2)?,
        dosage: row.get(3)?,
        scheduled_date: row.get(4)?,
        scheduled_time: row.get(5)?,
        status: IntakeStatus::from_db(&status_str),
        taken_at: row.get(7)?,
        notes: row.get(8)?,
    })
}
