//! OS credential-store backed secret handling.
//!
//! FTP passwords and similar secrets must never be written to KRB settings,
//! history, queue snapshots or process arguments. This module resolves them
//! at runtime only, in this precedence order:
//!
//! 1. an explicit environment variable named by the caller
//!    (`--ftp-password-env NAME` — the *value* never appears in argv),
//! 2. the operating system credential store (Linux Secret Service via
//!    `secret-tool`, macOS Keychain via `security`, Windows Credential
//!    Manager via the Win32 credential API), keyed by
//!    `ftp:<host>:<username>`,
//! 3. a password embedded in a one-off FTP URL (single CLI runs only; queue
//!    URLs are credential-free by validation).
//!
//! When no OS store is available (for example a headless Linux box
//! without `secret-tool`), a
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

/// OS credential store accessed through the platform's standard mechanism
/// (`secret-tool` on Linux, `security` on macOS, the Win32 credential API
/// on Windows).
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
        #[cfg(windows)]
        {
            // CredWriteW/CredReadW ship with Windows itself; no extra tool
            // needs to be present on PATH.
            true
        }
        #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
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
        #[cfg(windows)]
        {
            windows_set_credential(key, secret)
        }
        #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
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
        #[cfg(windows)]
        {
            windows_get_credential(key)
        }
        #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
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
        #[cfg(windows)]
        {
            windows_delete_credential(key)
        }
        #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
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
        #[cfg(windows)]
        {
            "Windows Credential Manager"
        }
        #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
        {
            "unavailable on this platform"
        }
    }
}

/// Windows Credential Manager target names are namespaced so KRB entries
/// never collide with credentials other applications store generically.
#[cfg(windows)]
fn windows_target_name(key: &str) -> String {
    format!("krb-downloader:{key}")
}

#[cfg(windows)]
fn windows_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn windows_set_credential(key: &str, secret: &str) -> Result<()> {
    use windows_sys::Win32::Security::Credentials::{
        CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredWriteW,
    };

    let target = windows_target_name(key);
    let mut target_wide = windows_wide(&target);
    let mut user_wide = windows_wide(key);
    // Generic-credential passwords are stored as UTF-16LE bytes.
    let mut blob: Vec<u8> = secret.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let credential = CREDENTIALW {
        Flags: 0,
        Type: CRED_TYPE_GENERIC,
        TargetName: target_wide.as_mut_ptr(),
        Comment: std::ptr::null_mut(),
        LastWritten: unsafe { std::mem::zeroed() },
        CredentialBlobSize: u32::try_from(blob.len()).unwrap_or(u32::MAX),
        CredentialBlob: if blob.is_empty() {
            std::ptr::null_mut()
        } else {
            blob.as_mut_ptr()
        },
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        AttributeCount: 0,
        Attributes: std::ptr::null_mut(),
        TargetAlias: std::ptr::null_mut(),
        UserName: user_wide.as_mut_ptr(),
    };
    if unsafe { CredWriteW(&credential, 0) } == 0 {
        bail!("Windows Credential Manager failed to store the credential");
    }
    Ok(())
}

#[cfg(windows)]
fn windows_get_credential(key: &str) -> Result<Option<String>> {
    use windows_sys::Win32::Security::Credentials::{
        CRED_TYPE_GENERIC, CREDENTIALW, CredFree, CredReadW,
    };

    let target = windows_target_name(key);
    let target_wide = windows_wide(&target);
    let mut found: *mut CREDENTIALW = std::ptr::null_mut();
    let ok = unsafe { CredReadW(target_wide.as_ptr(), CRED_TYPE_GENERIC, 0, &mut found) };
    if ok == 0 || found.is_null() {
        return Ok(None);
    }
    // Copy the blob out first; CredFree releases the whole structure.
    let (size, blob_pointer) =
        unsafe { ((*found).CredentialBlobSize as usize, (*found).CredentialBlob) };
    let mut bytes = Vec::new();
    if size > 0 && !blob_pointer.is_null() {
        bytes = unsafe { std::slice::from_raw_parts(blob_pointer, size) }.to_vec();
    }
    unsafe { CredFree(found.cast::<std::ffi::c_void>()) };
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
        .collect();
    Ok(Some(String::from_utf16_lossy(&units)))
}

#[cfg(windows)]
fn windows_delete_credential(key: &str) -> Result<()> {
    use windows_sys::Win32::Security::Credentials::{CRED_TYPE_GENERIC, CredDeleteW};

    let target = windows_target_name(key);
    let target_wide = windows_wide(&target);
    if unsafe { CredDeleteW(target_wide.as_ptr(), CRED_TYPE_GENERIC, 0) } == 0 {
        bail!("Windows Credential Manager failed to delete the credential");
    }
    Ok(())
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

    #[cfg(windows)]
    #[test]
    fn windows_credential_manager_is_the_os_backend() {
        assert!(OsKeychainStore::available());
        assert_eq!(OsKeychainStore.backend_name(), "Windows Credential Manager");
        assert_eq!(
            windows_target_name("ftp:example.test:alice"),
            "krb-downloader:ftp:example.test:alice"
        );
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
