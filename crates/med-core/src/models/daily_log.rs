use crate::error::{CoreError, CoreResult};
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

    pub fn label_pl(self) -> &'static str {
        match self {
            Self::Poor => "Zła",
            Self::Fair => "Średnia",
            Self::Good => "Dobra",
            Self::VeryGood => "Bardzo dobra",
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

    pub fn label_pl(self) -> &'static str {
        match self {
            Self::None => "Nie dotyczy / brak",
            Self::Menstruation => "Miesiączka",
            Self::Follicular => "Faza folikularna",
            Self::Ovulation => "Owulacja",
            Self::Luteal => "Faza lutealna",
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
            return Err(CoreError::Validation(format!(
                "Nieprawidłowy format daty: '{}'. Oczekiwano RRRR-MM-DD.",
                self.date
            )));
        }
        if let Some(hours) = self.sleep_hours
            && !(0.0..=24.0).contains(&hours)
        {
            return Err(CoreError::Validation(
                "Liczba godzin snu musi mieścić się w przedziale 0–24.".into(),
            ));
        }
        if let Some(stress) = self.stress_level
            && !(1..=5).contains(&stress)
        {
            return Err(CoreError::Validation(
                "Poziom stresu musi być w skali 1–5.".into(),
            ));
        }
        Ok(())
    }
}
