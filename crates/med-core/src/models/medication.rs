use crate::error::{CoreError, CoreResult};
use crate::i18n::{Locale, t, tf};
use crate::models::blood_pressure::validate_timestamp;
use chrono::{Datelike, NaiveDate};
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ReminderFrequency {
    /// Taken every day (default — e.g. anti-seizure meds 2x daily).
    #[default]
    Daily,
    /// Taken on specific ISO weekdays: 1 = Monday .. 7 = Sunday.
    Weekdays,
    /// Taken every N days (e.g. every 2 days) anchored to `reminder_start_date`.
    EveryNDays,
}

impl ReminderFrequency {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Daily => "daily",
            Self::Weekdays => "weekdays",
            Self::EveryNDays => "every_n_days",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "weekdays" => Self::Weekdays,
            "every_n_days" => Self::EveryNDays,
            _ => Self::Daily,
        }
    }
}

pub(crate) fn default_interval_days() -> u16 {
    2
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
    /// Reminder times in 24h HH:MM format (e.g. ["08:00", "20:00"] for every 12h).
    #[serde(default)]
    pub reminder_times: Vec<String>,
    /// Recurrence mode for scheduled doses and alerts.
    #[serde(default)]
    pub reminder_frequency: ReminderFrequency,
    /// ISO weekdays (1 = Mon .. 7 = Sun) used when `reminder_frequency == Weekdays`.
    #[serde(default)]
    pub reminder_weekdays: Vec<u8>,
    /// Interval in days (>= 2) used when `reminder_frequency == EveryNDays`.
    #[serde(default = "default_interval_days")]
    pub reminder_interval_days: u16,
    /// Anchor date (YYYY-MM-DD) used when `reminder_frequency == EveryNDays`.
    #[serde(default)]
    pub reminder_start_date: Option<String>,
}

impl Medication {
    /// Returns true if this active medication has scheduled reminder slots on `date`.
    pub fn is_scheduled_on(&self, date: NaiveDate) -> bool {
        if !self.active || !self.reminder_enabled || self.reminder_times.is_empty() {
            return false;
        }
        match self.reminder_frequency {
            ReminderFrequency::Daily => true,
            ReminderFrequency::Weekdays => {
                let iso_day = date.weekday().number_from_monday() as u8;
                self.reminder_weekdays.contains(&iso_day)
            }
            ReminderFrequency::EveryNDays => {
                let interval = i64::from(self.reminder_interval_days.max(1));
                let anchor = self
                    .reminder_start_date
                    .as_deref()
                    .or(self.started_at.as_deref())
                    .and_then(|s| NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d").ok());
                match anchor {
                    Some(start) => {
                        let diff = (date - start).num_days();
                        diff >= 0 && diff % interval == 0
                    }
                    None => true,
                }
            }
        }
    }

    /// Human-readable localized recurrence description (for PDF reports).
    pub fn frequency_label(&self, locale: Locale) -> String {
        match self.reminder_frequency {
            ReminderFrequency::Daily => t(locale, "med.freq.daily"),
            ReminderFrequency::Weekdays => {
                let days: Vec<String> = self
                    .reminder_weekdays
                    .iter()
                    .filter(|&&d| (1..=7).contains(&d))
                    .map(|d| t(locale, &format!("med.weekday.{d}")))
                    .collect();
                if days.is_empty() {
                    t(locale, "med.freq.daily")
                } else {
                    days.join(", ")
                }
            }
            ReminderFrequency::EveryNDays => {
                let days = self.reminder_interval_days.max(2).to_string();
                tf(locale, "med.freq.every_n_days", &[("days", &days)])
            }
        }
    }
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
    #[serde(default)]
    pub reminder_frequency: ReminderFrequency,
    #[serde(default)]
    pub reminder_weekdays: Vec<u8>,
    #[serde(default = "default_interval_days")]
    pub reminder_interval_days: u16,
    #[serde(default)]
    pub reminder_start_date: Option<String>,
}

impl NewMedication {
    pub fn validate(&self) -> CoreResult<()> {
        if self.name.trim().is_empty() {
            return Err(CoreError::validation("err.med.name_empty"));
        }
        if self.dosage.trim().is_empty() {
            return Err(CoreError::validation("err.med.dosage_empty"));
        }
        for date in [
            &self.started_at,
            &self.changed_at,
            &self.reminder_start_date,
        ]
        .into_iter()
        .flatten()
        {
            if !date.trim().is_empty()
                && NaiveDate::parse_from_str(date.trim(), "%Y-%m-%d").is_err()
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
        for &day in &self.reminder_weekdays {
            if !(1..=7).contains(&day) {
                return Err(CoreError::validation_params(
                    "err.med.weekday_invalid",
                    vec![("value", day.to_string())],
                ));
            }
        }
        if self.reminder_enabled {
            match self.reminder_frequency {
                ReminderFrequency::Daily => {}
                ReminderFrequency::Weekdays => {
                    if self.reminder_weekdays.is_empty() {
                        return Err(CoreError::validation("err.med.weekdays_empty"));
                    }
                }
                ReminderFrequency::EveryNDays => {
                    if !(2..=365).contains(&self.reminder_interval_days) {
                        return Err(CoreError::validation("err.med.interval_range"));
                    }
                }
            }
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
        if NaiveDate::parse_from_str(self.scheduled_date.trim(), "%Y-%m-%d").is_err() {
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
    if trimmed.len() == 5 && chrono::NaiveTime::parse_from_str(trimmed, "%H:%M").is_ok() {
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

pub(crate) fn normalize_weekdays(days: &[u8]) -> Vec<u8> {
    let mut cleaned: Vec<u8> = days
        .iter()
        .copied()
        .filter(|d| (1..=7).contains(d))
        .collect();
    cleaned.sort_unstable();
    cleaned.dedup();
    cleaned
}
