use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("Błąd walidacji: {0}")]
    Validation(String),

    #[error("Nie znaleziono rekordu: {0}")]
    NotFound(String),

    #[error("Błąd bazy danych: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("Błąd serializacji JSON: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Błąd eksportu CSV: {0}")]
    Csv(#[from] csv::Error),

    #[error("Błąd eksportu: {0}")]
    Export(String),

    #[error("Błąd operacji plikowej: {0}")]
    Io(#[from] std::io::Error),
}

pub type CoreResult<T> = Result<T, CoreError>;
