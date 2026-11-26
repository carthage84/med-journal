use crate::models::{
    AlarmSoundInfo, NativeAlarmSpec, PendingAlarmAction, PickSoundArgs, PreviewSoundArgs,
};
use tauri::{AppHandle, Runtime};

pub struct MedAlarm<R: Runtime>(#[allow(dead_code)] pub AppHandle<R>);

pub fn init<R: Runtime>(app: &AppHandle<R>) -> crate::Result<MedAlarm<R>> {
    Ok(MedAlarm(app.clone()))
}

impl<R: Runtime> MedAlarm<R> {
    pub fn is_native_supported(&self) -> bool {
        false
    }

    pub fn pick_alarm_sound(&self, _args: PickSoundArgs) -> crate::Result<Option<AlarmSoundInfo>> {
        Ok(None)
    }

    pub fn preview_alarm_sound(&self, _args: PreviewSoundArgs) -> crate::Result<()> {
        Ok(())
    }

    pub fn stop_preview_sound(&self) -> crate::Result<()> {
        Ok(())
    }

    pub fn sync_native_alarms(&self, _alarms: Vec<NativeAlarmSpec>) -> crate::Result<()> {
        Ok(())
    }

    pub fn stop_ringing_alarm(&self) -> crate::Result<()> {
        Ok(())
    }

    pub fn snooze_ringing_alarm(&self, _minutes: u16) -> crate::Result<()> {
        Ok(())
    }

    pub fn take_pending_alarm_actions(&self) -> crate::Result<Vec<PendingAlarmAction>> {
        Ok(Vec::new())
    }
}
