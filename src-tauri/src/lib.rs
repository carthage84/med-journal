mod commands;
mod state;

use state::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_med_alarm::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let data_dir = app
                .path()
                .app_local_data_dir()
                .map_err(|e| format!("Cannot access app local data directory: {e}"))?;
            let exports_dir = app
                .path()
                .app_cache_dir()
                .unwrap_or_else(|_| data_dir.clone())
                .join("exports");

            let db_path = data_dir.join("med_journal.db");
            let state = AppState::new(db_path, exports_dir)?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::blood_pressure::list_blood_pressure,
            commands::blood_pressure::create_blood_pressure,
            commands::blood_pressure::update_blood_pressure,
            commands::blood_pressure::delete_blood_pressure,
            commands::seizure::list_seizures,
            commands::seizure::create_seizure,
            commands::seizure::update_seizure,
            commands::seizure::delete_seizure,
            commands::daily_log::get_daily_log,
            commands::daily_log::list_daily_logs,
            commands::daily_log::upsert_daily_log,
            commands::daily_log::delete_daily_log,
            commands::medication::list_medications,
            commands::medication::create_medication,
            commands::medication::update_medication,
            commands::medication::delete_medication,
            commands::medication::get_daily_dose_schedule,
            commands::medication::record_medication_intake,
            commands::medication::list_medication_intakes,
            commands::medication::delete_medication_intake,
            commands::settings::get_settings,
            commands::settings::save_settings,
            commands::settings::set_active_locale,
            commands::settings::get_dashboard_summary,
            commands::export::export_pdf_report,
            commands::export::export_csv_dataset,
            commands::export::export_json_backup,
            commands::export::import_json_backup_file,
            commands::export::import_json_backup_text,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Med Journal");
}
