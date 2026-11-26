use crate::i18n::{Locale, tf};
use thiserror::Error;

/// A localizable message consisting of a translation key and optional placeholder values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalizableMessage {
    pub key: &'static str,
    pub params: Vec<(&'static str, String)>,
}

impl LocalizableMessage {
    pub fn key(key: &'static str) -> Self {
        Self {
            key,
            params: Vec::new(),
        }
    }

    pub fn with_params(key: &'static str, params: Vec<(&'static str, String)>) -> Self {
        Self { key, params }
    }

    pub fn render(&self, locale: Locale) -> String {
        let resolved: Vec<(&str, String)> = self
            .params
            .iter()
            .map(|(k, v)| {
                let val = if let Some(key) = v.strip_prefix("@key:") {
                    crate::i18n::t(locale, key)
                } else {
                    v.clone()
                };
                (*k, val)
            })
            .collect();
        let refs: Vec<(&str, &str)> = resolved
            .iter()
            .map(|(k, v)| (*k, v.as_str()))
            .collect();
        tf(locale, self.key, &refs)
    }
}

impl std::fmt::Display for LocalizableMessage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.render(Locale::En))
    }
}

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("Validation error: {0}")]
    Validation(LocalizableMessage),

    #[error("Record not found: {0}")]
    NotFound(LocalizableMessage),

    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("JSON serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("CSV export error: {0}")]
    Csv(#[from] csv::Error),

    #[error("Export error: {0}")]
    Export(LocalizableMessage),

    #[error("File I/O error: {0}")]
    Io(#[from] std::io::Error),
}

impl CoreError {
    pub fn validation(key: &'static str) -> Self {
        Self::Validation(LocalizableMessage::key(key))
    }

    pub fn validation_params(key: &'static str, params: Vec<(&'static str, String)>) -> Self {
        Self::Validation(LocalizableMessage::with_params(key, params))
    }

    pub fn not_found(key: &'static str, id: &str) -> Self {
        Self::NotFound(LocalizableMessage::with_params(
            key,
            vec![("id", id.to_string())],
        ))
    }

    pub fn export(key: &'static str) -> Self {
        Self::Export(LocalizableMessage::key(key))
    }

    pub fn export_msg(key: &'static str, msg: impl Into<String>) -> Self {
        Self::Export(LocalizableMessage::with_params(
            key,
            vec![("msg", msg.into())],
        ))
    }

    /// Format this error in the requested locale using the embedded translation catalog.
    pub fn localize(&self, locale: Locale) -> String {
        match self {
            Self::Validation(m) => {
                let rendered = m.render(locale);
                tf(locale, "err.prefix.validation", &[("msg", &rendered)])
            }
            Self::NotFound(m) => {
                let rendered = m.render(locale);
                tf(locale, "err.prefix.not_found", &[("msg", &rendered)])
            }
            Self::Database(e) => {
                let msg = e.to_string();
                tf(locale, "err.prefix.database", &[("msg", &msg)])
            }
            Self::Serialization(e) => {
                let msg = e.to_string();
                tf(locale, "err.prefix.serialization", &[("msg", &msg)])
            }
            Self::Csv(e) => {
                let msg = e.to_string();
                tf(locale, "err.prefix.csv", &[("msg", &msg)])
            }
            Self::Export(m) => {
                let rendered = m.render(locale);
                tf(locale, "err.prefix.export", &[("msg", &rendered)])
            }
            Self::Io(e) => {
                let msg = e.to_string();
                tf(locale, "err.prefix.io", &[("msg", &msg)])
            }
        }
    }
}

pub type CoreResult<T> = Result<T, CoreError>;
