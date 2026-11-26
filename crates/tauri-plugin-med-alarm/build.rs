const COMMANDS: &[&str] = &[
    "is_native_alarm_supported",
    "pick_alarm_sound",
    "preview_alarm_sound",
    "stop_preview_sound",
    "sync_native_alarms",
    "stop_ringing_alarm",
    "snooze_ringing_alarm",
    "take_pending_alarm_actions",
];

fn main() {
    tauri_plugin::Builder::new(COMMANDS)
        .android_path("android")
        .build();
}
