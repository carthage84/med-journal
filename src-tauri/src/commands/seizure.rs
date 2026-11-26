use crate::state::AppState;
use med_core::{DateRangeFilter, NewSeizureEntry, SeizureEntry};
use tauri::State;

#[tauri::command]
pub fn list_seizures(
    state: State<'_, AppState>,
    filter: Option<DateRangeFilter>,
) -> Result<Vec<SeizureEntry>, String> {
    let filter = filter.unwrap_or_default();
    state.with_db(|db| db.list_seizures(&filter))
}

#[tauri::command]
pub fn create_seizure(
    state: State<'_, AppState>,
    entry: NewSeizureEntry,
) -> Result<SeizureEntry, String> {
    state.with_db(|db| db.create_seizure(&entry))
}

#[tauri::command]
pub fn update_seizure(
    state: State<'_, AppState>,
    id: String,
    entry: NewSeizureEntry,
) -> Result<SeizureEntry, String> {
    state.with_db(|db| db.update_seizure(&id, &entry))
}

#[tauri::command]
pub fn delete_seizure(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.with_db(|db| db.delete_seizure(&id))
}
