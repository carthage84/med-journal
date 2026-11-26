use crate::error::{CoreError, CoreResult};
use crate::i18n::{Locale, t};
use crate::models::blood_pressure::validate_timestamp;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ConsciousnessState {
    Preserved,
    Impaired,
    Lost,
    #[default]
    Unknown,
}

impl ConsciousnessState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Preserved => "preserved",
            Self::Impaired => "impaired",
            Self::Lost => "lost",
            Self::Unknown => "unknown",
        }
    }

    pub fn label(self, locale: Locale) -> String {
        match self {
            Self::Preserved => t(locale, "seizure.consciousness.preserved"),
            Self::Impaired => t(locale, "seizure.consciousness.impaired"),
            Self::Lost => t(locale, "seizure.consciousness.lost"),
            Self::Unknown => t(locale, "seizure.consciousness.unknown"),
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "preserved" => Self::Preserved,
            "impaired" => Self::Impaired,
            "lost" => Self::Lost,
            _ => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Reporter {
    #[default]
    Patient,
    Witness,
    Both,
}

impl Reporter {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Patient => "patient",
            Self::Witness => "witness",
            Self::Both => "both",
        }
    }

    pub fn label(self, locale: Locale) -> String {
        match self {
            Self::Patient => t(locale, "seizure.reporter.patient"),
            Self::Witness => t(locale, "seizure.reporter.witness"),
            Self::Both => t(locale, "seizure.reporter.both"),
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "witness" => Self::Witness,
            "both" => Self::Both,
            _ => Self::Patient,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeizureEntry {
    pub id: String,
    pub occurred_at: String,
    pub duration_seconds: Option<u32>,
    pub used_stopwatch: bool,
    pub consciousness: ConsciousnessState,
    pub seizure_types: Vec<String>,
    pub aura_present: bool,
    pub aura_symptoms: Vec<String>,
    pub triggers: Vec<String>,
    pub post_ictal_symptoms: Vec<String>,
    pub recovery_minutes: Option<u32>,
    pub injury_occurred: bool,
    pub injury_details: String,
    pub rescue_med_given: bool,
    pub rescue_med_details: String,
    pub emergency_called: bool,
    pub reporter: Reporter,
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewSeizureEntry {
    pub occurred_at: String,
    pub duration_seconds: Option<u32>,
    pub used_stopwatch: bool,
    pub consciousness: ConsciousnessState,
    pub seizure_types: Vec<String>,
    pub aura_present: bool,
    pub aura_symptoms: Vec<String>,
    pub triggers: Vec<String>,
    pub post_ictal_symptoms: Vec<String>,
    pub recovery_minutes: Option<u32>,
    pub injury_occurred: bool,
    pub injury_details: String,
    pub rescue_med_given: bool,
    pub rescue_med_details: String,
    pub emergency_called: bool,
    pub reporter: Reporter,
    pub notes: String,
}

impl NewSeizureEntry {
    pub fn validate(&self) -> CoreResult<()> {
        validate_timestamp(&self.occurred_at)?;
        if let Some(secs) = self.duration_seconds
            && secs > 86_400
        {
            return Err(CoreError::validation("err.seizure.duration_range"));
        }
        if let Some(mins) = self.recovery_minutes
            && mins > 2_880
        {
            return Err(CoreError::validation("err.seizure.recovery_range"));
        }
        Ok(())
    }
}
