//! OS credential-store backed secret handling.
//!
//! FTP passwords and similar secrets must never be written to KRB settings,
//! history, queue snapshots or process arguments. This module resolves them
//! at runtime only, in this precedence order:
//!
//! 1. an explicit environment variable named by the caller
//!    (`--ftp-password-env NAME` — the *value* never appears in argv),
//! 2. the operating system credential store (Linux Secret Service via
//!    `secret-tool`, macOS Keychain via `security`), keyed by
//!    `ftp:<host>:<username>`,
//! 3. a password embedded in a one-off FTP URL (single CLI runs only; queue
//!    URLs are credential-free by validation).
//!
//! When no OS store is available (for example Windows without Credential
//! Manager integration, or a headless Linux box without `secret-tool`), a
//! process-local session store is used instead: secrets live in memory for
//! the current run only and are never persisted. The GUI can save into the
//! OS store where supported; the session store is the documented fallback.

use anyhow::{Context, Result, bail};
use std::{
    collections::HashMap,
    io::Write,
    process::{Command, Stdio},
    sync::{Arc, Mutex},
};

/// A place secrets can be read from and written to.
pub trait SecretStore: Send + Sync {
    fn set(&self, key: &str, secret: &str) -> Result<()>;
    fn get(&self, key: &str) -> Result<Option<String>>;
    fn delete(&self, key: &str) -> Result<()>;
    /// Human-readable backend name for status messages.
    fn backend_name(&self) -> &'static str;
}

/// In-memory, session-only store. Nothing survives process exit.
#[derive(Debug, Default)]
pub struct SessionSecretStore {
    entries: Mutex<HashMap<String, String>>,
}

impl SecretStore for SessionSecretStore {
    fn set(&self, key: &str, secret: &str) -> Result<()> {
        validate_key(key)?;
        self.entries
            .lock()
            .map_err(|_| anyhow::anyhow!("Credential store lock poisoned"))?
            .insert(key.to_owned(), secret.to_owned());
        Ok(())
    }

    fn get(&self, key: &str) -> Result<Option<String>> {
        let entries = self
            .entries
            .lock()
            .map_err(|_| anyhow::anyhow!("Credential store lock poisoned"))?;
        Ok(entries.get(key).cloned())
    }

    fn delete(&self, key: &str) -> Result<()> {
        self.entries
            .lock()
            .map_err(|_| anyhow::anyhow!("Credential store lock poisoned"))?
            .remove(key);
        Ok(())
    }

    fn backend_name(&self) -> &'static str {
        "session-only memory store"
    }
}

/// OS credential store accessed through the platform's standard CLI tool
/// (`secret-tool` on Linux, `security` on macOS). On Windows this backend is
/// unavailable until Credential Manager integration lands; callers fall back
/// to the session store there.
#[derive(Debug, Default)]
pub struct OsKeychainStore;

impl OsKeychainStore {
    /// Whether a usable OS credential tool exists on this platform.
    pub fn available() -> bool {
        #[cfg(target_os = "linux")]
        {
            find_on_path("secret-tool").is_some()
        }
        #[cfg(target_os = "macos")]
        {
            std::path::Path::new("/usr/bin/security").exists()
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        {
            false
        }
    }
}

#[cfg(target_os = "linux")]
fn find_on_path(program: &str) -> Option<std::path::PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    std::env::split_paths(&path_var)
        .map(|dir| dir.join(program))
        .find(|candidate| candidate.is_file())
}

