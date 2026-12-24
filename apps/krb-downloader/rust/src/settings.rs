//! Typed, validated application settings persisted through SQLite.

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};

use crate::storage::Storage;

const SETTINGS_KEY: &str = "app.preferences";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum UiTheme {
    Light,
    Dark,
    #[default]
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum UiLanguage {
    /// Nepali-first, like the Python edition's default `language: "ne"`.
    #[default]
    Nepali,
    English,
    Hindi,
}

impl UiLanguage {
    pub fn code(self) -> &'static str {
        match self {
            Self::Nepali => "ne",
            Self::English => "en",
            Self::Hindi => "hi",
        }
    }

    pub fn from_code(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "en" | "english" => Self::English,
            "hi" | "hindi" => Self::Hindi,
            _ => Self::Nepali,
        }
    }
}

/// What to do when the destination file already exists. Mirrors the Python
/// CLI's `--conflict` choices (`rename` was its default).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ConflictPolicy {
    #[default]
    Rename,
    Overwrite,
    Skip,
}

impl ConflictPolicy {
    pub fn code(self) -> &'static str {
        match self {
            Self::Rename => "rename",
            Self::Overwrite => "overwrite",
            Self::Skip => "skip",
        }
    }

    pub fn from_code(value: &str) -> Result<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "rename" => Ok(Self::Rename),
            "overwrite" => Ok(Self::Overwrite),
            "skip" => Ok(Self::Skip),
            other => bail!("Unknown conflict policy: {other}"),
        }
    }
}

fn default_segments() -> u8 {
    8
}

/// User preferences shared by the CLI and desktop front ends.
///
/// Bandwidth values are expressed in bytes per second; `None` means
/// unlimited. New fields are covered by `#[serde(default)]` at the field
/// level so settings saved by older alphas keep loading with sane defaults.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default)]
    pub theme: UiTheme,
    #[serde(default)]
    pub language: UiLanguage,
    #[serde(default = "default_concurrency")]
    pub max_concurrent_downloads: u8,
    #[serde(default = "default_retries")]
    pub retry_attempts: u8,
    /// Aggregate cap shared by all workers; `None` = unlimited.
    #[serde(default)]
    pub max_bandwidth_bytes_per_second: Option<u64>,
    /// Optional default directory for downloads; empty keeps the current directory behavior.
    #[serde(default)]
    pub download_directory: String,
    /// Whether the user has acknowledged the first-run safety and alpha notice.
    #[serde(default)]
    pub onboarding_completed: bool,
    /// HTTP range segments per large download (1–32, Python parity).
    #[serde(default = "default_segments")]
    pub segments: u8,
    /// Per-download speed cap applied in addition to the aggregate cap.
    #[serde(default)]
    pub per_download_limit_bytes_per_second: Option<u64>,
    /// Destination conflict handling (rename/overwrite/skip).
    #[serde(default)]
    pub conflict_policy: ConflictPolicy,
    /// Schedule window start: `""`, `YYYY-MM-DD HH:MM`, or daily `HH:MM`.
    #[serde(default)]
    pub schedule_start_at: String,
    /// Schedule window stop: `""`, `YYYY-MM-DD HH:MM`, or daily `HH:MM`.
    #[serde(default)]
    pub schedule_stop_at: String,
    /// Prompt before adding links detected on the clipboard.
    #[serde(default)]
    pub clipboard_monitor: bool,
    /// Show a desktop notification when a download finishes.
    #[serde(default)]
    pub notifications_enabled: bool,
    /// Check GitHub for a newer release (opt-in, off by default).
    #[serde(default)]
    pub update_checks_enabled: bool,
    /// Minimise to background instead of exiting when the window closes.
    #[serde(default)]
    pub background_on_close: bool,
    /// Convert finite HLS downloads to MP4 with FFmpeg afterwards.
    #[serde(default)]
    pub hls_to_mp4: bool,
    /// Exact browser-extension origin allowed to use the loopback handoff.
    #[serde(default)]
    pub extension_origin: String,
}

fn default_concurrency() -> u8 {
    3
}

