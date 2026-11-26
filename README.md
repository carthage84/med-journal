# Med Journal

An offline-first, privacy-focused health diary for **Android** (with desktop preview) built to track daily **blood pressure** (ESC / ESH / PTNT home monitoring guidelines) and **epileptic seizures** (ILAE-aligned seizure diary).

All health data stays strictly local in an embedded SQLite database on the user's device — no account, no cloud sync, no telemetry, and no network permissions required. The user decides when, what date range, and with whom to share exported reports.

## Key Features

- **Blood Pressure Diary (ESC / PTNT HBPM):**
  - Fast logging of systolic (`SYS`), diastolic (`DIA`), and pulse (`HR`) values.
  - Optional 2-reading series mode (1–2 minutes apart) with automatic mean calculation.
  - Automatic classification using home blood pressure monitoring thresholds (`≥ 135/85 mmHg`).
  - Optional context (arm, posture, relation to medication, arrhythmia indicator, symptom tags, notes) and lightweight SVG trend chart.
- **Seizure Diary (ILAE):**
  - Built-in **one-tap seizure stopwatch** on the home screen (with a 5-minute alert) that feeds exact onset time and duration straight into the entry form.
  - Consciousness state, seizure features/types, aura symptoms, triggers, post-ictal state & recovery time, injuries, rescue medication, emergency call flag, and reporter (patient / witness).
- **Daily Log, Medications & 12h Dose Reminders:**
  - Quick daily check-in: medication adherence, sleep duration & quality, stress level (1–5), medication side effects, and optional menstrual cycle phase tracking.
  - Medication & dosage list (with start and dose-change dates) plus configurable daily reminders (including one-tap **every 12h** pairs for anti-seizure therapy), true **alarm clock mode** (looping alarm on Android's `USAGE_ALARM` stream via `AlarmManager.setAlarmClock`, lock-screen wake-up activity, snooze, vibration, and Android's native `RingtoneManager` system sound picker — plus a full-screen Web Audio alarm overlay in desktop preview), and exact-timestamp dose intake logging (`taken` / `skipped`).
- **User-Controlled Exports & Backups:**
  - **PDF report** generated locally in pure Rust (`krilla` + embedded DejaVu Sans with full Unicode/diacritics support) featuring crisp vector charts (BP/pulse trend, category distribution, monthly seizure frequency, top triggers, medication adherence, and sleep duration) alongside detailed tables for medical consultations.
  - **CSV** exports (UTF-8 BOM) for blood pressure, seizures, and daily logs.
  - **JSON** full lossless backup with transactional import/restore (idempotent upsert, no duplicates).
- **Fast, Accessible Mobile-First UI:**
  - Light / Dark / System color scheme without flash on startup.
  - Multi-language support (**English** and **Polish** included, following OS language by default or selectable in Settings).

## Architecture

```text
med-journal/
├── crates/
│   ├── med-core/                 # Pure Rust (edition 2024) domain, SQLite, i18n & exporters
│   │   ├── locales/              # Embedded backend translation catalogs (en.json, pl.json)
│   │   └── src/
│   │       ├── models/           # Blood pressure, seizures, daily log, medications, settings, stats
│   │       ├── classification.rs # ESC / PTNT HBPM classification rules
│   │       ├── i18n.rs           # Locale resolution, translation lookup & tag translation
│   │       ├── storage/          # rusqlite (bundled SQLite), migrations & repositories
│   │       └── export/           # Pure-Rust vector PDF, CSV & JSON backup/import
│   └── tauri-plugin-med-alarm/   # Custom Tauri v2 plugin: Android AlarmManager + RingtoneManager picker
├── src-tauri/                    # Tauri v2 (2.12.x) shell, AppState & IPC commands
└── ui/                           # Lightweight Svelte 5 + TypeScript + vanilla CSS frontend
    └── src/lib/i18n/             # Reactive Svelte 5 i18n store & JSON catalogs (en.json, pl.json)
```

## Internationalization (Adding a New Language)

Translations are kept in flat JSON catalogs in two places:
1. **Core / Exports / Validation Errors:** `crates/med-core/locales/<lang>.json` (register the new `Locale` variant in `crates/med-core/src/i18n.rs` and `crates/med-core/src/models/settings.rs`).
2. **Frontend UI:** `ui/src/lib/i18n/locales/<lang>.json` (register it in `ui/src/lib/i18n/index.svelte.ts` and `ui/src/lib/components/ExportSettingsView.svelte`).

Built-in clinical tags (symptoms, triggers, seizure features, side effects) are stored as canonical keys in SQLite so switching the language immediately translates existing records in both the UI and exported PDF/CSV reports.

## Local Development (Desktop Preview)

### Prerequisites

- **Rust** `1.92+` (verified on `1.100.0`)
- **Node.js** `20+` and `npm`
- **Tauri CLI v2:** `cargo install tauri-cli --version "^2"`

### Run

```bash
# 1. Install frontend dependencies
cd ui
npm install
cd ..

# 2. Launch the app in a phone-sized preview window (420x840)
cargo tauri dev
```

### Tests & Quality Checks

```bash
# Unit & integration tests (in-memory SQLite, i18n key parity, CSV, JSON import, PDF)
cargo test --workspace

# Rust linter (zero warnings)
cargo clippy --workspace --all-targets -- -D warnings

# Svelte / TypeScript type check and production UI bundle
cd ui
npm run check
npm run build
```

## Building for Android (`.apk` / `.aab`)

1. **Install the Android toolchain** (via Android Studio or `sdkmanager`):
   - **JDK 17** or **JDK 21** — set `JAVA_HOME` (e.g. `C:\Program Files\Android\Android Studio\jbr`)
   - **Android SDK** (API 34/35, Platform-Tools, Build-Tools) — set `ANDROID_HOME`
   - **Android NDK** (26/27) — set `NDK_HOME`

2. **Add Rust Android targets:**

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
```

3. **Initialize Gradle project and build:**

```bash
# One-time Android project setup in src-tauri/gen/android
cargo tauri android init

# Run on a USB-connected Android device or emulator
cargo tauri android dev

# Build a release APK
cargo tauri android build --apk
```

> **Offline privacy note:** Med Journal does not require `android.permission.INTERNET`. If `cargo tauri android init` adds `INTERNET` to the generated `AndroidManifest.xml` for development live-reload, you can safely remove it for release builds.

## License

MIT
