use crate::classification::BpCategory;
use crate::error::{CoreError, CoreResult};
use crate::i18n::{Locale, t};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Arm {
    #[default]
    Left,
    Right,
}

impl Arm {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }

    pub fn label(self, locale: Locale) -> String {
        match self {
            Self::Left => t(locale, "bp.arm.left"),
            Self::Right => t(locale, "bp.arm.right"),
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "right" => Self::Right,
            _ => Self::Left,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Posture {
    #[default]
    Sitting,
    Lying,
    Standing,
}

impl Posture {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sitting => "sitting",
            Self::Lying => "lying",
            Self::Standing => "standing",
        }
    }

    pub fn label(self, locale: Locale) -> String {
        match self {
            Self::Sitting => t(locale, "bp.posture.sitting"),
            Self::Lying => t(locale, "bp.posture.lying"),
            Self::Standing => t(locale, "bp.posture.standing"),
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "lying" => Self::Lying,
            "standing" => Self::Standing,
            _ => Self::Sitting,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DayPeriod {
    #[default]
    Morning,
    Afternoon,
    Evening,
    Night,
}

impl DayPeriod {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Morning => "morning",
            Self::Afternoon => "afternoon",
            Self::Evening => "evening",
            Self::Night => "night",
        }
    }

    pub fn label(self, locale: Locale) -> String {
        match self {
            Self::Morning => t(locale, "bp.period.morning"),
            Self::Afternoon => t(locale, "bp.period.afternoon"),
            Self::Evening => t(locale, "bp.period.evening"),
            Self::Night => t(locale, "bp.period.night"),
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "afternoon" => Self::Afternoon,
            "evening" => Self::Evening,
            "night" => Self::Night,
            _ => Self::Morning,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum MedicationRelation {
    BeforeMeds,
    AfterMeds,
    #[default]
    NotApplicable,
}

impl MedicationRelation {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BeforeMeds => "before_meds",
            Self::AfterMeds => "after_meds",
            Self::NotApplicable => "not_applicable",
        }
    }

    pub fn label(self, locale: Locale) -> String {
        match self {
            Self::BeforeMeds => t(locale, "bp.med_rel.before_meds"),
            Self::AfterMeds => t(locale, "bp.med_rel.after_meds"),
            Self::NotApplicable => t(locale, "bp.med_rel.not_applicable"),
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "before_meds" => Self::BeforeMeds,
            "after_meds" => Self::AfterMeds,
            _ => Self::NotApplicable,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BloodPressureEntry {
    pub id: String,
    /// Local ISO-8601 timestamp: YYYY-MM-DDTHH:MM:SS
    pub measured_at: String,
    pub systolic: u16,
    pub diastolic: u16,
    pub pulse: Option<u16>,
    /// Optional 2nd measurement in a PTNT/ESC HBPM 2-reading session
    pub systolic_2: Option<u16>,
    pub diastolic_2: Option<u16>,
    pub pulse_2: Option<u16>,
    pub avg_systolic: u16,
    pub avg_diastolic: u16,
    pub avg_pulse: Option<u16>,
    pub category: BpCategory,
    pub day_period: DayPeriod,
    pub arm: Arm,
    pub posture: Posture,
    pub medication_relation: MedicationRelation,
    pub arrhythmia_detected: bool,
    pub symptoms: Vec<String>,
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewBloodPressureEntry {
    pub measured_at: String,
    pub systolic: u16,
    pub diastolic: u16,
    pub pulse: Option<u16>,
    pub systolic_2: Option<u16>,
    pub diastolic_2: Option<u16>,
    pub pulse_2: Option<u16>,
    pub day_period: DayPeriod,
    pub arm: Arm,
    pub posture: Posture,
    pub medication_relation: MedicationRelation,
    pub arrhythmia_detected: bool,
    pub symptoms: Vec<String>,
    pub notes: String,
}

impl NewBloodPressureEntry {
    pub fn validate(&self) -> CoreResult<()> {
        validate_timestamp(&self.measured_at)?;
        validate_bp_pair(self.systolic, self.diastolic, "@key:bp.reading_1")?;
        if let Some(hr) = self.pulse {
            validate_pulse(hr, "@key:bp.reading_1")?;
        }

        match (self.systolic_2, self.diastolic_2) {
            (Some(s2), Some(d2)) => validate_bp_pair(s2, d2, "@key:bp.reading_2")?,
            (None, None) => {}
            _ => {
                return Err(CoreError::validation("err.bp.second_reading_incomplete"));
            }
        }
        if let Some(hr2) = self.pulse_2 {
            validate_pulse(hr2, "@key:bp.reading_2")?;
        }
        Ok(())
    }
}

pub fn compute_bp_averages(
    systolic: u16,
    diastolic: u16,
    pulse: Option<u16>,
    systolic_2: Option<u16>,
    diastolic_2: Option<u16>,
    pulse_2: Option<u16>,
) -> (u16, u16, Option<u16>) {
    let avg_sys = match systolic_2 {
        Some(s2) => (u32::from(systolic) + u32::from(s2)).div_ceil(2) as u16,
        None => systolic,
    };
    let avg_dia = match diastolic_2 {
        Some(d2) => (u32::from(diastolic) + u32::from(d2)).div_ceil(2) as u16,
        None => diastolic,
    };
    let avg_hr = match (pulse, pulse_2) {
        (Some(p1), Some(p2)) => Some((u32::from(p1) + u32::from(p2)).div_ceil(2) as u16),
        (Some(p1), None) => Some(p1),
        (None, Some(p2)) => Some(p2),
        (None, None) => None,
    };
    (avg_sys, avg_dia, avg_hr)
}

fn validate_bp_pair(systolic: u16, diastolic: u16, label_ref: &str) -> CoreResult<()> {
    if !(40..=300).contains(&systolic) {
        return Err(CoreError::validation_params(
            "err.bp.systolic_range",
            vec![("label", label_ref.to_string())],
        ));
    }
    if !(20..=200).contains(&diastolic) {
        return Err(CoreError::validation_params(
            "err.bp.diastolic_range",
            vec![("label", label_ref.to_string())],
        ));
    }
    if systolic <= diastolic {
        return Err(CoreError::validation_params(
            "err.bp.systolic_gt_diastolic",
            vec![
                ("label", label_ref.to_string()),
                ("sys", systolic.to_string()),
                ("dia", diastolic.to_string()),
            ],
        ));
    }
    Ok(())
}

fn validate_pulse(pulse: u16, label_ref: &str) -> CoreResult<()> {
    if !(25..=250).contains(&pulse) {
        return Err(CoreError::validation_params(
            "err.bp.pulse_range",
            vec![("label", label_ref.to_string())],
        ));
    }
    Ok(())
}

pub(crate) fn validate_timestamp(ts: &str) -> CoreResult<()> {
    let trimmed = ts.trim();
    if chrono::NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%dT%H:%M:%S").is_ok()
        || chrono::NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%dT%H:%M").is_ok()
    {
        Ok(())
    } else {
        Err(CoreError::validation_params(
            "err.timestamp_format",
            vec![("value", ts.to_string())],
        ))
    }
}

pub(crate) fn normalize_timestamp(ts: &str) -> String {
    let trimmed = ts.trim();
    if trimmed.len() == 16 {
        format!("{trimmed}:00")
    } else {
        trimmed.to_string()
    }
}
