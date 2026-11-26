pub mod csv_export;
pub mod json_backup;
mod pdf_charts;
pub mod pdf_report;

use crate::i18n::Locale;
use crate::models::DateRangeFilter;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportOptions {
    pub from: Option<String>,
    pub to: Option<String>,
    pub include_blood_pressure: bool,
    pub include_seizures: bool,
    pub include_daily_logs: bool,
    pub include_medications: bool,
    #[serde(default)]
    pub locale: Locale,
}

impl Default for ExportOptions {
    fn default() -> Self {
        Self {
            from: None,
            to: None,
            include_blood_pressure: true,
            include_seizures: true,
            include_daily_logs: true,
            include_medications: true,
            locale: Locale::En,
        }
    }
}

impl ExportOptions {
    pub fn date_filter(&self) -> DateRangeFilter {
        DateRangeFilter {
            from: self.from.clone().filter(|s| !s.trim().is_empty()),
            to: self.to.clone().filter(|s| !s.trim().is_empty()),
        }
    }
}

pub use json_backup::{BackupBundle, ImportSummary};
