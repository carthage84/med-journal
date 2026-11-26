use crate::error::{CoreError, CoreResult};
use crate::models::{Medication, MedicationCategory, NewMedication};
use crate::storage::Database;
use rusqlite::{Row, params};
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
        self.conn.execute(
            r#"
            INSERT INTO medications (
                id, name, dosage, schedule, category, active, started_at, changed_at, notes
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                dosage = excluded.dosage,
                schedule = excluded.schedule,
                category = excluded.category,
                active = excluded.active,
                started_at = excluded.started_at,
                changed_at = excluded.changed_at,
                notes = excluded.notes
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
            ],
        )?;
        Ok(())
    }

    pub fn list_medications(&self, active_only: bool) -> CoreResult<Vec<Medication>> {
        let sql = if active_only {
            r#"
            SELECT id, name, dosage, schedule, category, active, started_at, changed_at, notes
            FROM medications
            WHERE active = 1
            ORDER BY category ASC, name ASC
            "#
        } else {
            r#"
            SELECT id, name, dosage, schedule, category, active, started_at, changed_at, notes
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
}

fn clean_opt_date(date: &Option<String>) -> Option<String> {
    date.as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
}

fn build_medication(id: String, input: &NewMedication) -> Medication {
    Medication {
        id,
        name: input.name.trim().to_string(),
        dosage: input.dosage.trim().to_string(),
        schedule: input.schedule.trim().to_string(),
        category: input.category,
        active: input.active,
        started_at: clean_opt_date(&input.started_at),
        changed_at: clean_opt_date(&input.changed_at),
        notes: input.notes.trim().to_string(),
    }
}

fn map_medication_row(row: &Row<'_>) -> rusqlite::Result<Medication> {
    let category_str: String = row.get(4)?;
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
    })
}
