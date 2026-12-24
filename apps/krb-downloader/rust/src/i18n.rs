//! Uni-directional string catalogs for Nepali, English and Hindi.
//!
//! The catalogs in `rust/locales/{en,ne,hi}.json` start from the Python
//! edition's JSON locales (60 keys each) and extend them with keys for the
//! Rust-only screens (media tools, speed graph, credentials, updates,
//! schedule help, and more). A unit test enforces that all three languages
//! carry exactly the same key set so a missing translation can never ship
//! silently; lookups fall back to English and finally to the key itself.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::settings::UiLanguage;

const EN_JSON: &str = include_str!("../locales/en.json");
const NE_JSON: &str = include_str!("../locales/ne.json");
const HI_JSON: &str = include_str!("../locales/hi.json");

type Catalog = HashMap<&'static str, &'static str>;

fn parse_catalog(source: &'static str) -> Catalog {
    match serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(source) {
        Ok(map) => map
            .keys()
            .filter_map(|key| {
                let static_key: &'static str = Box::leak(key.clone().into_boxed_str());
                let static_value: &'static str =
                    Box::leak(map[key].as_str().unwrap_or_default().into_owned().into_boxed_str());
                Some((static_key, static_value))
            })
            .collect(),
        Err(_) => HashMap::new(),
    }
}

fn catalog(language: UiLanguage) -> &'static Catalog {
    static EN: OnceLock<Catalog> = OnceLock::new();
    static NE: OnceLock<Catalog> = OnceLock::new();
    static HI: OnceLock<Catalog> = OnceLock::new();
    match language {
        UiLanguage::English => EN.get_or_init(|| parse_catalog(EN_JSON)),
        UiLanguage::Nepali => NE.get_or_init(|| parse_catalog(NE_JSON)),
        UiLanguage::Hindi => HI.get_or_init(|| parse_catalog(HI_JSON)),
    }
}

/// Translate `key` for `language`, falling back to English and then to the
/// key itself so the UI never shows an empty label.
pub fn tr(language: UiLanguage, key: &str) -> &'static str {
    if let Some(value) = catalog(language).get(key) {
        return value;
    }
    if language != UiLanguage::English
        && let Some(value) = catalog(UiLanguage::English).get(key)
    {
        return value;
    }
    Box::leak(key.to_owned().into_boxed_str())
}

/// Whether `key` exists in the catalog for `language`.
pub fn has_key(language: UiLanguage, key: &str) -> bool {
    catalog(language).contains_key(key)
}

/// Number of translated keys for a language (used by diagnostics/tests).
pub fn key_count(language: UiLanguage) -> usize {
    catalog(language).len()
}

/// All keys available in `language`.
pub fn keys(language: UiLanguage) -> Vec<&'static str> {
    catalog(language).keys().copied().collect()
}

/// Small convenience wrapper carried by GUI code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Translator {
    pub language: UiLanguage,
}

impl Translator {
    pub const fn new(language: UiLanguage) -> Self {
        Self { language }
    }

    pub fn t(&self, key: &str) -> &'static str {
        tr(self.language, key)
    }

    pub fn set_language(&mut self, language: UiLanguage) {
        self.language = language;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_languages_share_the_same_key_set() {
        let en: std::collections::HashSet<_> = keys(UiLanguage::English).into_iter().collect();
        let ne: std::collections::HashSet<_> = keys(UiLanguage::Nepali).into_iter().collect();
        let hi: std::collections::HashSet<_> = keys(UiLanguage::Hindi).into_iter().collect();
        assert!(!en.is_empty(), "English catalog must not be empty");
        assert_eq!(en, ne, "Nepali catalog keys must match English");
        assert_eq!(en, hi, "Hindi catalog keys must match English");
        // The Python edition ships 60 keys; Rust must keep at least those.
        assert!(en.len() >= 60);
    }

    #[test]
    fn python_parity_keys_are_present_in_all_languages() {
        for key in [
            "clipboard_monitor",
            "clipboard_prompt",
            "browser_handoff",
            "settings_schedule_start",
            "settings_schedule_stop",
            "settings_schedule_help",
            "invalid_schedule",
            "speed",
            "eta",
            "history_not_saved",
            "welcome_title",
            "about",
        ] {
            for language in [UiLanguage::English, UiLanguage::Nepali, UiLanguage::Hindi] {
                assert!(has_key(language, key), "missing {key} for {language:?}");
                assert!(
                    !tr(language, key).is_empty(),
                    "empty translation for {key} in {language:?}"
                );
            }
        }
    }

    #[test]
    fn nepali_is_the_default_and_translations_reduce() {
        assert_eq!(Translator::default().language, UiLanguage::Nepali);
        assert_eq!(tr(UiLanguage::English, "speed"), "Speed");
        assert_ne!(tr(UiLanguage::Nepali, "speed"), "Speed");
        assert_ne!(tr(UiLanguage::Hindi, "speed"), "Speed");
    }

    #[test]
    fn unknown_keys_fall_back_to_the_key_itself() {
        assert_eq!(tr(UiLanguage::Nepali, "no_such_key"), "no_such_key");
        assert_eq!(tr(UiLanguage::English, "no_such_key"), "no_such_key");
    }

    #[test]
    fn rust_extension_keys_exist_everywhere() {
        for key in [
            "media_tools",
            "speed_graph",
            "settings_segments",
            "settings_notifications",
            "credentials_title",
            "update_available",
            "mirrors_hint",
        ] {
            assert!(has_key(UiLanguage::English, key));
            assert!(has_key(UiLanguage::Nepali, key));
            assert!(has_key(UiLanguage::Hindi, key));
        }
        assert!(key_count(UiLanguage::Nepali) >= 92);
    }
}
