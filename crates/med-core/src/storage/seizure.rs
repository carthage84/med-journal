use crate::error::{CoreError, CoreResult};
use crate::models::{
    ConsciousnessState, DateRangeFilter, NewSeizureEntry, Reporter, SeizureEntry,
    normalize_timestamp,
};
use crate::storage::Database;
use rusqlite::{Row, params};
use uuid::Uuid;

impl Database {
    pub fn create_seizure(&self, input: &NewSeizureEntry) -> CoreResult<SeizureEntry> {
        input.validate()?;
        let id = Uuid::new_v4().to_string();
        let entry = build_seizure_entry(id, input);
        self.upsert_seizure(&entry)?;
        Ok(entry)
    }

    pub fn update_seizure(&self, id: &str, input: &NewSeizureEntry) -> CoreResult<SeizureEntry> {
        input.validate()?;
        let existing: i64 = self.conn.query_row(
            "SELECT COUNT(1) FROM seizure_entries WHERE id = ?1",
            [id],
            |row| row.get(0),
        )?;
        if existing == 0 {
            return Err(CoreError::not_found("err.not_found.seizure", id));
        }
        let entry = build_seizure_entry(id.to_string(), input);
        self.upsert_seizure(&entry)?;
        Ok(entry)
    }

    pub(crate) fn upsert_seizure(&self, entry: &SeizureEntry) -> CoreResult<()> {
        let types_json = serde_json::to_string(&entry.seizure_types)?;
        let aura_json = serde_json::to_string(&entry.aura_symptoms)?;
        let triggers_json = serde_json::to_string(&entry.triggers)?;
        let post_json = serde_json::to_string(&entry.post_ictal_symptoms)?;

        self.conn.execute(
            r#"
            INSERT INTO seizure_entries (
                id, occurred_at, duration_seconds, used_stopwatch, consciousness,
                seizure_types_json, aura_present, aura_symptoms_json, triggers_json,
                post_ictal_symptoms_json, recovery_minutes,
                injury_occurred, injury_details, rescue_med_given, rescue_med_details,
                emergency_called, reporter, notes
            ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18
            )
            ON CONFLICT(id) DO UPDATE SET
                occurred_at = excluded.occurred_at,
                duration_seconds = excluded.duration_seconds,
                used_stopwatch = excluded.used_stopwatch,
                consciousness = excluded.consciousness,
                seizure_types_json = excluded.seizure_types_json,
                aura_present = excluded.aura_present,
                aura_symptoms_json = excluded.aura_symptoms_json,
                triggers_json = excluded.triggers_json,
                post_ictal_symptoms_json = excluded.post_ictal_symptoms_json,
                recovery_minutes = excluded.recovery_minutes,
                injury_occurred = excluded.injury_occurred,
                injury_details = excluded.injury_details,
                rescue_med_given = excluded.rescue_med_given,
                rescue_med_details = excluded.rescue_med_details,
                emergency_called = excluded.emergency_called,
                reporter = excluded.reporter,
                notes = excluded.notes
            "#,
            params![
                entry.id,
                entry.occurred_at,
                entry.duration_seconds,
                i32::from(entry.used_stopwatch),
                entry.consciousness.as_str(),
                types_json,
                i32::from(entry.aura_present),
                aura_json,
                triggers_json,
                post_json,
                entry.recovery_minutes,
                i32::from(entry.injury_occurred),
                entry.injury_details,
                i32::from(entry.rescue_med_given),
                entry.rescue_med_details,
                i32::from(entry.emergency_called),
                entry.reporter.as_str(),
                entry.notes,
            ],
        )?;
        Ok(())
    }

    pub fn list_seizures(&self, filter: &DateRangeFilter) -> CoreResult<Vec<SeizureEntry>> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT id, occurred_at, duration_seconds, used_stopwatch, consciousness,
                   seizure_types_json, aura_present, aura_symptoms_json, triggers_json,
                   post_ictal_symptoms_json, recovery_minutes,
                   injury_occurred, injury_details, rescue_med_given, rescue_med_details,
                   emergency_called, reporter, notes
            FROM seizure_entries
            WHERE (?1 IS NULL OR substr(occurred_at, 1, 10) >= ?1)
              AND (?2 IS NULL OR substr(occurred_at, 1, 10) <= ?2)
            ORDER BY occurred_at DESC
            "#,
        )?;
        let rows = stmt.query_map(params![filter.from, filter.to], map_seizure_row)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn delete_seizure(&self, id: &str) -> CoreResult<()> {
        let affected = self
            .conn
            .execute("DELETE FROM seizure_entries WHERE id = ?1", [id])?;
        if affected == 0 {
            return Err(CoreError::not_found("err.not_found.seizure", id));
        }
        Ok(())
    }
}

fn build_seizure_entry(id: String, input: &NewSeizureEntry) -> SeizureEntry {
    SeizureEntry {
        id,
        occurred_at: normalize_timestamp(&input.occurred_at),
        duration_seconds: input.duration_seconds,
        used_stopwatch: input.used_stopwatch,
        consciousness: input.consciousness,
        seizure_types: input.seizure_types.clone(),
        aura_present: input.aura_present || !input.aura_symptoms.is_empty(),
        aura_symptoms: input.aura_symptoms.clone(),
        triggers: input.triggers.clone(),
        post_ictal_symptoms: input.post_ictal_symptoms.clone(),
        recovery_minutes: input.recovery_minutes,
        injury_occurred: input.injury_occurred || !input.injury_details.trim().is_empty(),
        injury_details: input.injury_details.trim().to_string(),
        rescue_med_given: input.rescue_med_given || !input.rescue_med_details.trim().is_empty(),
        rescue_med_details: input.rescue_med_details.trim().to_string(),
        emergency_called: input.emergency_called,
        reporter: input.reporter,
        notes: input.notes.trim().to_string(),
    }
}

fn map_seizure_row(row: &Row<'_>) -> rusqlite::Result<SeizureEntry> {
    let consciousness_str: String = row.get(4)?;
    let types_json: String = row.get(5)?;
    let aura_json: String = row.get(7)?;
    let triggers_json: String = row.get(8)?;
    let post_json: String = row.get(9)?;
    let reporter_str: String = row.get(16)?;

    Ok(SeizureEntry {
        id: row.get(0)?,
        occurred_at: row.get(1)?,
        duration_seconds: row.get(2)?,
        used_stopwatch: row.get::<_, i32>(3)? != 0,
        consciousness: ConsciousnessState::from_db(&consciousness_str),
        seizure_types: serde_json::from_str(&types_json).unwrap_or_default(),
        aura_present: row.get::<_, i32>(6)? != 0,
        aura_symptoms: serde_json::from_str(&aura_json).unwrap_or_default(),
        triggers: serde_json::from_str(&triggers_json).unwrap_or_default(),
        post_ictal_symptoms: serde_json::from_str(&post_json).unwrap_or_default(),
        recovery_minutes: row.get(10)?,
        injury_occurred: row.get::<_, i32>(11)? != 0,
        injury_details: row.get(12)?,
        rescue_med_given: row.get::<_, i32>(13)? != 0,
        rescue_med_details: row.get(14)?,
        emergency_called: row.get::<_, i32>(15)? != 0,
        reporter: Reporter::from_db(&reporter_str),
        notes: row.get(17)?,
    })
}
