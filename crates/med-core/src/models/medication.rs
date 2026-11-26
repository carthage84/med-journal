use crate::error::{CoreError, CoreResult};
use crate::i18n::{Locale, t};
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
        Ok(())
    }
}
