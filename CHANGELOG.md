# Changelog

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
