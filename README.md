# Med Journal

Lokalna (100% offline) aplikacja na **Androida** oraz podgląd desktopowy do codziennego monitorowania **ciśnienia tętniczego** (wg wytycznych PTNT / ESC HBPM) oraz prowadzenia **dzienniczka napadów padaczkowych** (wg standardów ILAE).

Wszystkie dane są zapisywane wyłącznie lokalnie w bazie SQLite na urządzeniu użytkownika — aplikacja nie wymaga konta, chmury ani dostępu do internetu. Użytkownik sam decyduje, jaki zakres danych wyeksportuje i komu go przekaże (PDF dla lekarza, CSV do arkuszy, JSON jako pełna kopia zapasowa z możliwością przywrócenia).

## Struktura projektu

- [`crates/med-core`](crates/med-core) — niezależna od UI biblioteka domenowa w Ruście (`edition 2024`):
  - `models/` — modele ciśnienia tętniczego (z serią 2 pomiarów), napadów padaczkowych (ILAE), dziennika codziennego (leki, sen, stres, skutki uboczne, opcjonalna faza cyklu), listy leków, ustawień i statystyk.
  - `classification.rs` — klasyfikacja ciśnienia wg PTNT / ESC (z progiem domowym HBPM `≥ 135/85 mmHg`).
  - `storage/` — lokalna baza SQLite (`rusqlite` z wbudowanym SQLite), wersjonowane migracje i repozytoria CRUD.
  - `export/` — czysty generator raportów **PDF** (`krilla` + osadzony font DejaVu Sans z pełnym zestawem polskich znaków), eksport **CSV** (z UTF-8 BOM pod Excela) oraz eksport/import transakcyjny **JSON**.
- [`src-tauri`](src-tauri) — aplikacja Tauri v2 (`2.12.x`) z komendami IPC, stanem bazy SQLite i minimalnymi uprawnieniami offline.
- [`ui`](ui) — lekki interfejs mobile-first w **Svelte 5 + TypeScript + czystym CSS** (motyw systemowy / jasny / ciemny, wbudowany stoper napadu 1 kliknięciem, wykres trendu SVG).

## Wymagania i uruchomienie (podgląd desktopowy / Windows)

Wymagane narzędzia:
- **Rust** `1.92+` (projekt zweryfikowany na `1.100.0`)
- **Node.js** `20+` oraz `npm`
- **Tauri CLI v2**: `cargo install tauri-cli --version "^2"`

### Instalacja zależności UI i uruchomienie

```powershell
# 1. Zależności frontendu
cd ui
npm install
cd ..

# 2. Uruchomienie aplikacji w oknie o proporcjach telefonu (420x840)
cargo tauri dev
```

### Testy i weryfikacja jakości

```powershell
# Testy jednostkowe i integracyjne (SQLite in-memory, CSV, JSON import, PDF)
cargo test --workspace

# Linter Rust (zero ostrzeżeń)
cargo clippy --workspace --all-targets -- -D warnings

# Kontrola typów Svelte / TypeScript i build produkcyjny UI
cd ui
npm run check
npm run build
```

## Budowanie na Androida (`.apk` / `.aab`)

Aby zbudować paczkę na telefon z systemem Android:

1. **Zainstaluj środowisko Android** (najprościej przez Android Studio lub `sdkmanager`):
   - **JDK 17** lub **JDK 21** (ustaw `JAVA_HOME`, np. `C:\Program Files\Android\Android Studio\jbr`)
   - **Android SDK** (API 34/35 + Platform-Tools + Build-Tools) — ustaw `ANDROID_HOME` (np. `%LOCALAPPDATA%\Android\Sdk`)
   - **Android NDK** (wersja 26/27) — ustaw `NDK_HOME` (np. `%ANDROID_HOME%\ndk\<wersja>`)

2. **Dodaj targety Androida w `rustup`:**

```powershell
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
```

3. **Zainicjalizuj projekt Androida i zbuduj paczkę:**

```powershell
# Jednorazowa inicjalizacja projektu Gradle w src-tauri/gen/android
cargo tauri android init

# Uruchomienie na podłączonym telefonie (z włączonym debugowaniem USB) lub emulatorze
cargo tauri android dev

# Zbudowanie pliku .apk (release)
cargo tauri android build --apk
```

> **Prywatność na Androidzie:** aplikacja nie wymaga uprawnienia `android.permission.INTERNET`. Jeśli po `cargo tauri android init` w wygenerowanym pliku `src-tauri/gen/android/app/src/main/AndroidManifest.xml` pojawi się domyślny wpis `INTERNET`, możesz go bezpiecznie usunąć w buildzie release (w `dev` jest używany wyłącznie do połączenia z serwerem Vite).
