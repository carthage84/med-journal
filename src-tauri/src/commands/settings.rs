use crate::state::AppState;
use chrono::Local;
use med_core::{AppSettings, DashboardSummary, Locale};
use tauri::State;

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    state.with_db(|db| db.get_settings())
}

#[tauri::command]
pub fn save_settings(
    state: State<'_, AppState>,
    settings: AppSettings,
    resolved_locale: Option<Locale>,
) -> Result<AppSettings, String> {
    let saved = state.with_db(|db| db.save_settings(&settings))?;
    if let Some(locale) = resolved_locale {
        state.set_locale(locale);
    }
    Ok(saved)
}

#[tauri::command]
pub fn set_active_locale(state: State<'_, AppState>, locale: Locale) {
    state.set_locale(locale);
}

#[tauri::command]
pub fn get_dashboard_summary(state: State<'_, AppState>) -> Result<DashboardSummary, String> {
    let today = Local::now().date_naive();
    state.with_db(|db| db.dashboard_summary(today))
}
