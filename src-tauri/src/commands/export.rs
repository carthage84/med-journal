use crate::state::AppState;
use chrono::Local;
use med_core::i18n::{Locale, tf};
use med_core::{DateRangeFilter, ExportOptions, ImportSummary};
use serde::Serialize;
use std::path::PathBuf;
use tauri::State;

#[derive(Debug, Clone, Serialize)]
pub struct ExportFileResult {
    pub saved_path: String,
    pub filename: String,
    pub mime_type: String,
    pub size_bytes: usize,
}

fn sanitize_slug_part(raw: &str) -> Option<String> {
    let cleaned: String = raw
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect();
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned)
    }
}

fn date_range_slug(from: Option<&str>, to: Option<&str>) -> String {
    let f = from.and_then(sanitize_slug_part);
    let t = to.and_then(sanitize_slug_part);
    match (f, t) {
        (Some(a), Some(b)) => format!("{a}_{b}"),
        (Some(a), None) => format!("from-{a}"),
        (None, Some(b)) => format!("until-{b}"),
        (None, None) => format!("all_{}", Local::now().format("%Y-%m-%d")),
    }
}

#[tauri::command]
pub fn export_pdf_report(
    state: State<'_, AppState>,
    mut options: ExportOptions,
    locale: Option<Locale>,
    target_path: Option<String>,
) -> Result<ExportFileResult, String> {
    options.locale = locale.unwrap_or_else(|| state.active_locale());
    let bytes = state.with_db(|db| db.export_pdf(&options))?;
    let slug = date_range_slug(options.from.as_deref(), options.to.as_deref());
    let filename = format!("med-journal-report_{slug}.pdf");
    write_export(&state, target_path, &filename, "application/pdf", &bytes)
}

#[tauri::command]
pub fn export_csv_dataset(
    state: State<'_, AppState>,
    dataset: String,
    filter: Option<DateRangeFilter>,
    locale: Option<Locale>,
    target_path: Option<String>,
) -> Result<ExportFileResult, String> {
    let filter = filter.unwrap_or_default();
    let active_locale = locale.unwrap_or_else(|| state.active_locale());
    let (prefix, csv_text) = match dataset.as_str() {
        "blood_pressure" => (
            "blood-pressure",
            state.with_db(|db| db.export_blood_pressure_csv(&filter, active_locale))?,
        ),
        "seizures" => (
            "seizures",
            state.with_db(|db| db.export_seizures_csv(&filter, active_locale))?,
        ),
        "daily_logs" => (
            "daily-log",
            state.with_db(|db| db.export_daily_logs_csv(&filter, active_locale))?,
        ),
        "medication_intakes" => (
            "medication-intakes",
            state.with_db(|db| db.export_medication_intakes_csv(&filter, active_locale))?,
        ),
        _ => {
            return Err(tf(
                active_locale,
                "err.export.unknown_dataset",
                &[("dataset", &dataset)],
            ));
        }
    };
    let slug = date_range_slug(filter.from.as_deref(), filter.to.as_deref());
    let filename = format!("med-journal-{prefix}_{slug}.csv");
    write_export(
        &state,
        target_path,
        &filename,
        "text/csv;charset=utf-8",
        csv_text.as_bytes(),
    )
}

#[tauri::command]
pub fn export_json_backup(
    state: State<'_, AppState>,
    options: ExportOptions,
    target_path: Option<String>,
) -> Result<ExportFileResult, String> {
    let json = state.with_db(|db| db.export_json(&options))?;
    let stamp = Local::now().format("%Y-%m-%d_%H-%M");
    let filename = format!("med-journal-backup_{stamp}.json");
    write_export(
        &state,
        target_path,
        &filename,
        "application/json",
        json.as_bytes(),
    )
}

#[tauri::command]
pub fn import_json_backup_file(
    state: State<'_, AppState>,
    path: String,
    restore_settings: bool,
) -> Result<ImportSummary, String> {
    let locale = state.active_locale();
    let content = std::fs::read_to_string(&path).map_err(|e| {
        let msg = e.to_string();
        tf(locale, "err.io.read_backup", &[("msg", &msg)])
    })?;
    state.with_db(|db| db.import_json(&content, restore_settings))
}

#[tauri::command]
pub fn import_json_backup_text(
    state: State<'_, AppState>,
    content: String,
    restore_settings: bool,
) -> Result<ImportSummary, String> {
    state.with_db(|db| db.import_json(&content, restore_settings))
}

fn write_export(
    state: &AppState,
    target_path: Option<String>,
    filename: &str,
    mime_type: &str,
    bytes: &[u8],
) -> Result<ExportFileResult, String> {
    let locale = state.active_locale();
    let dest = match target_path.filter(|p| !p.trim().is_empty()) {
        Some(custom) => PathBuf::from(custom),
        None => state.default_export_path(filename),
    };
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| {
            let msg = e.to_string();
            tf(locale, "err.io.create_dir", &[("msg", &msg)])
        })?;
    }
    std::fs::write(&dest, bytes).map_err(|e| {
        let msg = e.to_string();
        tf(locale, "err.io.write_export", &[("msg", &msg)])
    })?;

    Ok(ExportFileResult {
        saved_path: dest.to_string_lossy().to_string(),
        filename: dest
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| filename.to_string()),
        mime_type: mime_type.to_string(),
        size_bytes: bytes.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::date_range_slug;

    #[test]
    fn sanitizes_date_range_slug_to_safe_filename_chars() {
        assert_eq!(
            date_range_slug(Some("2026-01-01"), Some("2026-01-31")),
            "2026-01-01_2026-01-31"
        );
        assert_eq!(
            date_range_slug(Some("../../etc/passwd"), Some("2026/02\\01")),
            "etcpasswd_20260201"
        );
        assert!(date_range_slug(Some("../.."), Some("   ")).starts_with("all_"));
    }
}
