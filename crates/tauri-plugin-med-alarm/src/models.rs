use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlarmSoundInfo {
    pub uri: String,
    pub title: String,
    pub is_system: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PickSoundArgs {
    pub current_uri: Option<String>,
    pub picker_title: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewSoundArgs {
    pub sound_uri: Option<String>,
    #[serde(default)]
    pub looping: bool,
    #[serde(default)]
    pub vibrate: bool,
}

fn default_frequency() -> String {
    "daily".to_string()
}

fn default_interval_days() -> u16 {
    2
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeAlarmSpec {
    pub id: i32,
    pub medication_id: String,
    pub medication_name: String,
    pub dosage: String,
    pub scheduled_time: String,
    pub hour: u8,
    pub minute: u8,
    #[serde(default = "default_frequency")]
    pub frequency: String,
    #[serde(default)]
    pub weekdays: Vec<u8>,
    #[serde(default = "default_interval_days")]
    pub interval_days: u16,
    #[serde(default)]
    pub start_date: String,
    pub sound_uri: String,
    pub vibrate: bool,
    pub snooze_minutes: u16,
    pub label_title: String,
    pub label_take: String,
    pub label_snooze: String,
    pub label_dismiss: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncAlarmsArgs {
    pub alarms: Vec<NativeAlarmSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SnoozeArgs {
    pub minutes: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingAlarmAction {
    pub medication_id: String,
    pub scheduled_date: String,
    pub scheduled_time: String,
    pub status: String,
    pub acted_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingActionsResponse {
    pub actions: Vec<PendingAlarmAction>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShareFileArgs {
    pub file_path: String,
    pub mime_type: String,
    pub title: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveFileArgs {
    pub source_path: String,
    pub filename: String,
    pub mime_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedDocumentInfo {
    pub uri: String,
    pub display_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PickedTextFile {
    pub display_name: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemDateFormatInfo {
    pub locale_tag: String,
    pub date_pattern: String,
    pub date_order: String,
    pub date_separator: String,
    pub is_24_hour: bool,
    pub first_day_of_week: u8,
}
