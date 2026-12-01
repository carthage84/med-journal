use crate::models::{
    AlarmSoundInfo, NativeAlarmSpec, PendingActionsResponse, PendingAlarmAction, PickSoundArgs,
    PickedTextFile, PreviewSoundArgs, SaveFileArgs, SavedDocumentInfo, ShareFileArgs, SnoozeArgs,
    SyncAlarmsArgs, SystemDateFormatInfo,
};
use tauri::{
    AppHandle, Runtime,
    plugin::{PluginApi, PluginHandle},
};

#[cfg(target_os = "android")]
const PLUGIN_IDENTIFIER: &str = "pl.medjournal.alarm";

pub struct MedAlarm<R: Runtime>(PluginHandle<R>);

pub fn init<R: Runtime, C: serde::de::DeserializeOwned>(
    _app: &AppHandle<R>,
    api: PluginApi<R, C>,
) -> crate::Result<MedAlarm<R>> {
    #[cfg(target_os = "android")]
    let handle = api.register_android_plugin(PLUGIN_IDENTIFIER, "MedAlarmPlugin")?;
    #[cfg(not(target_os = "android"))]
    let handle = api.register_ios_plugin(|| unreachable!())?;
    Ok(MedAlarm(handle))
}

impl<R: Runtime> MedAlarm<R> {
    pub fn is_native_supported(&self) -> bool {
        cfg!(target_os = "android")
    }

    pub fn pick_alarm_sound(&self, args: PickSoundArgs) -> crate::Result<Option<AlarmSoundInfo>> {
        self.0
            .run_mobile_plugin("pickAlarmSound", args)
            .map_err(Into::into)
    }

    pub fn preview_alarm_sound(&self, args: PreviewSoundArgs) -> crate::Result<()> {
        self.0
            .run_mobile_plugin::<()>("previewAlarmSound", args)
            .map_err(Into::into)
    }

    pub fn stop_preview_sound(&self) -> crate::Result<()> {
        self.0
            .run_mobile_plugin::<()>("stopPreviewSound", ())
            .map_err(Into::into)
    }

    pub fn sync_native_alarms(&self, alarms: Vec<NativeAlarmSpec>) -> crate::Result<()> {
        self.0
            .run_mobile_plugin::<()>("syncAlarms", SyncAlarmsArgs { alarms })
            .map_err(Into::into)
    }

    pub fn stop_ringing_alarm(&self) -> crate::Result<()> {
        self.0
            .run_mobile_plugin::<()>("stopRingingAlarm", ())
            .map_err(Into::into)
    }

    pub fn snooze_ringing_alarm(&self, minutes: u16) -> crate::Result<()> {
        self.0
            .run_mobile_plugin::<()>("snoozeRingingAlarm", SnoozeArgs { minutes })
            .map_err(Into::into)
    }

    pub fn take_pending_alarm_actions(&self) -> crate::Result<Vec<PendingAlarmAction>> {
        let resp: PendingActionsResponse = self
            .0
            .run_mobile_plugin("takePendingAlarmActions", ())
            .map_err(crate::Error::from)?;
        Ok(resp.actions)
    }

    pub fn share_exported_file(&self, args: ShareFileArgs) -> crate::Result<()> {
        self.0
            .run_mobile_plugin::<()>("shareFile", args)
            .map_err(Into::into)
    }

    pub fn save_exported_file(
        &self,
        args: SaveFileArgs,
    ) -> crate::Result<Option<SavedDocumentInfo>> {
        self.0
            .run_mobile_plugin("saveFile", args)
            .map_err(Into::into)
    }

    pub fn pick_json_file(&self) -> crate::Result<Option<PickedTextFile>> {
        self.0
            .run_mobile_plugin("pickJsonFile", ())
            .map_err(Into::into)
    }

    pub fn get_system_date_format(&self) -> crate::Result<Option<SystemDateFormatInfo>> {
        self.0
            .run_mobile_plugin("getSystemDateFormat", ())
            .map_err(Into::into)
    }
}
