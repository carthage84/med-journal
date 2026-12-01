const COMMANDS: &[&str] = &[
    "is_native_alarm_supported",
    "pick_alarm_sound",
    "preview_alarm_sound",
    "stop_preview_sound",
    "sync_native_alarms",
    "stop_ringing_alarm",
    "snooze_ringing_alarm",
    "take_pending_alarm_actions",
    "share_exported_file",
    "save_exported_file",
    "pick_json_file",
    "get_system_date_format",
];

fn main() {
    tauri_plugin::Builder::new(COMMANDS)
        .android_path("android")
        .build();
}
