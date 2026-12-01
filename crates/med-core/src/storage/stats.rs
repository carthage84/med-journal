use crate::error::CoreResult;
use crate::models::{
    BloodPressureEntry, BpStats, DashboardSummary, DateRangeFilter, DayPeriod, SeizureEntry,
    SeizureStats, TriggerCount,
};
use crate::storage::Database;
use chrono::{Duration, NaiveDate};
use std::collections::HashMap;

impl Database {
    pub fn dashboard_summary(&self, today: NaiveDate) -> CoreResult<DashboardSummary> {
        let from_7d = (today - Duration::days(6)).format("%Y-%m-%d").to_string();
        let from_30d = (today - Duration::days(29)).format("%Y-%m-%d").to_string();
        let today_str = today.format("%Y-%m-%d").to_string();

        let bp_7d_entries = self.list_blood_pressure(&DateRangeFilter {
            from: Some(from_7d),
            to: Some(today_str.clone()),
        })?;
        let bp_30d_entries = self.list_blood_pressure(&DateRangeFilter {
            from: Some(from_30d),
            to: Some(today_str.clone()),
        })?;
        let all_bp = self.list_blood_pressure(&DateRangeFilter::default())?;
        let all_seizures = self.list_seizures(&DateRangeFilter::default())?;
        let today_log = self.get_daily_log(&today_str)?;
        let active_meds = self.list_medications(true)?;

        Ok(DashboardSummary {
            bp_7d: compute_bp_stats(&bp_7d_entries),
            bp_30d: compute_bp_stats(&bp_30d_entries),
            latest_bp: all_bp.into_iter().next(),
            seizure_stats: compute_seizure_stats(&all_seizures, today),
            latest_seizure: all_seizures.into_iter().next(),
            today_log,
            active_medications_count: active_meds.len(),
        })
    }
}

pub fn compute_bp_stats(entries: &[BloodPressureEntry]) -> BpStats {
    if entries.is_empty() {
        return BpStats::default();
    }

    let count = entries.len();
    let sum_sys: u64 = entries.iter().map(|e| u64::from(e.avg_systolic)).sum();
    let sum_dia: u64 = entries.iter().map(|e| u64::from(e.avg_diastolic)).sum();
    let pulses: Vec<u64> = entries
        .iter()
        .filter_map(|e| e.avg_pulse.map(u64::from))
        .collect();

    let min_systolic = entries.iter().map(|e| e.avg_systolic).min();
    let max_systolic = entries.iter().map(|e| e.avg_systolic).max();

    let morning: Vec<&BloodPressureEntry> = entries
        .iter()
        .filter(|e| e.day_period == DayPeriod::Morning)
        .collect();
    let evening: Vec<&BloodPressureEntry> = entries
        .iter()
        .filter(|e| e.day_period == DayPeriod::Evening)
        .collect();

    let avg_u16 = |vals: &[u64]| -> Option<u16> {
        if vals.is_empty() {
            None
        } else {
            let sum: u64 = vals.iter().sum();
            Some(((sum + (vals.len() as u64 / 2)) / vals.len() as u64) as u16)
        }
    };

    let morning_sys: Vec<u64> = morning.iter().map(|e| u64::from(e.avg_systolic)).collect();
    let morning_dia: Vec<u64> = morning.iter().map(|e| u64::from(e.avg_diastolic)).collect();
    let evening_sys: Vec<u64> = evening.iter().map(|e| u64::from(e.avg_systolic)).collect();
    let evening_dia: Vec<u64> = evening.iter().map(|e| u64::from(e.avg_diastolic)).collect();

    let elevated_home_count = entries
        .iter()
        .filter(|e| e.category.is_elevated_home())
        .count();
    let arrhythmia_count = entries.iter().filter(|e| e.arrhythmia_detected).count();

    BpStats {
        count,
        avg_systolic: Some(((sum_sys + (count as u64 / 2)) / count as u64) as u16),
        avg_diastolic: Some(((sum_dia + (count as u64 / 2)) / count as u64) as u16),
        avg_pulse: avg_u16(&pulses),
        min_systolic,
        max_systolic,
        morning_avg_systolic: avg_u16(&morning_sys),
        morning_avg_diastolic: avg_u16(&morning_dia),
        evening_avg_systolic: avg_u16(&evening_sys),
        evening_avg_diastolic: avg_u16(&evening_dia),
        elevated_home_count,
        arrhythmia_count,
    }
}

pub fn compute_seizure_stats(entries: &[SeizureEntry], today: NaiveDate) -> SeizureStats {
    if entries.is_empty() {
        return SeizureStats::default();
    }

    let cutoff_30d = (today - Duration::days(29)).format("%Y-%m-%d").to_string();
    let last_30_days_count = entries
        .iter()
        .filter(|e| {
            e.occurred_at
                .get(..10)
                .is_some_and(|d| d >= cutoff_30d.as_str())
        })
        .count();

    let days_since_last = entries
        .iter()
        .filter_map(|e| {
            e.occurred_at
                .get(..10)
                .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
        })
        .max()
        .map(|latest| (today - latest).num_days().max(0));

    let durations: Vec<u64> = entries
        .iter()
        .filter_map(|e| e.duration_seconds.map(u64::from))
        .collect();
    let avg_duration_seconds = if durations.is_empty() {
        None
    } else {
        let sum: u64 = durations.iter().sum();
        Some((sum / durations.len() as u64) as u32)
    };

    let mut trigger_map: HashMap<String, usize> = HashMap::new();
    for entry in entries {
        for trigger in &entry.triggers {
            let trimmed = trigger.trim();
            if !trimmed.is_empty() {
                *trigger_map.entry(trimmed.to_string()).or_insert(0) += 1;
            }
        }
    }
    let mut top_triggers: Vec<TriggerCount> = trigger_map
        .into_iter()
        .map(|(name, count)| TriggerCount { name, count })
        .collect();
    top_triggers.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.name.cmp(&b.name)));
    top_triggers.truncate(5);

    SeizureStats {
        total_count: entries.len(),
        last_30_days_count,
        days_since_last,
        avg_duration_seconds,
        top_triggers,
    }
}
