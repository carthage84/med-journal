# Med Journal

An offline-first, privacy-focused health diary for **Android** (with desktop preview) built to track daily **blood pressure** (ESC / ESH / PTNT home monitoring guidelines) and **epileptic seizures** (ILAE-aligned seizure diary).

> Built for a family member after an unexpected diagnosis: mainstream epilepsy apps required accounts and cloud sync, Play Store blood pressure trackers gated PDF reports behind ads or subscriptions, and nothing combined both (plus strict 12h medication alarms) in one strictly offline app.

All health data stays strictly local in an embedded SQLite database on the user's device — no account, no cloud sync, no telemetry, and no network permissions in release builds. The user decides when, what date range, and with whom to share exported reports.

<p align="center">
  <img src="docs/screenshots/home-meds-stopwatch.png" alt="Home screen — daily medication schedule and one-tap seizure stopwatch" width="245" />
  <img src="docs/screenshots/bp-analytics.png" alt="Blood pressure trend chart, ESC/PTNT reading distribution, and history" width="245" />
  <img src="docs/screenshots/seizure-analytics.png" alt="Seizure frequency chart, top triggers, and ILAE history card" width="245" />
</p>

<p align="center">
  <em>Android screenshots using synthetic sample data (<code>John Doe</code>).</em>
</p>

<details>
<summary><strong>Sample vector PDF report for doctors</strong> (55 KB, generated locally in pure Rust with <code>krilla</code>)</summary>
<br />
<p align="center">
  <img src="docs/screenshots/pdf-report-p2.png" alt="Generated PDF report — blood pressure vector trend chart and clinical table" width="390" />
  <img src="docs/screenshots/pdf-report-p3.png" alt="Generated PDF report — ILAE seizure charts, clinical summary, and 21-day sleep/adherence chart" width="390" />
</p>
<p align="center">
  <a href="docs/sample-report.pdf">Open full 4-page vector PDF sample (55 KB)</a>
</p>
</details>

<details>
<summary><strong>More app screenshots</strong> (Dashboard, plain-language ILAE entry, local export, 12h reminders)</summary>
<br />
<p align="center">
  <img src="docs/screenshots/home-dashboard.png" alt="Home dashboard with blood pressure mean and seizure-free streak" width="205" />
  <img src="docs/screenshots/seizure-entry-ilae.png" alt="Plain-language seizure entry mapped to clinical ILAE terminology" width="205" />
  <img src="docs/screenshots/export-local.png" alt="Local PDF, CSV, and JSON export screen" width="205" />
  <img src="docs/screenshots/medication-reminders.png" alt="Flexible medication reminder schedule with automatic every-12h pairing" width="205" />
</p>
</details>

## Medical & Reliability Disclaimer

- **Personal record-keeping tool only:** Med Journal is a personal diary and reporting utility, **not** a certified medical device. It does not diagnose, treat, cure, or prevent any medical condition and is not a substitute for professional medical advice, diagnosis, or emergency care. Always consult a qualified physician regarding treatment changes, medication dosing, or emergencies.
- **Android alarm & notification reliability:** While Med Journal uses Android's highest-priority alarm clock API (`AlarmManager.setAlarmClock`) and `USAGE_ALARM` audio stream, alarm delivery on Android can still be delayed or suppressed by OEM battery optimization, Doze mode, "Force Stop", or device-specific power managers (e.g., Xiaomi/MIUI, Samsung, Huawei, OnePlus). Disable battery optimization for Med Journal in Android settings and keep an independent backup reminder for critical or life-sustaining medication.

## Privacy & Security

- **Zero network permissions in release builds:** `android.permission.INTERNET` is absent from `src/main/AndroidManifest.xml` and only present in `src/debug/AndroidManifest.xml` for Vite live-reload during development.
- **Android cloud backup & device transfer disabled:** `android:allowBackup="false"`, `android:fullBackupContent="false"`, and `android:dataExtractionRules="@xml/data_extraction_rules"` (Android 12+) prevent Android Auto Backup from uploading the local SQLite database to Google Drive or transferring it silently.
- **Scoped file exports:** Android's `FileProvider` is restricted strictly to the app's `exports/` subdirectory (`cache-path` and `files-path` fallback), and the native plugin verifies every share/save path with `canonicalFile` before accessing it — the SQLite database (`med_journal.db`) is never exposed to `FileProvider`. Export filenames are sanitized to `[A-Za-z0-9_-]`.
- **Zero storage permissions:** Exports and backup restores use Android's Storage Access Framework (`ACTION_CREATE_DOCUMENT`, `ACTION_OPEN_DOCUMENT`) and native Share Sheet (`ACTION_SEND`).
- **Restrictive Content Security Policy (CSP):** Configured in `src-tauri/tauri.conf.json` (`default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; script-src 'self'`).

## Key Features

