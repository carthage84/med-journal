use crate::models::blood_pressure::BloodPressureEntry;
use crate::models::daily_log::DailyLogEntry;
use crate::models::seizure::SeizureEntry;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DateRangeFilter {
    /// Inclusive YYYY-MM-DD
    pub from: Option<String>,
    /// Inclusive YYYY-MM-DD
    pub to: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BpStats {
    pub count: usize,
    pub avg_systolic: Option<u16>,
    pub avg_diastolic: Option<u16>,
    pub avg_pulse: Option<u16>,
    pub min_systolic: Option<u16>,
    pub max_systolic: Option<u16>,
    pub morning_avg_systolic: Option<u16>,
    pub morning_avg_diastolic: Option<u16>,
    pub evening_avg_systolic: Option<u16>,
    pub evening_avg_diastolic: Option<u16>,
    pub elevated_home_count: usize,
    pub arrhythmia_count: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TriggerCount {
    pub name: String,
    pub count: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeizureStats {
    pub total_count: usize,
    pub last_30_days_count: usize,
    pub days_since_last: Option<i64>,
    pub avg_duration_seconds: Option<u32>,
    pub top_triggers: Vec<TriggerCount>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DashboardSummary {
    pub bp_7d: BpStats,
    pub bp_30d: BpStats,
    pub latest_bp: Option<BloodPressureEntry>,
    pub seizure_stats: SeizureStats,
    pub latest_seizure: Option<SeizureEntry>,
    pub today_log: Option<DailyLogEntry>,
    pub active_medications_count: usize,
}
