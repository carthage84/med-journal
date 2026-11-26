use crate::error::CoreResult;
use crate::models::{AppSettings, Arm, LanguagePreference, Posture, ThemePreference};
use crate::storage::Database;
use rusqlite::params;
use std::collections::HashMap;

impl Database {
    pub fn get_settings(&self) -> CoreResult<AppSettings> {
        let mut stmt = self.conn.prepare("SELECT key, value FROM app_settings")?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;

        let mut map = HashMap::new();
        for row in rows {
            let (k, v) = row?;
            map.insert(k, v);
        }

        let defaults = AppSettings::default();
        Ok(AppSettings {
            theme: map
                .get("theme")
                .map(|v| ThemePreference::from_db(v))
                .unwrap_or(defaults.theme),
            language: map
                .get("language")
                .map(|v| LanguagePreference::from_db(v))
                .unwrap_or(defaults.language),
            default_arm: map
                .get("default_arm")
                .map(|v| Arm::from_db(v))
                .unwrap_or(defaults.default_arm),
            default_posture: map
                .get("default_posture")
                .map(|v| Posture::from_db(v))
                .unwrap_or(defaults.default_posture),
            show_cycle_tracking: map
                .get("show_cycle_tracking")
                .map(|v| v == "true")
                .unwrap_or(defaults.show_cycle_tracking),
            patient_label: map
                .get("patient_label")
                .cloned()
                .unwrap_or(defaults.patient_label),
            diagnosis_note: map
                .get("diagnosis_note")
                .cloned()
                .unwrap_or(defaults.diagnosis_note),
            alarm_mode: map
                .get("alarm_mode")
                .map(|v| v == "true")
                .unwrap_or(defaults.alarm_mode),
            alarm_sound_uri: map
                .get("alarm_sound_uri")
                .cloned()
                .unwrap_or(defaults.alarm_sound_uri),
            alarm_sound_name: map
                .get("alarm_sound_name")
                .cloned()
                .unwrap_or(defaults.alarm_sound_name),
            alarm_snooze_minutes: map
                .get("alarm_snooze_minutes")
                .and_then(|v| v.parse::<u16>().ok())
                .map(|m| m.clamp(1, 60))
                .unwrap_or(defaults.alarm_snooze_minutes),
            alarm_vibrate: map
                .get("alarm_vibrate")
                .map(|v| v == "true")
                .unwrap_or(defaults.alarm_vibrate),
        })
    }

    pub fn save_settings(&self, settings: &AppSettings) -> CoreResult<AppSettings> {
        let cleaned = AppSettings {
            theme: settings.theme,
            language: settings.language,
            default_arm: settings.default_arm,
            default_posture: settings.default_posture,
            show_cycle_tracking: settings.show_cycle_tracking,
            patient_label: settings.patient_label.trim().to_string(),
            diagnosis_note: settings.diagnosis_note.trim().to_string(),
            alarm_mode: settings.alarm_mode,
            alarm_sound_uri: settings.alarm_sound_uri.trim().to_string(),
            alarm_sound_name: settings.alarm_sound_name.trim().to_string(),
            alarm_snooze_minutes: settings.alarm_snooze_minutes.clamp(1, 60),
            alarm_vibrate: settings.alarm_vibrate,
        };

        let pairs = [
            ("theme", cleaned.theme.as_str().to_string()),
            ("language", cleaned.language.as_str().to_string()),
            ("default_arm", cleaned.default_arm.as_str().to_string()),
            ("default_posture", cleaned.default_posture.as_str().to_string()),
            (
                "show_cycle_tracking",
                bool_str(cleaned.show_cycle_tracking),
            ),
            ("patient_label", cleaned.patient_label.clone()),
            ("diagnosis_note", cleaned.diagnosis_note.clone()),
            ("alarm_mode", bool_str(cleaned.alarm_mode)),
            ("alarm_sound_uri", cleaned.alarm_sound_uri.clone()),
            ("alarm_sound_name", cleaned.alarm_sound_name.clone()),
            (
                "alarm_snooze_minutes",
                cleaned.alarm_snooze_minutes.to_string(),
            ),
            ("alarm_vibrate", bool_str(cleaned.alarm_vibrate)),
        ];

        for (k, v) in pairs {
            self.conn.execute(
                r#"
                INSERT INTO app_settings (key, value) VALUES (?1, ?2)
                ON CONFLICT(key) DO UPDATE SET value = excluded.value
                "#,
                params![k, v],
            )?;
        }
        Ok(cleaned)
    }
}

fn bool_str(val: bool) -> String {
    if val {
        "true".to_string()
    } else {
        "false".to_string()
    }
}