fn default_retries() -> u8 {
    3
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: UiTheme::System,
            language: UiLanguage::Nepali,
            max_concurrent_downloads: default_concurrency(),
            retry_attempts: default_retries(),
            max_bandwidth_bytes_per_second: None,
            download_directory: String::new(),
            onboarding_completed: false,
            segments: default_segments(),
            per_download_limit_bytes_per_second: None,
            conflict_policy: ConflictPolicy::Rename,
            schedule_start_at: String::new(),
            schedule_stop_at: String::new(),
            clipboard_monitor: false,
            notifications_enabled: false,
            update_checks_enabled: false,
            background_on_close: false,
            hls_to_mp4: false,
            extension_origin: String::new(),
        }
    }
}

impl AppSettings {
    /// Load saved preferences, or return defaults on a first run.
    pub fn load(storage: &Storage) -> Result<Self> {
        let settings = storage
            .get_setting::<Self>(SETTINGS_KEY)?
            .unwrap_or_default();
        settings.validate()?;
        Ok(settings)
    }

    /// Validate and persist preferences as a single JSON value.
    pub fn save(&self, storage: &Storage) -> Result<()> {
        self.validate()?;
        storage.set_setting(SETTINGS_KEY, self)
    }

    pub fn validate(&self) -> Result<()> {
        if !(1..=16).contains(&self.max_concurrent_downloads) {
            bail!("Maximum concurrent downloads must be between 1 and 16");
        }
        if !(1..=5).contains(&self.retry_attempts) {
            bail!("Retry attempts must be between 1 and 5");
        }
        if !(1..=32).contains(&self.segments) {
            bail!("HTTP segments must be between 1 and 32");
        }
        if self.max_bandwidth_bytes_per_second == Some(0) {
            bail!("Bandwidth limit must be greater than zero, or disabled");
        }
        if self.per_download_limit_bytes_per_second == Some(0) {
            bail!("Per-download limit must be greater than zero, or disabled");
        }
        // Reuse the schedule parser so persisted values are always usable.
        crate::schedule::Schedule::from_local_iso(
            &self.schedule_start_at,
            &self.schedule_stop_at,
        )?;
        let origin = self.extension_origin.trim();
        if !origin.is_empty() && !crate::browser_handoff::is_valid_extension_origin(origin) {
            bail!("Extension origin must be an exact Chrome or Firefox extension origin");
        }
        Ok(())
    }

