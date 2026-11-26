use crate::error::{CoreError, CoreResult};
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

    pub fn label_pl(self) -> &'static str {
        match self {
            Self::Preserved => "Zachowana",
            Self::Impaired => "Zaburzona",
            Self::Lost => "Utrata przytomności",
            Self::Unknown => "Nieznana",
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

    pub fn label_pl(self) -> &'static str {
        match self {
            Self::Patient => "Pacjent",
            Self::Witness => "Świadek",
            Self::Both => "Pacjent i świadek",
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
            return Err(CoreError::Validation(
                "Czas trwania napadu nie może przekraczać 24 godzin (86400 s).".into(),
            ));
        }
        if let Some(mins) = self.recovery_minutes
            && mins > 2_880
        {
            return Err(CoreError::Validation(
                "Czas dochodzenia do siebie nie może przekraczać 48 godzin.".into(),
            ));
        }
        Ok(())
    }
}
