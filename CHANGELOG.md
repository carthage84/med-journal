# Changelog

All notable changes to **Med Journal** are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-06

### Added
- **Offline-first local storage:** Embedded SQLite database (`rusqlite`) with zero network permissions in Android release builds (`INTERNET` restricted to debug builds only).
- **Blood pressure diary (ESC / PTNT HBPM):** Fast SYS/DIA/pulse entry, optional 2-reading series averaging, automatic home threshold classification (`≥ 135/85 mmHg`), symptom tags, context fields, and interactive SVG trend/distribution charts.
- **Seizure diary (ILAE):** One-tap seizure stopwatch (with 5-minute safety alert), plain-language symptom selection mapped to clinical ILAE labels in doctor reports, aura/triggers/post-ictal tracking, witness reporting, and monthly frequency/trigger charts.
- **Daily log & medications:** Sleep, stress, side effects, optional cycle tracking, active/stopped medication list, and flexible dose schedules (**Daily** including automatic 12h pairs, **Specific weekdays**, and **Every N days** from an anchor date).
- **Native Android alarm clock & notifications:** Custom Tauri v2 plugin (`tauri-plugin-med-alarm`) using `AlarmManager.setAlarmClock`, full-screen lock-screen wake-up activity, `USAGE_ALARM` playback, snooze, vibration, and native system alarm sound picker (`RingtoneManager`).
- **Local doctor reports & backups:** Pure-Rust vector PDF report (`krilla` + embedded DejaVu Sans with vector charts and tables), UTF-8 BOM CSV exports (4 datasets), and lossless transactional JSON backup/restore via Android Storage Access Framework (SAF Save-As, Share Sheet, and JSON picker — zero storage permissions).
- **Android privacy hardening:** Disabled Android Auto Backup & device transfer (`allowBackup="false"`, `fullBackupContent="false"`, `dataExtractionRules`), scoped `FileProvider` strictly to `exports/` with `canonicalFile` validation, and sanitized export filenames.
- **Internationalization & OS regional formatting:** Full English & Polish UI and exports, native OS date/time format detection (Android `DateFormat` / Windows `GetLocaleInfoEx`), and custom cross-platform `DateTimePicker` calendar dialog.

### Fixed
- **Android / Xiaomi HyperOS alarm silencing:** Unconditionally stop `Ringtone` and `MediaPlayer` handles instead of gating on `Ringtone.isPlaying`, disable redundant API 28+ `isPlaying` polling, immediately stop `MedAlarmService`, and guard against async start/stop race conditions.
