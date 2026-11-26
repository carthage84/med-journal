use crate::error::CoreResult;
use crate::models::{CyclePhase, DailyLogEntry, DateRangeFilter, SleepQuality};
use crate::storage::Database;
use rusqlite::{OptionalExtension, Row, params};

impl Database {
    pub fn upsert_daily_log(&self, entry: &DailyLogEntry) -> CoreResult<DailyLogEntry> {
        entry.validate()?;
        let cleaned = DailyLogEntry {
            date: entry.date.trim().to_string(),
            meds_taken: entry.meds_taken,
            missed_meds_note: entry.missed_meds_note.trim().to_string(),
            sleep_hours: entry.sleep_hours,
            sleep_quality: entry.sleep_quality,
            stress_level: entry.stress_level,
            side_effects: entry.side_effects.clone(),
            cycle_phase: entry.cycle_phase,
            notes: entry.notes.trim().to_string(),
        };
        let side_effects_json = serde_json::to_string(&cleaned.side_effects)?;

        self.conn.execute(
            r#"
            INSERT INTO daily_logs (
                date, meds_taken, missed_meds_note, sleep_hours, sleep_quality,
                stress_level, side_effects_json, cycle_phase, notes
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
            ON CONFLICT(date) DO UPDATE SET
                meds_taken = excluded.meds_taken,
                missed_meds_note = excluded.missed_meds_note,
                sleep_hours = excluded.sleep_hours,
                sleep_quality = excluded.sleep_quality,
                stress_level = excluded.stress_level,
                side_effects_json = excluded.side_effects_json,
                cycle_phase = excluded.cycle_phase,
                notes = excluded.notes
            "#,
            params![
                cleaned.date,
                i32::from(cleaned.meds_taken),
                cleaned.missed_meds_note,
                cleaned.sleep_hours.map(f64::from),
                cleaned.sleep_quality.map(SleepQuality::as_str),
                cleaned.stress_level,
                side_effects_json,
                cleaned.cycle_phase.map(CyclePhase::as_str),
                cleaned.notes,
            ],
        )?;
        Ok(cleaned)
    }

    pub fn get_daily_log(&self, date: &str) -> CoreResult<Option<DailyLogEntry>> {
        let log = self
            .conn
            .query_row(
                r#"
                SELECT date, meds_taken, missed_meds_note, sleep_hours, sleep_quality,
                       stress_level, side_effects_json, cycle_phase, notes
                FROM daily_logs
                WHERE date = ?1
                "#,
                [date],
                map_daily_log_row,
            )
            .optional()?;
        Ok(log)
    }

    pub fn list_daily_logs(&self, filter: &DateRangeFilter) -> CoreResult<Vec<DailyLogEntry>> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT date, meds_taken, missed_meds_note, sleep_hours, sleep_quality,
                   stress_level, side_effects_json, cycle_phase, notes
            FROM daily_logs
            WHERE (?1 IS NULL OR date >= ?1)
              AND (?2 IS NULL OR date <= ?2)
            ORDER BY date DESC
            "#,
        )?;
        let rows = stmt.query_map(params![filter.from, filter.to], map_daily_log_row)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn delete_daily_log(&self, date: &str) -> CoreResult<()> {
        self.conn
            .execute("DELETE FROM daily_logs WHERE date = ?1", [date])?;
        Ok(())
    }
}

fn map_daily_log_row(row: &Row<'_>) -> rusqlite::Result<DailyLogEntry> {
    let sleep_hours: Option<f64> = row.get(3)?;
    let sleep_quality_str: Option<String> = row.get(4)?;
    let side_effects_json: String = row.get(6)?;
    let cycle_phase_str: Option<String> = row.get(7)?;

    Ok(DailyLogEntry {
        date: row.get(0)?,
        meds_taken: row.get::<_, i32>(1)? != 0,
        missed_meds_note: row.get(2)?,
        sleep_hours: sleep_hours.map(|v| v as f32),
        sleep_quality: sleep_quality_str.as_deref().and_then(SleepQuality::from_db),
        stress_level: row.get(5)?,
        side_effects: serde_json::from_str(&side_effects_json).unwrap_or_default(),
        cycle_phase: cycle_phase_str.as_deref().and_then(CyclePhase::from_db),
        notes: row.get(8)?,
    })
}
