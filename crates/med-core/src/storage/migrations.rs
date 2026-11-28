use crate::error::CoreResult;
use rusqlite::Connection;

const SCHEMA_V1: &str = r#"
CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY,
    applied_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS blood_pressure_entries (
    id TEXT PRIMARY KEY,
    measured_at TEXT NOT NULL,
    systolic INTEGER NOT NULL,
    diastolic INTEGER NOT NULL,
    pulse INTEGER,
    systolic_2 INTEGER,
    diastolic_2 INTEGER,
    pulse_2 INTEGER,
    day_period TEXT NOT NULL,
    arm TEXT NOT NULL,
    posture TEXT NOT NULL,
    medication_relation TEXT NOT NULL,
    arrhythmia_detected INTEGER NOT NULL DEFAULT 0,
    symptoms_json TEXT NOT NULL DEFAULT '[]',
    notes TEXT NOT NULL DEFAULT ''
);

CREATE INDEX IF NOT EXISTS idx_bp_measured_at
    ON blood_pressure_entries (measured_at DESC);

CREATE TABLE IF NOT EXISTS seizure_entries (
    id TEXT PRIMARY KEY,
    occurred_at TEXT NOT NULL,
    duration_seconds INTEGER,
    used_stopwatch INTEGER NOT NULL DEFAULT 0,
    consciousness TEXT NOT NULL,
    seizure_types_json TEXT NOT NULL DEFAULT '[]',
    aura_present INTEGER NOT NULL DEFAULT 0,
    aura_symptoms_json TEXT NOT NULL DEFAULT '[]',
    triggers_json TEXT NOT NULL DEFAULT '[]',
    post_ictal_symptoms_json TEXT NOT NULL DEFAULT '[]',
    recovery_minutes INTEGER,
    injury_occurred INTEGER NOT NULL DEFAULT 0,
    injury_details TEXT NOT NULL DEFAULT '',
    rescue_med_given INTEGER NOT NULL DEFAULT 0,
    rescue_med_details TEXT NOT NULL DEFAULT '',
    emergency_called INTEGER NOT NULL DEFAULT 0,
    reporter TEXT NOT NULL,
    notes TEXT NOT NULL DEFAULT ''
);

CREATE INDEX IF NOT EXISTS idx_seizure_occurred_at
    ON seizure_entries (occurred_at DESC);

CREATE TABLE IF NOT EXISTS daily_logs (
    date TEXT PRIMARY KEY,
    meds_taken INTEGER NOT NULL DEFAULT 1,
    missed_meds_note TEXT NOT NULL DEFAULT '',
    sleep_hours REAL,
    sleep_quality TEXT,
    stress_level INTEGER,
    side_effects_json TEXT NOT NULL DEFAULT '[]',
    cycle_phase TEXT,
    notes TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS medications (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    dosage TEXT NOT NULL,
    schedule TEXT NOT NULL DEFAULT '',
    category TEXT NOT NULL,
    active INTEGER NOT NULL DEFAULT 1,
    started_at TEXT,
    changed_at TEXT,
    notes TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS app_settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
"#;

const SCHEMA_V2: &str = r#"
ALTER TABLE medications ADD COLUMN reminder_enabled INTEGER NOT NULL DEFAULT 0;
ALTER TABLE medications ADD COLUMN reminder_times_json TEXT NOT NULL DEFAULT '[]';

CREATE TABLE IF NOT EXISTS medication_intakes (
    id TEXT PRIMARY KEY,
    medication_id TEXT NOT NULL,
    medication_name TEXT NOT NULL,
    dosage TEXT NOT NULL,
    scheduled_date TEXT NOT NULL,
    scheduled_time TEXT,
    status TEXT NOT NULL DEFAULT 'taken',
    taken_at TEXT NOT NULL,
    notes TEXT NOT NULL DEFAULT ''
);

CREATE INDEX IF NOT EXISTS idx_intake_date_time
    ON medication_intakes (scheduled_date DESC, taken_at DESC);

CREATE INDEX IF NOT EXISTS idx_intake_med_date
    ON medication_intakes (medication_id, scheduled_date);
"#;

const SCHEMA_V3: &str = r#"
ALTER TABLE medications ADD COLUMN reminder_frequency TEXT NOT NULL DEFAULT 'daily';
ALTER TABLE medications ADD COLUMN reminder_weekdays_json TEXT NOT NULL DEFAULT '[]';
ALTER TABLE medications ADD COLUMN reminder_interval_days INTEGER NOT NULL DEFAULT 2;
ALTER TABLE medications ADD COLUMN reminder_start_date TEXT;
"#;

pub fn run_migrations(conn: &Connection) -> CoreResult<()> {
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    conn.execute_batch(SCHEMA_V1)?;

    let v1_applied: i64 = conn.query_row(
        "SELECT COUNT(1) FROM schema_migrations WHERE version = 1",
        [],
        |row| row.get(0),
    )?;
    if v1_applied == 0 {
        let now = chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string();
        conn.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (1, ?1)",
            [now],
        )?;
    }

    let v2_applied: i64 = conn.query_row(
        "SELECT COUNT(1) FROM schema_migrations WHERE version = 2",
        [],
        |row| row.get(0),
    )?;
    if v2_applied == 0 {
        conn.execute_batch(SCHEMA_V2)?;
        let now = chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string();
        conn.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (2, ?1)",
            [now],
        )?;
    }

    let v3_applied: i64 = conn.query_row(
        "SELECT COUNT(1) FROM schema_migrations WHERE version = 3",
        [],
        |row| row.get(0),
    )?;
    if v3_applied == 0 {
        conn.execute_batch(SCHEMA_V3)?;
        let now = chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string();
        conn.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (3, ?1)",
            [now],
        )?;
    }

    Ok(())
}
