use crate::MedAlarmExt;
use crate::models::{
    AlarmSoundInfo, NativeAlarmSpec, PendingAlarmAction, PickSoundArgs, PickedTextFile,
    PreviewSoundArgs, SaveFileArgs, SavedDocumentInfo, ShareFileArgs, SystemDateFormatInfo,
};
use tauri::{AppHandle, Runtime};

#[tauri::command]
pub fn is_native_alarm_supported<R: Runtime>(app: AppHandle<R>) -> bool {
    app.med_alarm().is_native_supported()
}

#[tauri::command]
pub async fn pick_alarm_sound<R: Runtime>(
    app: AppHandle<R>,
    current_uri: Option<String>,
    picker_title: Option<String>,
) -> crate::Result<Option<AlarmSoundInfo>> {
    tauri::async_runtime::spawn_blocking(move || {
        app.med_alarm().pick_alarm_sound(PickSoundArgs {
            current_uri,
            picker_title,
        })
    })
    .await
    .map_err(|e| crate::Error::Message(e.to_string()))?
}

#[tauri::command]
pub async fn preview_alarm_sound<R: Runtime>(
    app: AppHandle<R>,
    sound_uri: Option<String>,
    looping: Option<bool>,
    vibrate: Option<bool>,
) -> crate::Result<()> {
    tauri::async_runtime::spawn_blocking(move || {
        app.med_alarm().preview_alarm_sound(PreviewSoundArgs {
            sound_uri,
            looping: looping.unwrap_or(false),
            vibrate: vibrate.unwrap_or(false),
        })
    })
    .await
    .map_err(|e| crate::Error::Message(e.to_string()))?
}

#[tauri::command]
pub async fn stop_preview_sound<R: Runtime>(app: AppHandle<R>) -> crate::Result<()> {
    tauri::async_runtime::spawn_blocking(move || app.med_alarm().stop_preview_sound())
        .await
        .map_err(|e| crate::Error::Message(e.to_string()))?
}

#[tauri::command]
pub async fn sync_native_alarms<R: Runtime>(
    app: AppHandle<R>,
    alarms: Vec<NativeAlarmSpec>,
) -> crate::Result<()> {
    tauri::async_runtime::spawn_blocking(move || app.med_alarm().sync_native_alarms(alarms))
        .await
        .map_err(|e| crate::Error::Message(e.to_string()))?
}

#[tauri::command]
pub async fn stop_ringing_alarm<R: Runtime>(app: AppHandle<R>) -> crate::Result<()> {
    tauri::async_runtime::spawn_blocking(move || app.med_alarm().stop_ringing_alarm())
        .await
        .map_err(|e| crate::Error::Message(e.to_string()))?
}

#[tauri::command]
pub async fn snooze_ringing_alarm<R: Runtime>(
    app: AppHandle<R>,
    minutes: u16,
) -> crate::Result<()> {
    tauri::async_runtime::spawn_blocking(move || app.med_alarm().snooze_ringing_alarm(minutes))
        .await
        .map_err(|e| crate::Error::Message(e.to_string()))?
}

#[tauri::command]
pub async fn take_pending_alarm_actions<R: Runtime>(
    app: AppHandle<R>,
) -> crate::Result<Vec<PendingAlarmAction>> {
    tauri::async_runtime::spawn_blocking(move || app.med_alarm().take_pending_alarm_actions())
        .await
        .map_err(|e| crate::Error::Message(e.to_string()))?
}

#[tauri::command]
pub async fn share_exported_file<R: Runtime>(
    app: AppHandle<R>,
    file_path: String,
    mime_type: String,
    title: Option<String>,
) -> crate::Result<()> {
    tauri::async_runtime::spawn_blocking(move || {
        app.med_alarm().share_exported_file(ShareFileArgs {
            file_path,
            mime_type,
            title,
        })
    })
    .await
    .map_err(|e| crate::Error::Message(e.to_string()))?
}

#[tauri::command]
pub async fn save_exported_file<R: Runtime>(
    app: AppHandle<R>,
    source_path: String,
    filename: String,
    mime_type: String,
) -> crate::Result<Option<SavedDocumentInfo>> {
    tauri::async_runtime::spawn_blocking(move || {
        app.med_alarm().save_exported_file(SaveFileArgs {
            source_path,
            filename,
            mime_type,
        })
    })
    .await
    .map_err(|e| crate::Error::Message(e.to_string()))?
}

#[tauri::command]
pub async fn pick_json_file<R: Runtime>(
    app: AppHandle<R>,
) -> crate::Result<Option<PickedTextFile>> {
    tauri::async_runtime::spawn_blocking(move || app.med_alarm().pick_json_file())
        .await
        .map_err(|e| crate::Error::Message(e.to_string()))?
}

#[tauri::command]
pub async fn get_system_date_format<R: Runtime>(
    app: AppHandle<R>,
) -> crate::Result<Option<SystemDateFormatInfo>> {
    tauri::async_runtime::spawn_blocking(move || app.med_alarm().get_system_date_format())
        .await
        .map_err(|e| crate::Error::Message(e.to_string()))?
}
