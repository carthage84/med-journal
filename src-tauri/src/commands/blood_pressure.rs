use crate::state::AppState;
use med_core::{BloodPressureEntry, DateRangeFilter, NewBloodPressureEntry};
use tauri::State;

#[tauri::command]
pub fn list_blood_pressure(
    state: State<'_, AppState>,
    filter: Option<DateRangeFilter>,
) -> Result<Vec<BloodPressureEntry>, String> {
    let filter = filter.unwrap_or_default();
    state.with_db(|db| db.list_blood_pressure(&filter))
}

#[tauri::command]
pub fn create_blood_pressure(
    state: State<'_, AppState>,
    entry: NewBloodPressureEntry,
) -> Result<BloodPressureEntry, String> {
    state.with_db(|db| db.create_blood_pressure(&entry))
}

#[tauri::command]
pub fn update_blood_pressure(
    state: State<'_, AppState>,
    id: String,
    entry: NewBloodPressureEntry,
) -> Result<BloodPressureEntry, String> {
    state.with_db(|db| db.update_blood_pressure(&id, &entry))
}

#[tauri::command]
pub fn delete_blood_pressure(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.with_db(|db| db.delete_blood_pressure(&id))
}
