use med_core::i18n::{Locale, t, tf};
use med_core::Database;
use std::path::PathBuf;
use std::sync::Mutex;

pub struct AppState {
    db: Mutex<Database>,
    locale: Mutex<Locale>,
    exports_dir: PathBuf,
}

impl AppState {
    pub fn new(db_path: PathBuf, exports_dir: PathBuf) -> Result<Self, String> {
        let db = Database::open(&db_path).map_err(|e| {
            let msg = e.to_string();
            tf(Locale::En, "err.state.db_open", &[("msg", &msg)])
        })?;
        std::fs::create_dir_all(&exports_dir).map_err(|e| {
            let msg = e.to_string();
            tf(Locale::En, "err.state.export_dir", &[("msg", &msg)])
        })?;
        let initial_locale = db
            .get_settings()
            .map(|s| s.language.resolve(None))
            .unwrap_or(Locale::En);

        Ok(Self {
            db: Mutex::new(db),
            locale: Mutex::new(initial_locale),
            exports_dir,
        })
    }

    pub fn active_locale(&self) -> Locale {
        self.locale.lock().map(|g| *g).unwrap_or(Locale::En)
    }

    pub fn set_locale(&self, locale: Locale) {
        if let Ok(mut guard) = self.locale.lock() {
            *guard = locale;
        }
    }

    pub fn with_db<F, T>(&self, f: F) -> Result<T, String>
    where
        F: FnOnce(&mut Database) -> med_core::CoreResult<T>,
    {
        let locale = self.active_locale();
        let mut guard = self
            .db
            .lock()
            .map_err(|_| t(locale, "err.state.db_lock"))?;
        f(&mut guard).map_err(|e| e.localize(locale))
    }

    pub fn default_export_path(&self, filename: &str) -> PathBuf {
        self.exports_dir.join(filename)
    }
}
