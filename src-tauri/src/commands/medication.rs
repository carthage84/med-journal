use crate::state::AppState;
use med_core::{Medication, NewMedication};
use tauri::State;

#[tauri::command]
pub fn list_medications(
    state: State<'_, AppState>,
    active_only: Option<bool>,
) -> Result<Vec<Medication>, String> {
    let active_only = active_only.unwrap_or(false);
    state.with_db(|db| db.list_medications(active_only))
}

#[tauri::command]
pub fn create_medication(
    state: State<'_, AppState>,
    medication: NewMedication,
) -> Result<Medication, String> {
    state.with_db(|db| db.create_medication(&medication))
}

#[tauri::command]
pub fn update_medication(
    state: State<'_, AppState>,
    id: String,
    medication: NewMedication,
) -> Result<Medication, String> {
    state.with_db(|db| db.update_medication(&id, &medication))
}

#[tauri::command]
pub fn delete_medication(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.with_db(|db| db.delete_medication(&id))
}
