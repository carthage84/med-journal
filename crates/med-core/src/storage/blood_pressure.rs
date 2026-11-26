use crate::classification::BpCategory;
use crate::error::{CoreError, CoreResult};
use crate::models::{
    Arm, BloodPressureEntry, DateRangeFilter, DayPeriod, MedicationRelation, NewBloodPressureEntry,
    Posture, compute_bp_averages, normalize_timestamp,
};
use crate::storage::Database;
use rusqlite::{Row, params};
use uuid::Uuid;

impl Database {
    pub fn create_blood_pressure(
        &self,
        input: &NewBloodPressureEntry,
    ) -> CoreResult<BloodPressureEntry> {
        input.validate()?;
        let id = Uuid::new_v4().to_string();
        let entry = build_bp_entry(id, input);
        self.upsert_blood_pressure(&entry)?;
        Ok(entry)
    }

    pub fn update_blood_pressure(
        &self,
        id: &str,
        input: &NewBloodPressureEntry,
    ) -> CoreResult<BloodPressureEntry> {
        input.validate()?;
        let existing: i64 = self.conn.query_row(
            "SELECT COUNT(1) FROM blood_pressure_entries WHERE id = ?1",
            [id],
            |row| row.get(0),
        )?;
        if existing == 0 {
            return Err(CoreError::NotFound(format!("Pomiar ciśnienia {id}")));
        }
        let entry = build_bp_entry(id.to_string(), input);
        self.upsert_blood_pressure(&entry)?;
        Ok(entry)
    }

    pub(crate) fn upsert_blood_pressure(&self, entry: &BloodPressureEntry) -> CoreResult<()> {
        let symptoms_json = serde_json::to_string(&entry.symptoms)?;
        self.conn.execute(
            r#"
            INSERT INTO blood_pressure_entries (
                id, measured_at, systolic, diastolic, pulse,
                systolic_2, diastolic_2, pulse_2,
                day_period, arm, posture, medication_relation,
                arrhythmia_detected, symptoms_json, notes
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)
            ON CONFLICT(id) DO UPDATE SET
                measured_at = excluded.measured_at,
                systolic = excluded.systolic,
                diastolic = excluded.diastolic,
                pulse = excluded.pulse,
                systolic_2 = excluded.systolic_2,
                diastolic_2 = excluded.diastolic_2,
                pulse_2 = excluded.pulse_2,
                day_period = excluded.day_period,
                arm = excluded.arm,
                posture = excluded.posture,
                medication_relation = excluded.medication_relation,
                arrhythmia_detected = excluded.arrhythmia_detected,
                symptoms_json = excluded.symptoms_json,
                notes = excluded.notes
            "#,
            params![
                entry.id,
                entry.measured_at,
                entry.systolic,
                entry.diastolic,
                entry.pulse,
                entry.systolic_2,
                entry.diastolic_2,
                entry.pulse_2,
                entry.day_period.as_str(),
                entry.arm.as_str(),
                entry.posture.as_str(),
                entry.medication_relation.as_str(),
                i32::from(entry.arrhythmia_detected),
                symptoms_json,
                entry.notes,
            ],
        )?;
        Ok(())
    }

    pub fn list_blood_pressure(
        &self,
        filter: &DateRangeFilter,
    ) -> CoreResult<Vec<BloodPressureEntry>> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT id, measured_at, systolic, diastolic, pulse,
                   systolic_2, diastolic_2, pulse_2,
                   day_period, arm, posture, medication_relation,
                   arrhythmia_detected, symptoms_json, notes
            FROM blood_pressure_entries
            WHERE (?1 IS NULL OR substr(measured_at, 1, 10) >= ?1)
              AND (?2 IS NULL OR substr(measured_at, 1, 10) <= ?2)
            ORDER BY measured_at DESC
            "#,
        )?;
        let rows = stmt.query_map(params![filter.from, filter.to], map_bp_row)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn delete_blood_pressure(&self, id: &str) -> CoreResult<()> {
        let affected = self
            .conn
            .execute("DELETE FROM blood_pressure_entries WHERE id = ?1", [id])?;
        if affected == 0 {
            return Err(CoreError::NotFound(format!("Pomiar ciśnienia {id}")));
        }
        Ok(())
    }
}

fn build_bp_entry(id: String, input: &NewBloodPressureEntry) -> BloodPressureEntry {
    let (avg_systolic, avg_diastolic, avg_pulse) = compute_bp_averages(
        input.systolic,
        input.diastolic,
        input.pulse,
        input.systolic_2,
        input.diastolic_2,
        input.pulse_2,
    );
    let category = BpCategory::classify(avg_systolic, avg_diastolic);
    BloodPressureEntry {
        id,
        measured_at: normalize_timestamp(&input.measured_at),
        systolic: input.systolic,
        diastolic: input.diastolic,
        pulse: input.pulse,
        systolic_2: input.systolic_2,
        diastolic_2: input.diastolic_2,
        pulse_2: input.pulse_2,
        avg_systolic,
        avg_diastolic,
        avg_pulse,
        category,
        day_period: input.day_period,
        arm: input.arm,
        posture: input.posture,
        medication_relation: input.medication_relation,
        arrhythmia_detected: input.arrhythmia_detected,
        symptoms: input.symptoms.clone(),
        notes: input.notes.trim().to_string(),
    }
}

fn map_bp_row(row: &Row<'_>) -> rusqlite::Result<BloodPressureEntry> {
    let systolic: u16 = row.get(2)?;
    let diastolic: u16 = row.get(3)?;
    let pulse: Option<u16> = row.get(4)?;
    let systolic_2: Option<u16> = row.get(5)?;
    let diastolic_2: Option<u16> = row.get(6)?;
    let pulse_2: Option<u16> = row.get(7)?;
    let day_period_str: String = row.get(8)?;
    let arm_str: String = row.get(9)?;
    let posture_str: String = row.get(10)?;
    let med_rel_str: String = row.get(11)?;
    let arrhythmia_int: i32 = row.get(12)?;
    let symptoms_json: String = row.get(13)?;
    let symptoms: Vec<String> = serde_json::from_str(&symptoms_json).unwrap_or_default();

    let (avg_systolic, avg_diastolic, avg_pulse) =
        compute_bp_averages(systolic, diastolic, pulse, systolic_2, diastolic_2, pulse_2);
    let category = BpCategory::classify(avg_systolic, avg_diastolic);

    Ok(BloodPressureEntry {
        id: row.get(0)?,
        measured_at: row.get(1)?,
        systolic,
        diastolic,
        pulse,
        systolic_2,
        diastolic_2,
        pulse_2,
        avg_systolic,
        avg_diastolic,
        avg_pulse,
        category,
        day_period: DayPeriod::from_db(&day_period_str),
        arm: Arm::from_db(&arm_str),
        posture: Posture::from_db(&posture_str),
        medication_relation: MedicationRelation::from_db(&med_rel_str),
        arrhythmia_detected: arrhythmia_int != 0,
        symptoms,
        notes: row.get(14)?,
    })
}
