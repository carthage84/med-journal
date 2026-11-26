use med_core::Database;
use std::path::PathBuf;
use std::sync::Mutex;

pub struct AppState {
    db: Mutex<Database>,
    exports_dir: PathBuf,
}

impl AppState {
    pub fn new(db_path: PathBuf, exports_dir: PathBuf) -> Result<Self, String> {
        let db = Database::open(&db_path).map_err(|e| format!("Nie można otworzyć bazy danych: {e}"))?;
        std::fs::create_dir_all(&exports_dir)
            .map_err(|e| format!("Nie można utworzyć katalogu eksportu: {e}"))?;
        Ok(Self {
            db: Mutex::new(db),
            exports_dir,
        })
    }

    pub fn with_db<F, T>(&self, f: F) -> Result<T, String>
    where
        F: FnOnce(&mut Database) -> med_core::CoreResult<T>,
    {
        let mut guard = self
            .db
            .lock()
            .map_err(|_| "Błąd synchronizacji dostępu do bazy danych.".to_string())?;
        f(&mut guard).map_err(|e| e.to_string())
    }

    pub fn default_export_path(&self, filename: &str) -> PathBuf {
        self.exports_dir.join(filename)
    }
}
