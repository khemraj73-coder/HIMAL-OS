//! Clipboard link detection with explicit user confirmation.
//!
//! This ports the Python desktop app's clipboard monitor: when monitoring is
//! enabled, a copied direct-download link prompts the user instead of being
//! downloaded automatically. The egui front end feeds both `Paste` events
//! and a throttled native clipboard read (Win32 clipboard API on Windows,
//! `wl-paste`/`xclip`/`xsel` on Linux, `pbpaste` on macOS) into
//! [`ClipboardMonitor::observe`]; the decision logic — de-duplication, URL
//! extraction and validation — lives here and is fully unit-tested.

use crate::transfer::RemoteSource;

/// Outcome of observing a clipboard change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClipboardAction {
    /// Nothing to do.
    None,
    /// A new download link was detected; ask the user before adding it.
    Prompt(String),
}

/// Stateful clipboard observer. Disabled by default (privacy-first).
#[derive(Debug, Clone, Default)]
pub struct ClipboardMonitor {
    enabled: bool,
    last_seen: String,
}

impl ClipboardMonitor {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            last_seen: String::new(),
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.last_seen.clear();
        }
    }

    /// Observe new clipboard contents. Identical consecutive values never
    /// re-prompt, mirroring the Python poll loop's `_last_clipboard` guard.
    pub fn observe(&mut self, clipboard_text: &str) -> ClipboardAction {
        if !self.enabled {
            return ClipboardAction::None;
        }
        let trimmed = clipboard_text.trim();
        if trimmed.is_empty() || trimmed == self.last_seen {
            return ClipboardAction::None;
        }
        self.last_seen = trimmed.to_owned();
        match extract_url(trimmed) {
            Some(url) => ClipboardAction::Prompt(url),
            None => ClipboardAction::None,
        }
    }

    /// Forget the last seen value (for example so re-copying the same link
    /// prompts again after the user dismisses it).
    pub fn forget_last_seen(&mut self) {
        self.last_seen.clear();
    }
}

/// Extract and validate the first plausible download URL in `text`.
///
/// Tokens are split on whitespace; a token qualifies when it parses as a
/// credential-free http/https/ftp/ftps URL (or an `.m3u8` HLS playlist) via
/// the shared [`RemoteSource`] validation, so copied signed links with query
/// strings still qualify for the prompt but are never auto-downloaded.
pub fn extract_url(text: &str) -> Option<String> {
    for token in text.split_whitespace() {
        let candidate = token.trim_matches(|c: char| {
            matches!(
                c,
                '"' | '\'' | '<' | '>' | '(' | ')' | '[' | ']' | '{' | '}' | ',' | ';'
            )
        });
        if candidate.len() > 8_192 {
            continue;
        }
        if RemoteSource::parse(candidate).is_ok() {
            return Some(candidate.to_owned());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_monitor_never_prompts() {
        let mut monitor = ClipboardMonitor::default();
        assert_eq!(
            monitor.observe("https://example.test/file.zip"),
            ClipboardAction::None
        );
    }

    #[test]
    fn enabled_monitor_prompts_once_per_distinct_link() {
        let mut monitor = ClipboardMonitor::new(true);
        assert_eq!(
            monitor.observe("https://example.test/file.zip"),
            ClipboardAction::Prompt("https://example.test/file.zip".to_owned())
        );
        // Same clipboard contents again: no repeated prompt.
        assert_eq!(
            monitor.observe("https://example.test/file.zip"),
            ClipboardAction::None
        );
        // Surrounding whitespace/newlines do not count as a change.
        assert_eq!(
            monitor.observe("  https://example.test/file.zip\n"),
            ClipboardAction::None
        );
        assert_eq!(
            monitor.observe("https://example.test/other.zip"),
            ClipboardAction::Prompt("https://example.test/other.zip".to_owned())
        );
    }

    #[test]
    fn disabling_clears_memory() {
        let mut monitor = ClipboardMonitor::new(true);
        let _ = monitor.observe("https://example.test/file.zip");
        monitor.set_enabled(false);
        monitor.set_enabled(true);
        assert_eq!(
            monitor.observe("https://example.test/file.zip"),
            ClipboardAction::Prompt("https://example.test/file.zip".to_owned())
        );
    }

    #[test]
    fn extracts_first_url_from_noisy_text() {
        assert_eq!(
            extract_url("get this: https://cdn.example.test/a/b.mp4?sig=1 (final)"),
            Some("https://cdn.example.test/a/b.mp4?sig=1".to_owned())
        );
        assert_eq!(
            extract_url("<https://example.test/x.zip>"),
            Some("https://example.test/x.zip".to_owned())
        );
        assert_eq!(
            extract_url("ftps://files.example.test/movie.mkv"),
            Some("ftps://files.example.test/movie.mkv".to_owned())
        );
    }

    #[test]
    fn rejects_non_urls_and_credential_bearing_links() {
        assert_eq!(extract_url("just some text"), None);
        assert_eq!(extract_url("https://user:secret@example.test/a.zip"), None);
        assert_eq!(extract_url(""), None);
        assert_eq!(extract_url("www.example.test/file.zip"), None);
    }
}
