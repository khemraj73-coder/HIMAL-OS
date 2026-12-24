//! Best-effort desktop completion notifications.
//!
//! Notifications are opt-in (off by default, like the Python edition's
//! privacy-first defaults). Delivery uses each platform's standard tool:
//! `notify-send` on Linux, `osascript` on macOS, and a PowerShell balloon
//! tip (`System.Windows.Forms.NotifyIcon`, which works for unpackaged apps
//! where toast registration would be required) on Windows. Notification is
//! fire-and-forget: failures never affect a download.

use std::process::{Command, Stdio};

/// Escape a string for inclusion in a double-quoted AppleScript literal.
pub fn escape_applescript(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            _ => out.push(c),
        }
    }
    out
}

/// Escape a string for inclusion in a single-quoted PowerShell literal
/// (embedded quotes are doubled, line breaks flattened).
pub fn escape_powershell(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '\'' => out.push_str("''"),
            '\r' | '\n' => out.push(' '),
            _ => out.push(c),
        }
    }
    out
}

/// Build the platform notification command, when one exists.
#[cfg(target_os = "linux")]
pub fn notification_command(title: &str, body: &str) -> Option<(String, Vec<String>)> {
    Some((
        "notify-send".to_owned(),
        vec![title.to_owned(), body.to_owned()],
    ))
}

/// Build the platform notification command, when one exists.
#[cfg(target_os = "macos")]
pub fn notification_command(title: &str, body: &str) -> Option<(String, Vec<String>)> {
    let script = format!(
        "display notification \"{}\" with title \"{}\"",
        escape_applescript(body),
        escape_applescript(title)
    );
    Some(("osascript".to_owned(), vec!["-e".to_owned(), script]))
}

/// Build the platform notification command, when one exists.
#[cfg(windows)]
pub fn notification_command(title: &str, body: &str) -> Option<(String, Vec<String>)> {
    // A balloon tip via WinForms works for unpackaged executables (toasts
    // would need an installed AppUserModelId registration). The short
    // Start-Sleep keeps the NotifyIcon alive long enough to display; the
    // detached PowerShell process then exits on its own. Any failure is
    // silent, exactly like the other platforms.
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
         $n = New-Object System.Windows.Forms.NotifyIcon; \
         $n.Icon = [System.Drawing.SystemIcons]::Information; \
         $n.BalloonTipIcon = 'Info'; \
         $n.BalloonTipTitle = '{}'; \
         $n.BalloonTipText = '{}'; \
         $n.Visible = $true; $n.ShowBalloonTip(4000); Start-Sleep -Seconds 5",
        escape_powershell(title),
        escape_powershell(body)
    );
    Some((
        "powershell".to_owned(),
        vec![
            "-NoProfile".to_owned(),
            "-STA".to_owned(),
            "-WindowStyle".to_owned(),
            "Hidden".to_owned(),
            "-Command".to_owned(),
            script,
        ],
    ))
}

/// Build the platform notification command, when one exists.
#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
pub fn notification_command(_title: &str, _body: &str) -> Option<(String, Vec<String>)> {
    None
}

/// Show a desktop notification. Returns `true` when a notification command
/// was started successfully; all failures are silent by design.
pub fn notify(title: &str, body: &str) -> bool {
    let Some((program, args)) = notification_command(title, body) else {
        return false;
    };
    Command::new(program)
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
}

/// Truncate a message for a notification body (URLs can be very long).
pub fn short_body(message: &str) -> String {
    let trimmed = message.trim();
    if trimmed.chars().count() <= 160 {
        trimmed.to_owned()
    } else {
        let mut out: String = trimmed.chars().take(157).collect();
        out.push_str("...");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applescript_escaping_covers_quotes_and_backslashes() {
        assert_eq!(escape_applescript("plain"), "plain");
        assert_eq!(escape_applescript("say \"hi\""), "say \\\"hi\\\"");
        assert_eq!(escape_applescript("back\\slash"), "back\\\\slash");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_command_uses_notify_send_with_title_and_body() {
        let (program, args) = notification_command("KRB DOWNLOADER", "done").unwrap();
        assert_eq!(program, "notify-send");
        assert_eq!(args, vec!["KRB DOWNLOADER".to_owned(), "done".to_owned()]);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_command_builds_display_notification_script() {
        let (program, args) = notification_command("T \"x\"", "B").unwrap();
        assert_eq!(program, "osascript");
        assert!(args[1].contains("display notification"));
        assert!(args[1].contains("T \\\"x\\\""));
    }

    #[test]
    fn powershell_escaping_doubles_quotes_and_flattens_lines() {
        assert_eq!(escape_powershell("plain"), "plain");
        assert_eq!(escape_powershell("it's fine"), "it''s fine");
        assert_eq!(escape_powershell("a\r\nb"), "a  b");
    }

    #[cfg(windows)]
    #[test]
    fn windows_command_builds_balloon_tip_invocation() {
        let (program, args) = notification_command("KRB DOWNLOADER", "it's done").unwrap();
        assert_eq!(program, "powershell");
        assert!(args.iter().any(|arg| arg == "-Command"));
        let script = &args[args.len() - 1];
        assert!(script.contains("NotifyIcon"));
        assert!(script.contains("it''s done"));
        assert!(script.contains("'KRB DOWNLOADER'"));
    }

    #[test]
    fn short_body_truncates_long_messages() {
        assert_eq!(short_body("short"), "short");
        let long = "x".repeat(200);
        let shortened = short_body(&long);
        assert_eq!(shortened.chars().count(), 160);
        assert!(shortened.ends_with("..."));
    }

    #[test]
    fn notify_never_panics_without_a_tool() {
        // Whether or not notify-send/osascript exists on the test machine,
        // the call must simply report success/failure.
        let _ = notify("KRB DOWNLOADER", "test");
    }
}
