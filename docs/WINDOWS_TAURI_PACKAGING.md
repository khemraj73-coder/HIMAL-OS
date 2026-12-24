# Windows & Tauri 2 Packaging Guide

This guide describes how to package the `desktop/` web UI (`desktop/public/`) as a native Windows desktop wrapper (`.exe` / `.msi` installer and portable build) using **Tauri 2** and **Rust**.

> **Note:** Native Windows `.exe`/`.msi` binaries cannot be built or code-signed inside a Linux-only sandbox without `rustc`, `cargo`, and a Windows build runner.

## Prerequisites (on Windows 10/11 or GitHub Actions `windows-latest`)

- Rust Stable (`rustup`)
- Node.js 20+
- WebView2 Runtime (preinstalled on Windows 11)
- Tauri CLI: `npm install -D @tauri-apps/cli@latest`

## Build Steps

1. Initialize Tauri inside `desktop/`:
   ```bash
   cd desktop
   npx tauri init --app-name "HIMAL OS" --window-title "HIMAL OS Desktop" --frontend-dist public
   ```
2. Configure `src-tauri/tauri.conf.json` to bundle `../branding/wallpapers` as resources and set `identifier` to `org.himalos.desktop`.
3. Build installer and portable binary:
   ```bash
   npx tauri build
   ```
4. Output artifacts:
   - Installer: `src-tauri/target/release/bundle/msi/` and `nsis/`
   - Portable executable: `src-tauri/target/release/himal-os.exe`
5. Generate SHA-256 checksums:
   ```powershell
   Get-FileHash src-tauri/target/release/himal-os.exe -Algorithm SHA256
   ```

## Code Signing (Recommended for Production)

For Windows SmartScreen trust, sign built binaries with an Authenticode certificate using `signtool` before publishing GitHub Release assets.
