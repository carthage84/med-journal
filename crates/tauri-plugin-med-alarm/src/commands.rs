use crate::MedAlarmExt;
use crate::models::{
    AlarmSoundInfo, NativeAlarmSpec, PendingAlarmAction, PickSoundArgs, PreviewSoundArgs,
};
use tauri::{AppHandle, Runtime};

#[tauri::command]
pub fn is_native_alarm_supported<R: Runtime>(app: AppHandle<R>) -> bool {
    app.med_alarm().is_native_supported()
}

#[tauri::command]
pub fn pick_alarm_sound<R: Runtime>(
    app: AppHandle<R>,
    current_uri: Option<String>,
    picker_title: Option<String>,
) -> crate::Result<Option<AlarmSoundInfo>> {
    app.med_alarm().pick_alarm_sound(PickSoundArgs {
        current_uri,
        picker_title,
    })
}

#[tauri::command]
pub fn preview_alarm_sound<R: Runtime>(
    app: AppHandle<R>,
    sound_uri: Option<String>,
) -> crate::Result<()> {
    app.med_alarm()
        .preview_alarm_sound(PreviewSoundArgs { sound_uri })
}

#[tauri::command]
pub fn stop_preview_sound<R: Runtime>(app: AppHandle<R>) -> crate::Result<()> {
    app.med_alarm().stop_preview_sound()
}

#[tauri::command]
pub fn sync_native_alarms<R: Runtime>(
    app: AppHandle<R>,
    alarms: Vec<NativeAlarmSpec>,
) -> crate::Result<()> {
    app.med_alarm().sync_native_alarms(alarms)
}

#[tauri::command]
pub fn stop_ringing_alarm<R: Runtime>(app: AppHandle<R>) -> crate::Result<()> {
    app.med_alarm().stop_ringing_alarm()
}

#[tauri::command]
pub fn snooze_ringing_alarm<R: Runtime>(app: AppHandle<R>, minutes: u16) -> crate::Result<()> {
    app.med_alarm().snooze_ringing_alarm(minutes)
}

#[tauri::command]
pub fn take_pending_alarm_actions<R: Runtime>(
    app: AppHandle<R>,
) -> crate::Result<Vec<PendingAlarmAction>> {
    app.med_alarm().take_pending_alarm_actions()
}
