use crate::state::AppState;
use chrono::Local;
use med_core::{
    DateRangeFilter, Medication, MedicationIntake, NewMedication, NewMedicationIntake,
    ScheduledDoseItem,
};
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

#[tauri::command]
pub fn get_daily_dose_schedule(
    state: State<'_, AppState>,
    date: Option<String>,
) -> Result<Vec<ScheduledDoseItem>, String> {
    let target_date = date
        .filter(|d| !d.trim().is_empty())
        .unwrap_or_else(|| Local::now().format("%Y-%m-%d").to_string());
    state.with_db(|db| db.get_daily_dose_schedule(&target_date))
}

#[tauri::command]
pub fn record_medication_intake(
    state: State<'_, AppState>,
    intake: NewMedicationIntake,
) -> Result<MedicationIntake, String> {
    state.with_db(|db| db.record_medication_intake(&intake))
}

#[tauri::command]
pub fn list_medication_intakes(
    state: State<'_, AppState>,
    filter: Option<DateRangeFilter>,
) -> Result<Vec<MedicationIntake>, String> {
    let filter = filter.unwrap_or_default();
    state.with_db(|db| db.list_medication_intakes(&filter))
}

#[tauri::command]
pub fn delete_medication_intake(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.with_db(|db| db.delete_medication_intake(&id))
}
