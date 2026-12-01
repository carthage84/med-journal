mod commands;
#[cfg(desktop)]
mod desktop;
#[cfg(mobile)]
mod mobile;
pub mod models;

use serde::{Serialize, Serializer};
use tauri::{
    Manager, Runtime,
    plugin::{Builder, TauriPlugin},
};

#[cfg(desktop)]
use desktop::MedAlarm;
#[cfg(mobile)]
use mobile::MedAlarm;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[cfg(mobile)]
    #[error(transparent)]
    PluginInvoke(#[from] tauri::plugin::mobile::PluginInvokeError),

    #[error("{0}")]
    Message(String),
}

impl Serialize for Error {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;

pub trait MedAlarmExt<R: Runtime> {
    fn med_alarm(&self) -> &MedAlarm<R>;
}

impl<R: Runtime, T: Manager<R>> MedAlarmExt<R> for T {
    fn med_alarm(&self) -> &MedAlarm<R> {
        self.state::<MedAlarm<R>>().inner()
    }
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("med-alarm")
        .invoke_handler(tauri::generate_handler![
            commands::is_native_alarm_supported,
            commands::pick_alarm_sound,
            commands::preview_alarm_sound,
            commands::stop_preview_sound,
            commands::sync_native_alarms,
            commands::stop_ringing_alarm,
            commands::snooze_ringing_alarm,
            commands::take_pending_alarm_actions,
            commands::share_exported_file,
            commands::save_exported_file,
            commands::pick_json_file,
            commands::get_system_date_format,
        ])
        .setup(|app, api| {
            #[cfg(mobile)]
            let med_alarm = mobile::init(app, api)?;
            #[cfg(desktop)]
            let med_alarm = {
                let _ = api;
                desktop::init(app)?
            };
            app.manage(med_alarm);
            Ok(())
        })
        .build()
}
