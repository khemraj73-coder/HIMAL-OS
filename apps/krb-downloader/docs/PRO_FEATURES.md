# KRB DOWNLOADER — Pro features (Rust 2.x)

This document describes the pro-level feature set implemented in the Rust
rewrite (`rust/`), including features ported from the Python 0.2.x app and
new additions. Repository policy is unchanged throughout: no telemetry,
TLS verification always on, and no torrent support, site-specific
extractors, or DRM circumvention.

Status note: these features are implemented in source in this change set.
This authoring environment had no Rust toolchain, so `cargo test`, Clippy
and release builds must pass in CI (or on a developer machine) before any
of this is described as a verified release. Unit tests for the new modules
are included and are the first thing CI will exercise.

## Transfers

| Feature | CLI | GUI / settings |
| --- | --- | --- |
| HTTP(S) streaming + resume | default | yes |
| Parallel segmented ranges (1–32, default 8) | `--segments N` | Settings → Segments |
| Segmented crash-resume (sidecar state) | automatic | automatic |
| FTP / FTPS | `--protocol ftp\|ftps` | paste `ftp://…` URL |
| Plain FTP opt-in | `--allow-plain-ftp` | same |
| HLS (finite, unencrypted playlists) | `--protocol hls` | paste `.m3u8` URL |
| HLS → MP4 (FFmpeg stream copy) | `--hls-to-mp4` | Settings → Convert HLS to MP4 |
| Mirror / source fallback | `--mirror URL` (repeatable), queue-file lines with extra URLs | extra space-separated URLs on the same paste line |
| Filename override | `--filename NAME` | “Save as” field |
| Conflict policy | `--conflict rename\|overwrite\|skip` | Settings → conflict policy |
| Global speed limit | setting | Settings (KiB/s) |
| Per-download speed limit | `--per-download-limit BYTES_PER_SEC` | Settings (KiB/s) |
| SHA-256 verification | `--expected-sha256`, `--queue-sha256-file` | single-download field |

Mirror fallback tries the primary source first, then each mirror, each
with a fresh partial file, so a dead source never poisons the next attempt.
Only credential-free HTTP(S) mirrors are accepted.

FTP passwords are resolved in this order: environment variable
(`--ftp-password-env NAME`), saved credential (OS keychain — Linux Secret
Service via `secret-tool`, macOS Keychain via `security`, Windows
Credential Manager via the Win32 credential API — or an in-memory session
store where no OS store exists), then the URL itself. Credentials are
never persisted in settings, history, or the saved queue. In the GUI use
Settings → FTP credentials; the password field is write-only and is
cleared after saving.

## Scheduling

Downloads may be gated to a time window, in naive **local** time:

- One-shot: `--schedule-start 2026-12-24T22:00 --schedule-stop 2026-12-25T06:00`
  (also accepts `2026-12-24 22:00`).
- Daily: `--schedule-start 22:00 --schedule-stop 06:00` (overnight windows
  are supported). Either bound may be omitted.
- The same values can be saved in Settings, and the GUI refuses to start a
  download outside the window with an explanatory message.
- A one-shot window that has already passed fails fast instead of waiting
  forever. Cancellation (Ctrl-C / GUI cancel) always interrupts the wait.

## Automation & integration

- **Clipboard monitor** (off by default): watches the clipboard for a new
  download link and asks before adding it. Enable in Settings → Automation.
  Manual pasting into the link field is never duplicated.
- **Browser handoff**: a loopback-only server on `127.0.0.1:8765`,
  wire-compatible with the Python app and its browser extension. Requests
  must carry the paired Bearer token and come from the allow-listed
  extension origin; anything else is rejected. Start/stop and token
  display live in Settings → Browser handoff.
- **Completion notifications**: opt-in OS notifications on finish
  (`notify-send` on Linux, `osascript` on macOS, a PowerShell balloon tip
  on Windows). Bodies are truncated and never contain full URLs.
- **Update checker**: opt-in only. Checks the latest GitHub release for
  `khemraj73-coder/KRB-DOWNLOADER` and reports the version/URL in the GUI
  or via `--check-updates`. It downloads and installs nothing.
- **Background on close**: when enabled, closing the window minimises it
  to the taskbar/dock instead of quitting, so transfers keep running;
  restore it from the taskbar. (A true system-tray icon is not bundled.)

## Interface & data

- **Full localisation**: English, नेपाली and हिन्दी catalogues with 92 keys
  each and an automated parity test; Nepali is the default.
- **Speed graph**: Statistics page draws the last minute of throughput
  (peak + latest labels) from the GUI's rolling speed history.
- **Categories**: every history record is tagged (Documents, Images,
  Video, Audio, Archives, Programs, Other) from its destination filename
  and shown on the History page. Python history categories are preserved
  on import.
- **Folder picker**: Settings → Default download folder offers Browse on
  every platform (native shell dialog on Windows, `osascript` on macOS,
  zenity/kdialog on Linux when installed). Typing a path always works.
- **Python data import** (`--import-python-data-dir`) now also carries over
  segment count, clipboard/update toggles, the download folder, the
  first-run onboarding state and validated schedule strings. Secrets are
  never imported.

## Benchmarks

Micro-benchmarks for the hot pure helpers (categorisation, filename
sanitising, speed metering, localisation):

```sh
cargo run --release --example benchmark
```

Network throughput comparisons should be done on a controlled LAN host;
see `docs/PERFORMANCE_UI_STANDARD.md`.

## Known limitations

- Signed installers and release binaries are produced by CI on tagged
  releases; this checkout does not embed signing keys.
- OS keychain storage is wired on Linux (`secret-tool`), macOS
  (`security`) and Windows (Credential Manager); on systems without a
  working OS store, the session store keeps the credential only for the
  current run. The Windows paths are compile-verified only by CI (this
  authoring environment had no Rust/Windows toolchain).
- Notifications are best-effort fire-and-forget.
