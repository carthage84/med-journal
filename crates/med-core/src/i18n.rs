use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::LazyLock;

const EN_JSON: &str = include_str!("../locales/en.json");
const PL_JSON: &str = include_str!("../locales/pl.json");

static EN_CATALOG: LazyLock<HashMap<String, String>> =
    LazyLock::new(|| serde_json::from_str(EN_JSON).expect("valid embedded en.json catalog"));
static PL_CATALOG: LazyLock<HashMap<String, String>> =
    LazyLock::new(|| serde_json::from_str(PL_JSON).expect("valid embedded pl.json catalog"));

/// Supported concrete locales for domain errors and exported documents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Locale {
    #[default]
    En,
    Pl,
}

impl Locale {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Pl => "pl",
        }
    }

    /// Parse a BCP-47 tag or language code (e.g. `"pl-PL"`, `"pl"`, `"en-US"`).
    pub fn from_code(code: &str) -> Self {
        let lower = code.trim().to_ascii_lowercase();
        if lower == "pl" || lower.starts_with("pl-") || lower.starts_with("pl_") {
            Self::Pl
        } else {
            Self::En
        }
    }
}

/// Look up a translation key in the selected locale, falling back to English, then to the key itself.
pub fn t(locale: Locale, key: &str) -> String {
    let primary = match locale {
        Locale::En => &*EN_CATALOG,
        Locale::Pl => &*PL_CATALOG,
    };
    if let Some(val) = primary.get(key) {
        return val.clone();
    }
    if let Some(val) = EN_CATALOG.get(key) {
        return val.clone();
    }
    key.to_string()
}

/// Look up a translation key and replace `{name}` placeholders with provided values.
pub fn tf(locale: Locale, key: &str, vars: &[(&str, &str)]) -> String {
    let mut out = t(locale, key);
    for (name, val) in vars {
        out = out.replace(&format!("{{{name}}}"), val);
    }
    out
}

/// Translate a stored clinical preset tag (e.g. `"bp.headache"` or `"trigger.sleep_deprivation"`).
/// Legacy free-text tags that don't match a known catalog key are returned unchanged.
pub fn translate_tag(locale: Locale, namespace: &str, value: &str) -> String {
    let full_key = format!("tag.{namespace}.{value}");
    let primary = match locale {
        Locale::En => &*EN_CATALOG,
        Locale::Pl => &*PL_CATALOG,
    };
    if let Some(val) = primary.get(&full_key) {
        return val.clone();
    }
    if let Some(val) = EN_CATALOG.get(&full_key) {
        return val.clone();
    }
    value.to_string()
}

pub fn format_duration(locale: Locale, secs: u32) -> String {
    let m = secs / 60;
    let s = secs % 60;
    if m > 0 {
        tf(
            locale,
            "duration.min_sec",
            &[("m", &m.to_string()), ("s", &format!("{s:02}"))],
        )
    } else {
        tf(locale, "duration.sec", &[("s", &s.to_string())])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogs_have_identical_keys() {
        let mut en_keys: Vec<&String> = EN_CATALOG.keys().collect();
        let mut pl_keys: Vec<&String> = PL_CATALOG.keys().collect();
        en_keys.sort();
        pl_keys.sort();
        assert_eq!(
            en_keys, pl_keys,
            "en.json and pl.json keys must stay in sync"
        );
    }

    #[test]
    fn resolves_locales_and_tags() {
        assert_eq!(Locale::from_code("pl-PL"), Locale::Pl);
        assert_eq!(Locale::from_code("en-GB"), Locale::En);
        assert_eq!(translate_tag(Locale::Pl, "bp", "headache"), "ból głowy");
        assert_eq!(translate_tag(Locale::En, "bp", "headache"), "headache");
        assert_eq!(
            translate_tag(Locale::En, "bp", "custom note"),
            "custom note"
        );
    }
}
