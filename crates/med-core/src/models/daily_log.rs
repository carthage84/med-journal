use crate::error::{CoreError, CoreResult};
use crate::i18n::{Locale, t};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SleepQuality {
    Poor,
    Fair,
    Good,
    VeryGood,
}

impl SleepQuality {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Poor => "poor",
            Self::Fair => "fair",
            Self::Good => "good",
            Self::VeryGood => "very_good",
        }
    }

    pub fn label(self, locale: Locale) -> String {
        match self {
            Self::Poor => t(locale, "daily.sleep.poor"),
            Self::Fair => t(locale, "daily.sleep.fair"),
            Self::Good => t(locale, "daily.sleep.good"),
            Self::VeryGood => t(locale, "daily.sleep.very_good"),
        }
    }

    pub fn from_db(s: &str) -> Option<Self> {
        match s {
            "poor" => Some(Self::Poor),
            "fair" => Some(Self::Fair),
            "good" => Some(Self::Good),
            "very_good" => Some(Self::VeryGood),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CyclePhase {
    #[default]
    None,
    Menstruation,
    Follicular,
    Ovulation,
    Luteal,
}

impl CyclePhase {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Menstruation => "menstruation",
            Self::Follicular => "follicular",
            Self::Ovulation => "ovulation",
            Self::Luteal => "luteal",
        }
    }

    pub fn label(self, locale: Locale) -> String {
        match self {
            Self::None => t(locale, "daily.cycle.none"),
            Self::Menstruation => t(locale, "daily.cycle.menstruation"),
            Self::Follicular => t(locale, "daily.cycle.follicular"),
            Self::Ovulation => t(locale, "daily.cycle.ovulation"),
            Self::Luteal => t(locale, "daily.cycle.luteal"),
        }
    }

    pub fn from_db(s: &str) -> Option<Self> {
        match s {
            "none" => Some(Self::None),
            "menstruation" => Some(Self::Menstruation),
            "follicular" => Some(Self::Follicular),
            "ovulation" => Some(Self::Ovulation),
            "luteal" => Some(Self::Luteal),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DailyLogEntry {
    /// Local ISO date: YYYY-MM-DD
    pub date: String,
    pub meds_taken: bool,
    pub missed_meds_note: String,
    pub sleep_hours: Option<f32>,
    pub sleep_quality: Option<SleepQuality>,
    pub stress_level: Option<u8>,
    pub side_effects: Vec<String>,
    pub cycle_phase: Option<CyclePhase>,
    pub notes: String,
}

impl DailyLogEntry {
    pub fn validate(&self) -> CoreResult<()> {
        if chrono::NaiveDate::parse_from_str(self.date.trim(), "%Y-%m-%d").is_err() {
            return Err(CoreError::validation_params(
                "err.daily.date_format",
                vec![("value", self.date.clone())],
            ));
        }
        if let Some(hours) = self.sleep_hours
            && !(0.0..=24.0).contains(&hours)
        {
            return Err(CoreError::validation("err.daily.sleep_range"));
        }
        if let Some(stress) = self.stress_level
            && !(1..=5).contains(&stress)
        {
            return Err(CoreError::validation("err.daily.stress_range"));
        }
        Ok(())
    }
}