    /// Parsed schedule window for these settings.
    pub fn schedule(&self) -> Result<crate::schedule::Schedule> {
        crate::schedule::Schedule::from_local_iso(
            &self.schedule_start_at,
            &self.schedule_stop_at,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_database() -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "krb-settings-{}-{nonce}.sqlite3",
            std::process::id()
        ))
    }

    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn defaults_are_valid_and_load_without_saved_values() {
        let path = test_database();
        let storage = Storage::open(&path).unwrap();
        let settings = AppSettings::load(&storage).unwrap();
        assert_eq!(settings, AppSettings::default());
        settings.validate().unwrap();
        drop(storage);
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("sqlite3-wal"));
        let _ = std::fs::remove_file(path.with_extension("sqlite3-shm"));
    }

    #[test]
    fn defaults_match_python_product_choices() {
        let settings = AppSettings::default();
        assert_eq!(settings.language, UiLanguage::Nepali);
        assert_eq!(settings.segments, 8);
        assert_eq!(settings.max_concurrent_downloads, 3);
        assert_eq!(settings.conflict_policy, ConflictPolicy::Rename);
        assert!(!settings.clipboard_monitor);
        assert!(!settings.notifications_enabled);
        assert!(!settings.update_checks_enabled);
        assert!(!settings.hls_to_mp4);
    }

    #[test]
    fn settings_round_trip_through_sqlite() {
        let path = test_database();
        let storage = Storage::open(&path).unwrap();
        let settings = AppSettings {
            theme: UiTheme::Dark,
            language: UiLanguage::Nepali,
            max_concurrent_downloads: 5,
            retry_attempts: 4,
            max_bandwidth_bytes_per_second: Some(2_000_000),
            download_directory: "D:/Downloads".to_owned(),
            onboarding_completed: true,
            segments: 16,
            per_download_limit_bytes_per_second: Some(500_000),
            conflict_policy: ConflictPolicy::Overwrite,
            schedule_start_at: "23:00".to_owned(),
            schedule_stop_at: "06:00".to_owned(),
            clipboard_monitor: true,
            notifications_enabled: true,
            update_checks_enabled: true,
            background_on_close: true,
            hls_to_mp4: true,
            extension_origin: "chrome-extension://abcdefghijklmnopqrstuvwx".to_owned(),
        };

        settings.save(&storage).unwrap();
        assert_eq!(AppSettings::load(&storage).unwrap(), settings);
    }

    #[test]
    fn legacy_settings_without_new_fields_use_defaults() {
        let json = r#"{"theme":"dark","language":"nepali","max_concurrent_downloads":4,"retry_attempts":2,"max_bandwidth_bytes_per_second":null}"#;
        let settings: AppSettings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.download_directory, "");
        assert!(!settings.onboarding_completed);
        assert_eq!(settings.segments, 8);
        assert_eq!(settings.conflict_policy, ConflictPolicy::Rename);
        assert_eq!(settings.per_download_limit_bytes_per_second, None);
        assert!(settings.schedule_start_at.is_empty());
        assert!(!settings.clipboard_monitor);
        assert!(!settings.notifications_enabled);
        assert!(!settings.hls_to_mp4);
        assert_eq!(settings.theme, UiTheme::Dark);
        assert_eq!(settings.language, UiLanguage::Nepali);
        settings.validate().unwrap();
    }

    #[test]
    fn missing_language_defaults_to_nepali() {
        let settings: AppSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(settings.language, UiLanguage::Nepali);
        assert_eq!(settings.segments, 8);
    }

    #[test]
    fn rejects_unsafe_operational_limits() {
        let invalid_concurrency = AppSettings {
            max_concurrent_downloads: 0,
            ..Default::default()
        };
        assert!(invalid_concurrency.validate().is_err());

        let invalid_retries = AppSettings {
            retry_attempts: 6,
            ..Default::default()
        };
        assert!(invalid_retries.validate().is_err());

        let invalid_bandwidth = AppSettings {
            max_bandwidth_bytes_per_second: Some(0),
            ..Default::default()
        };
        assert!(invalid_bandwidth.validate().is_err());

        let invalid_segments = AppSettings {
            segments: 0,
            ..Default::default()
        };
        assert!(invalid_segments.validate().is_err());
        let too_many_segments = AppSettings {
            segments: 33,
            ..Default::default()
        };
        assert!(too_many_segments.validate().is_err());

        let invalid_per_download = AppSettings {
            per_download_limit_bytes_per_second: Some(0),
            ..Default::default()
        };
        assert!(invalid_per_download.validate().is_err());

        let invalid_schedule = AppSettings {
            schedule_start_at: "25:00".to_owned(),
            ..Default::default()
        };
        assert!(invalid_schedule.validate().is_err());

        let invalid_origin = AppSettings {
            extension_origin: "https://example.test".to_owned(),
            ..Default::default()
        };
        assert!(invalid_origin.validate().is_err());
    }

    #[test]
    fn conflict_policy_codes_round_trip() {
        for (policy, code) in [
            (ConflictPolicy::Rename, "rename"),
            (ConflictPolicy::Overwrite, "overwrite"),
            (ConflictPolicy::Skip, "skip"),
        ] {
            assert_eq!(policy.code(), code);
            assert_eq!(ConflictPolicy::from_code(code).unwrap(), policy);
        }
        assert!(ConflictPolicy::from_code("destroy").is_err());
    }

    #[test]
    fn language_codes_round_trip() {
        assert_eq!(UiLanguage::Nepali.code(), "ne");
        assert_eq!(UiLanguage::from_code("ne"), UiLanguage::Nepali);
        assert_eq!(UiLanguage::from_code("EN"), UiLanguage::English);
        assert_eq!(UiLanguage::from_code("hindi"), UiLanguage::Hindi);
        assert_eq!(UiLanguage::from_code("xx"), UiLanguage::Nepali);
    }
}
