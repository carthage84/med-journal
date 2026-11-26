use crate::error::{CoreError, CoreResult};
use crate::i18n::{Locale, t};
use crate::models::blood_pressure::validate_timestamp;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum MedicationCategory {
    BloodPressure,
    Epilepsy,
    Rescue,
    #[default]
    Other,
}

impl MedicationCategory {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BloodPressure => "blood_pressure",
            Self::Epilepsy => "epilepsy",
            Self::Rescue => "rescue",
            Self::Other => "other",
        }
    }

    pub fn label(self, locale: Locale) -> String {
        match self {
            Self::BloodPressure => t(locale, "med.category.blood_pressure"),
            Self::Epilepsy => t(locale, "med.category.epilepsy"),
            Self::Rescue => t(locale, "med.category.rescue"),
            Self::Other => t(locale, "med.category.other"),
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "blood_pressure" => Self::BloodPressure,
            "epilepsy" => Self::Epilepsy,
            "rescue" => Self::Rescue,
            _ => Self::Other,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Medication {
    pub id: String,
    pub name: String,
    pub dosage: String,
    pub schedule: String,
    pub category: MedicationCategory,
    pub active: bool,
    pub started_at: Option<String>,
    pub changed_at: Option<String>,
    pub notes: String,
    #[serde(default)]
    pub reminder_enabled: bool,
    /// Daily reminder times in 24h HH:MM format (e.g. ["08:00", "20:00"] for every 12h).
    #[serde(default)]
    pub reminder_times: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewMedication {
    pub name: String,
    pub dosage: String,
    pub schedule: String,
    pub category: MedicationCategory,
    pub active: bool,
    pub started_at: Option<String>,
    pub changed_at: Option<String>,
    pub notes: String,
    #[serde(default)]
    pub reminder_enabled: bool,
    #[serde(default)]
    pub reminder_times: Vec<String>,
}

impl NewMedication {
    pub fn validate(&self) -> CoreResult<()> {
        if self.name.trim().is_empty() {
            return Err(CoreError::validation("err.med.name_empty"));
        }
        if self.dosage.trim().is_empty() {
            return Err(CoreError::validation("err.med.dosage_empty"));
        }
        for date in [&self.started_at, &self.changed_at].into_iter().flatten() {
            if !date.trim().is_empty()
                && chrono::NaiveDate::parse_from_str(date.trim(), "%Y-%m-%d").is_err()
            {
                return Err(CoreError::validation_params(
                    "err.med.date_format",
                    vec![("value", date.clone())],
                ));
            }
        }
        for time in &self.reminder_times {
            validate_hhmm(time)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum IntakeStatus {
    #[default]
    Taken,
    Skipped,
}

impl IntakeStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Taken => "taken",
            Self::Skipped => "skipped",
        }
    }

    pub fn label(self, locale: Locale) -> String {
        match self {
            Self::Taken => t(locale, "intake.status.taken"),
            Self::Skipped => t(locale, "intake.status.skipped"),
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "skipped" => Self::Skipped,
            _ => Self::Taken,
        }
    }
}

/// Exact timestamped log entry of taking or skipping a medication dose.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MedicationIntake {
    pub id: String,
    pub medication_id: String,
    pub medication_name: String,
    pub dosage: String,
    /// Local calendar date this dose belongs to: YYYY-MM-DD
    pub scheduled_date: String,
    /// Scheduled HH:MM slot (e.g. "08:00" or "20:00"), or None for ad-hoc/rescue doses
    pub scheduled_time: Option<String>,
    pub status: IntakeStatus,
    /// Exact local ISO-8601 date & time when confirmed: YYYY-MM-DDTHH:MM:SS
    pub taken_at: String,
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewMedicationIntake {
    pub medication_id: String,
    pub scheduled_date: String,
    pub scheduled_time: Option<String>,
    pub status: IntakeStatus,
    pub taken_at: String,
    pub notes: String,
}

impl NewMedicationIntake {
    pub fn validate(&self) -> CoreResult<()> {
        if chrono::NaiveDate::parse_from_str(self.scheduled_date.trim(), "%Y-%m-%d").is_err() {
            return Err(CoreError::validation_params(
                "err.daily.date_format",
                vec![("value", self.scheduled_date.clone())],
            ));
        }
        if let Some(time) = self.scheduled_time.as_deref().map(str::trim)
            && !time.is_empty()
        {
            validate_hhmm(time)?;
        }
        validate_timestamp(&self.taken_at)?;
        Ok(())
    }
}

/// Computed scheduled dose slot for a given day, paired with its intake record if logged.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduledDoseItem {
    pub medication_id: String,
    pub medication_name: String,
    pub dosage: String,
    pub category: MedicationCategory,
    pub scheduled_date: String,
    pub scheduled_time: String,
    pub intake: Option<MedicationIntake>,
}

pub(crate) fn validate_hhmm(value: &str) -> CoreResult<()> {
    let trimmed = value.trim();
    if trimmed.len() == 5
        && chrono::NaiveTime::parse_from_str(trimmed, "%H:%M").is_ok()
    {
        Ok(())
    } else {
        Err(CoreError::validation_params(
            "err.med.reminder_time_format",
            vec![("value", value.to_string())],
        ))
    }
}

pub(crate) fn normalize_reminder_times(times: &[String]) -> Vec<String> {
    let mut cleaned: Vec<String> = times
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    cleaned.sort();
    cleaned.dedup();
    cleaned
}