impl SecretStore for OsKeychainStore {
    fn set(&self, key: &str, secret: &str) -> Result<()> {
        validate_key(key)?;
        #[cfg(target_os = "linux")]
        {
            let mut child = Command::new("secret-tool")
                .args(["store", "--label=KRB DOWNLOADER", "service", "krb-downloader", "account"])
                .arg(key)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .context("Could not start secret-tool")?;
            if let Some(stdin) = child.stdin.as_mut() {
                stdin
                    .write_all(secret.as_bytes())
                    .context("Could not write credential to secret-tool")?;
            }
            let status = child.wait().context("secret-tool did not exit")?;
            if !status.success() {
                bail!("secret-tool failed to store the credential");
            }
            Ok(())
        }
        #[cfg(target_os = "macos")]
        {
            let status = Command::new("/usr/bin/security")
                .args(["add-generic-password", "-a", key, "-s", "krb-downloader", "-w", secret])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .context("Could not start macOS security tool")?;
            if !status.success() {
                bail!("macOS Keychain failed to store the credential");
            }
            Ok(())
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        {
            let _ = (key, secret);
            bail!("OS credential store is not available on this platform")
        }
    }

    fn get(&self, key: &str) -> Result<Option<String>> {
        validate_key(key)?;
        #[cfg(target_os = "linux")]
        {
            let output = Command::new("secret-tool")
                .args(["lookup", "service", "krb-downloader", "account"])
                .arg(key)
                .output()
                .context("Could not start secret-tool")?;
            if !output.status.success() {
                return Ok(None);
            }
            Ok(Some(String::from_utf8_lossy(&output.stdout).into_owned()))
        }
        #[cfg(target_os = "macos")]
        {
            let output = Command::new("/usr/bin/security")
                .args([
                    "find-generic-password",
                    "-a",
                    key,
                    "-s",
                    "krb-downloader",
                    "-w",
                ])
                .output()
                .context("Could not start macOS security tool")?;
            if !output.status.success() {
                return Ok(None);
            }
            let value = String::from_utf8_lossy(&output.stdout).trim().to_owned();
            Ok((!value.is_empty()).then_some(value))
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        {
            let _ = key;
            bail!("OS credential store is not available on this platform")
        }
    }

    fn delete(&self, key: &str) -> Result<()> {
        validate_key(key)?;
        #[cfg(target_os = "linux")]
        {
            let status = Command::new("secret-tool")
                .args(["clear", "service", "krb-downloader", "account"])
                .arg(key)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .context("Could not start secret-tool")?;
            if !status.success() {
                bail!("secret-tool failed to delete the credential");
            }
            Ok(())
        }
        #[cfg(target_os = "macos")]
        {
            let status = Command::new("/usr/bin/security")
                .args([
                    "delete-generic-password",
                    "-a",
                    key,
                    "-s",
                    "krb-downloader",
                ])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .context("Could not start macOS security tool")?;
            if !status.success() {
                bail!("macOS Keychain failed to delete the credential");
            }
            Ok(())
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        {
            let _ = key;
            bail!("OS credential store is not available on this platform")
        }
    }

    fn backend_name(&self) -> &'static str {
        #[cfg(target_os = "linux")]
        {
            "Linux Secret Service (secret-tool)"
        }
        #[cfg(target_os = "macos")]
        {
            "macOS Keychain"
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        {
            "unavailable on this platform"
        }
    }
}

fn validate_key(key: &str) -> Result<()> {
    if key.is_empty() || key.len() > 256 || key.chars().any(char::is_control) {
        bail!("Credential key must contain 1 to 256 printable characters");
    }
    Ok(())
}

/// Pick the best available store: the OS keychain when present, otherwise a
/// shared session store.
pub fn default_store() -> Arc<dyn SecretStore> {
    if OsKeychainStore::available() {
        Arc::new(OsKeychainStore)
    } else {
        shared_session_store()
    }
}

/// The OS-backed store only, when one is available on this platform.
/// Persistent operations (such as `--set-credential`) must use this rather
/// than silently "saving" into volatile session memory.
pub fn persistent_store() -> Option<Arc<dyn SecretStore>> {
    OsKeychainStore::available().then(|| Arc::new(OsKeychainStore) as Arc<dyn SecretStore>)
}

/// A process-wide session store shared between the GUI screens so an
/// in-memory credential saved in Settings is visible to later downloads in
/// the same run.
pub fn shared_session_store() -> Arc<SessionSecretStore> {
    static STORE: std::sync::OnceLock<Arc<SessionSecretStore>> = std::sync::OnceLock::new();
    STORE
        .get_or_init(|| Arc::new(SessionSecretStore::default()))
        .clone()
}

/// Credential-store key for one FTP login. Hosts and usernames are
/// case-normalised so `Files.Example` and `files.example` share a secret.
pub fn ftp_credential_key(host: &str, username: &str) -> String {
    format!(
        "ftp:{}:{}",
        host.trim().to_ascii_lowercase(),
        username.trim().to_ascii_lowercase()
    )
}

/// Read a secret value from an environment variable named by the user.
/// Returns `None` when the variable is unset or empty.
pub fn secret_from_env(var_name: &str) -> Option<String> {
    std::env::var(var_name).ok().filter(|value| !value.is_empty())
}

/// Resolve an FTP password by precedence: explicit environment variable,
/// credential store, then a password embedded in the URL itself.
/// The URL value is returned only for single-run CLI use; queue validation
/// forbids embedded credentials entirely.
pub fn resolve_ftp_password(
    url: &url::Url,
    env_var: Option<&str>,
    store: &dyn SecretStore,
) -> Option<String> {
    if let Some(name) = env_var
        && let Some(value) = secret_from_env(name)
    {
        return Some(value);
    }
    let host = url.host_str().unwrap_or_default();
    let username = if url.username().is_empty() {
        "anonymous"
    } else {
        url.username()
    };
    if let Ok(Some(value)) = store.get(&ftp_credential_key(host, username))
        && !value.is_empty()
    {
        return Some(value);
    }
    url.password().map(percent_decode_lossy)
}

fn percent_decode_lossy(value: &str) -> String {
    percent_encoding::percent_decode_str(value)
        .decode_utf8_lossy()
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_store_round_trips_and_deletes() {
        let store = SessionSecretStore::default();
        assert_eq!(store.get("ftp:example.test:alice").unwrap(), None);
        store.set("ftp:example.test:alice", "s3cret").unwrap();
        assert_eq!(
            store.get("ftp:example.test:alice").unwrap(),
            Some("s3cret".to_owned())
        );
        store.delete("ftp:example.test:alice").unwrap();
        assert_eq!(store.get("ftp:example.test:alice").unwrap(), None);
        assert!(store.set("", "x").is_err());
        assert!(store.set(&"k".repeat(300), "x").is_err());
    }

    #[test]
    fn credential_keys_are_normalised() {
        assert_eq!(
            ftp_credential_key("Files.Example.TEST", "Alice"),
            "ftp:files.example.test:alice"
        );
    }

    #[test]
    fn resolution_prefers_store_over_url_password() {
        let store = SessionSecretStore::default();
        store.set("ftp:files.example.test:bob", "stored").unwrap();
        let url = url::Url::parse("ftp://bob:urlpass@files.example.test/file.bin").unwrap();
        assert_eq!(
            resolve_ftp_password(&url, None, &store),
            Some("stored".to_owned())
        );
    }

    #[test]
    fn resolution_falls_back_to_url_password() {
        let store = SessionSecretStore::default();
        let url = url::Url::parse("ftp://bob:url%20pass@files.example.test/file.bin").unwrap();
        assert_eq!(
            resolve_ftp_password(&url, None, &store),
            Some("url pass".to_owned())
        );
        let bare = url::Url::parse("ftp://files.example.test/file.bin").unwrap();
        assert_eq!(resolve_ftp_password(&bare, None, &store), None);
    }

    #[test]
    fn env_named_secret_wins_over_store() {
        // SAFETY: this test owns the variable name uniquely; other tests do
        // not read it. Removal restores the environment afterwards.
        let var = "KRB_TEST_FTP_PASSWORD_XYZ";
        unsafe {
            std::env::set_var(var, "from-env");
        }
        let store = SessionSecretStore::default();
        store.set("ftp:files.example.test:bob", "stored").unwrap();
        let url = url::Url::parse("ftp://bob@files.example.test/file.bin").unwrap();
        let resolved = resolve_ftp_password(&url, Some(var), &store);
        unsafe {
            std::env::remove_var(var);
        }
        assert_eq!(resolved, Some("from-env".to_owned()));
    }
}