- **Blood Pressure Diary (ESC / PTNT HBPM):**
  - Fast logging of systolic (`SYS`), diastolic (`DIA`), and pulse (`HR`) values.
  - Optional 2-reading series mode (1–2 minutes apart) with automatic mean calculation.
  - Automatic classification using home blood pressure monitoring thresholds (`≥ 135/85 mmHg`).
  - Optional context (arm, posture, relation to medication, arrhythmia indicator, symptom tags, notes) and lightweight SVG trend chart.
- **Seizure Diary (ILAE):**
  - Built-in **one-tap seizure stopwatch** on the home screen (with a 5-minute alert) that feeds exact onset time and duration straight into the entry form.
  - Consciousness state, plain-language seizure features (mapped to clinical ILAE labels in doctor reports), aura symptoms, triggers, post-ictal state & recovery time, injuries, rescue medication, emergency call flag, and reporter (patient / witness).
- **Daily Log, Medications & Flexible Dose Reminders:**
  - Quick daily check-in: medication adherence, sleep duration & quality, stress level (1–5), medication side effects, and optional menstrual cycle phase tracking.
  - Medication & dosage list (with start and dose-change dates) supporting flexible recurrence schedules:
    - **Daily** (including one-tap **every 12h** pairs for anti-seizure therapy),
    - **Specific days of the week** (e.g., Mon & Thu for twice-weekly medications),
    - **Every N days** (e.g., every 2 or 3 days from a chosen start date).
  - True **alarm clock mode** (looping alarm on Android's `USAGE_ALARM` stream via `AlarmManager.setAlarmClock`, lock-screen wake-up activity, snooze, vibration, and Android's native `RingtoneManager` system sound picker — plus a full-screen Web Audio alarm overlay in desktop preview) and exact-timestamp dose intake logging (`taken` / `skipped`).
- **User-Controlled Exports & Backups:**
  - **PDF report** generated locally in pure Rust (`krilla` + embedded DejaVu Sans with full Unicode/diacritics support) featuring crisp vector charts (BP/pulse trend, category distribution, monthly seizure frequency, top triggers, medication adherence, and sleep duration) alongside detailed tables for medical consultations.
  - **CSV** exports (UTF-8 BOM) for blood pressure, seizures, daily logs, and medication dose intakes.
  - **JSON** full lossless backup with transactional import/restore (idempotent upsert, no duplicates).
  - **Native Android file handling:** Save directly to Downloads / Files via Android's **SAF Save-As** dialog, send via the native **Share Sheet**, and restore backups via the native **JSON file picker** — without requiring storage permissions.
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
│   └── tauri-plugin-med-alarm/   # Custom Tauri v2 plugin: Android AlarmManager, RingtoneManager & SAF/Share
├── src-tauri/                    # Tauri v2 (2.12.x) shell, AppState, IPC commands & Android project (gen/android)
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

- **Rust** `1.92+` (edition 2024)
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

> **Explore with synthetic sample data:** Go to **More → Export → Restore backup (JSON) → Choose JSON backup file…** and load [`docs/demo/john-doe-sample.json`](docs/demo/john-doe-sample.json) to populate 30 days of synthetic readings, seizure records, medications, and daily logs.

### Tests & Quality Checks

```bash
# Formatting check
cargo fmt --all -- --check

# Rust linter (zero warnings)
cargo clippy --workspace --all-targets -- -D warnings

# Unit & integration tests (in-memory SQLite, i18n key parity, recurrence, CSV, JSON import, PDF)
cargo test --workspace

# Svelte / TypeScript type check and production UI bundle
cd ui
npm run check
npm run build
```

## Building for Android (`.apk` / `.aab`)

The Android Gradle project is already configured in `src-tauri/gen/android` (including offline release manifest separation, adaptive icon, backup exclusion rules, and scoped `FileProvider`).

1. **Install the Android toolchain** (via Android Studio or `sdkmanager`):
   - **JDK 17+** (e.g., Android Studio's bundled JBR) — set `JAVA_HOME`
   - **Android SDK** (Platform-Tools, Build-Tools, Android API 36/37) — set `ANDROID_HOME`
   - **Android NDK** (27+) — set `NDK_HOME`

2. **Add Rust Android targets:**

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
```

3. **Run or build:**

```bash
# Run on a USB-connected Android device or emulator (debug manifest enables dev-server live reload)
cargo tauri android dev

# Build a universal release APK (all 4 ABIs, zero INTERNET permission)
cargo tauri android build --apk

# Or build a smaller ARM64-only release APK for modern phones
cargo tauri android build --apk --target aarch64
```

4. **Optional release signing:** To sign release APKs locally (so Android Play Protect accepts installation cleanly), generate your own PKCS12 keystore (`upload-keystore.jks`) and create `src-tauri/gen/android/keystore.properties` (both are gitignored and must never be committed):

```properties
password=<keystore-password>
keyAlias=upload
storeFile=../upload-keystore.jks
```

## License

Med Journal is licensed under the [MIT License](LICENSE).

**Third-party font notice:** Embedded PDF typography uses **DejaVu Sans** via the [`dejavu`](https://crates.io/crates/dejavu) crate, distributed under the permissive [DejaVu / Bitstream Vera / Arev Fonts License](https://dejavu-fonts.github.io/License.html).
