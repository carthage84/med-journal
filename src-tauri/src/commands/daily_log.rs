use crate::state::AppState;
use med_core::{DailyLogEntry, DateRangeFilter};
use tauri::State;

#[tauri::command]
pub fn get_daily_log(
    state: State<'_, AppState>,
    date: String,
) -> Result<Option<DailyLogEntry>, String> {
    state.with_db(|db| db.get_daily_log(&date))
}

#[tauri::command]
pub fn list_daily_logs(
    state: State<'_, AppState>,
    filter: Option<DateRangeFilter>,
) -> Result<Vec<DailyLogEntry>, String> {
    let filter = filter.unwrap_or_default();
    state.with_db(|db| db.list_daily_logs(&filter))
}

#[tauri::command]
pub fn upsert_daily_log(
    state: State<'_, AppState>,
    entry: DailyLogEntry,
) -> Result<DailyLogEntry, String> {
    state.with_db(|db| db.upsert_daily_log(&entry))
}

#[tauri::command]
pub fn delete_daily_log(state: State<'_, AppState>, date: String) -> Result<(), String> {
    state.with_db(|db| db.delete_daily_log(&date))
}
