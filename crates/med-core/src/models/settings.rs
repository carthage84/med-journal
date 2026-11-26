use crate::i18n::Locale;
use crate::models::blood_pressure::{Arm, Posture};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ThemePreference {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemePreference {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "light" => Self::Light,
            "dark" => Self::Dark,
            _ => Self::System,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LanguagePreference {
    #[default]
    System,
    En,
    Pl,
}

impl LanguagePreference {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::En => "en",
            Self::Pl => "pl",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "en" => Self::En,
            "pl" => Self::Pl,
            _ => Self::System,
        }
    }

    pub fn resolve(self, system_hint: Option<&str>) -> Locale {
        match self {
            Self::En => Locale::En,
            Self::Pl => Locale::Pl,
            Self::System => system_hint.map(Locale::from_code).unwrap_or(Locale::En),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme: ThemePreference,
    #[serde(default)]
    pub language: LanguagePreference,
    pub default_arm: Arm,
    pub default_posture: Posture,
    pub show_cycle_tracking: bool,
    pub patient_label: String,
    pub diagnosis_note: String,
    /// When true, medication reminders act like a looping alarm clock instead of a short chime.
    #[serde(default = "default_true")]
    pub alarm_mode: bool,
    /// Android system ringtone/alarm content:// URI or desktop built-in tone id ("classic_alarm", "urgent_pulse", "gentle_bell").
    #[serde(default)]
    pub alarm_sound_uri: String,
    /// Human-readable display name of the selected alarm sound.
    #[serde(default)]
    pub alarm_sound_name: String,
    /// Snooze duration in minutes (clamped to 1..=60).
    #[serde(default = "default_snooze_minutes")]
    pub alarm_snooze_minutes: u16,
    #[serde(default = "default_true")]
    pub alarm_vibrate: bool,
}

fn default_true() -> bool {
    true
}

fn default_snooze_minutes() -> u16 {
    10
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: ThemePreference::System,
            language: LanguagePreference::System,
            default_arm: Arm::Left,
            default_posture: Posture::Sitting,
            show_cycle_tracking: true,
            patient_label: String::new(),
            diagnosis_note: String::new(),
            alarm_mode: true,
            alarm_sound_uri: String::new(),
            alarm_sound_name: String::new(),
            alarm_snooze_minutes: 10,
            alarm_vibrate: true,
        }
    }
}
