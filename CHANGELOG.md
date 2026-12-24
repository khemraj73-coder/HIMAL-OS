# Changelog

## [0.3.1] - 2026-12-23

### Fixed
- **Calamares sequence (`8e2dd38`):** Added `initramfs`, `grubcfg`, and `removeuser` to `exec` sequence.
- **Version single source of truth (`c464ba2`):** `scripts/build-iso.sh` writes `/etc/himal-version` from `VERSION`; `010-himal-branding.hook.chroot` reads it for `/etc/os-release` and `/etc/issue`.
- **Installed login & Wine32 (`885e358`):** Removed static `autologin-user=himal` from LightDM, enabled `i386` multiarch inside chroot for 32-bit Wine, and replaced silent theme clone failures with explicit `WARN:` logs using `Himal-Classic` naming.
- **CI QEMU smoke test (`c3d12fe`):** Added both BIOS and UEFI (OVMF) boot assertions so CI fails if boot/kernel markers are not reached.
- Updated `website/index.html`, `docs/ROADMAP.md`, and `docs/LIMITATIONS.md`.

### Added
- **Desktop UX:** Aero Snap (drag & `Alt+ArrowLeft/Right/Up`), `Alt+Tab`, Show Desktop corner, one-click Light/Dark & `EN / ने` tray toggles, **Ultra-Lite Mode**, **Task Manager**, **HIMAL App Store**, and approx. **BS (Bikram Sambat)** year display.
- **CI & Docs:** `.github/workflows/windows-tauri.yml` (`windows-latest`), `docs/RUST_COMPONENTS.md`, and `docs/WINDOWS_TAURI_PACKAGING.md`.

## [0.3.0] - 2026-12-23

### Added
- **HIMAL OS Desktop Environment (`desktop/`)**: Complete Windows 7 Classic × Fluent Design × Glass Hybrid desktop with zero external runtime dependencies.
  - Window manager with drag, resize, minimize, maximize/restore, close, z-order focus, and taskbar switching.
  - Dual-pane Start Menu with live app search (`Ctrl+K`), user profile section, and quick shortcuts.
  - Taskbar with pinned/running indicators, system tray clock/calendar popover, and notifications center.
  - Desktop icons, right-click context menu, and all 24 Nepal/Himalayan wallpapers from `branding/wallpapers/`.
  - **12 Built-in Applications**: File Manager, Settings Center (24 sections), System Monitor (live OS metrics), Text Editor, Calculator, Calendar, Clock (with Stopwatch), Image Viewer, Safe Terminal, Notes, App Launcher, and About HIMAL OS.
  - Persistent settings store with atomic writes, corruption recovery, and SHA-256 verified backup/restore.
  - Automated API & security integration test suite (`node --test`).
- **CI/CD**: Added `.github/workflows/ci.yml` for automated syntax checks and integration tests.
- **Documentation**: Added `SECURITY.md` and `CHANGELOG.md`.

### Fixed
- Fixed version drift in `scripts/build-iso.sh` so it reads directly from `VERSION` instead of hardcoding `0.1.0`.

## [0.2.1-alpha]
- HIMAL settings, Windows wizard, curated app page, Debian 12 + Xfce 4.18 live-build ISO configuration.
