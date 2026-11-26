use crate::state::AppState;
use chrono::Local;
use med_core::{AppSettings, DashboardSummary};
use tauri::State;

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    state.with_db(|db| db.get_settings())
}

#[tauri::command]
pub fn save_settings(
    state: State<'_, AppState>,
    settings: AppSettings,
) -> Result<AppSettings, String> {
    state.with_db(|db| db.save_settings(&settings))
}

#[tauri::command]
pub fn get_dashboard_summary(state: State<'_, AppState>) -> Result<DashboardSummary, String> {
    let today = Local::now().date_naive();
    state.with_db(|db| db.dashboard_summary(today))
}
