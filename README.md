<p align="center">
  <img src="branding/logo.svg" alt="HIMAL OS" width="120">
</p>

<h1 align="center">HIMAL OS</h1>
<p align="center"><b>हल्का, छिटो र नेपाली-तयार डेस्कटप अपरेटिङ सिस्टम</b><br>
A light, fast, Nepali-ready desktop OS based on Debian 12</p>

<p align="center">
  <a href="https://github.com/khemraj73-coder/HIMAL-OS/releases/latest"><img alt="release" src="https://img.shields.io/github/v/release/khemraj73-coder/HIMAL-OS?label=release"></a>
  <img alt="platform" src="https://img.shields.io/badge/platform-x86__64%20PC-1f6fb2">
  <img alt="base" src="https://img.shields.io/badge/base-Debian%2012-a80030">
  <a href="https://github.com/khemraj73-coder/HIMAL-OS/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/khemraj73-coder/HIMAL-OS/actions/workflows/ci.yml/badge.svg"></a>
  <img alt="license" src="https://img.shields.io/badge/license-source--available-555">
</p>

<!-- version --> **Version 0.5.0**

## के हो? / What is it?
HIMAL OS is a Debian 12 (bookworm) live/installable desktop built with `live-build`: Xfce with a familiar Windows-7 style layout,
Nepali locale, fonts and keyboard, fast defaults for older PCs (zram, earlyoom, tlp), UFW firewall on by default,
and a set of offline HIMAL apps and tools.

| Welcome | About | Update popup (mobile width) |
|---|---|---|
| ![Welcome](docs/screenshots/welcome.png) | ![About](docs/screenshots/about.png) | ![Update](docs/screenshots/update-popup-mobile.png) |

## Features
- **HIMAL apps (offline, no CDN):** Welcome with setup checklist, premium About, हिमाल पात्रो (BS/AD), Notes, To-Do, Timer/Stopwatch, Shortcuts — backups via JSON export/import
- **Updates:** every HIMAL app checks GitHub Releases in the background (never blocks start-up, silent offline) and shows *Update now / Later / Skip this version*
- **`himal-update`:** apt + Flatpak + firmware updates; `--self-update` downloads the `himal-os-tools` package, verifies **SHA-256**, installs it, keeps the previous package for `--rollback`, and logs `--history`
- **System tools:** backup/restore, cleanup, hardware report, driver check, power mode, firewall, default apps, USB writer, Windows app runner (Wine, best effort)
- **Installer:** Calamares with HIMAL branding, UEFI + Secure Boot (shim + signed GRUB)
- **Responsive:** every HIMAL page is tested at 360, 412, 768 and 1366 px wide without horizontal scrolling

## Download / Install
From the [latest release](https://github.com/khemraj73-coder/HIMAL-OS/releases/latest):

| File | Use |
|---|---|
| `himal-os-tools_<version>_all.deb` | HIMAL apps and tools for HIMAL OS, Debian 12 or Ubuntu 22.04+: `sudo apt install ./himal-os-tools_<version>_all.deb` |
| `himal-os-<version>-amd64.iso` | Full OS image, attached when the ISO build succeeds and fits GitHub's 2 GB limit. Write it to USB with `himal-usb-writer`, balenaEtcher or Rufus |
| `SHA256SUMS` | Verify: `sha256sum -c SHA256SUMS --ignore-missing` |

Already on HIMAL OS? Run `himal-update --self-update`.

**System requirements (ISO):** 64-bit x86 PC, 2 GB RAM (4 GB recommended), 20 GB disk, UEFI or legacy BIOS.

## Architecture
```
build/config/            Debian live-build config (package lists, hooks, includes.chroot)
  includes.chroot/usr/local/bin/   HIMAL tools (bash)
  includes.chroot/usr/share/himal/ HIMAL apps (HTML/JS, offline) + common/ runtime (update check, theme, data backup)
scripts/                 build-iso.sh, build-deb.sh, set-version.sh, qa-smoke.sh
tests/                   unit (node), himal-update integration (bash), UI (Playwright)
.github/workflows/       ci.yml (every PR/push), release.yml (tags), build-iso.yml (manual ISO)
```
Build locally: `sudo ./scripts/bootstrap.sh && sudo ./scripts/build-iso.sh` (ISO) or `./scripts/build-deb.sh` (package). See [docs/BUILD.md](docs/BUILD.md).

## Release history
See [CHANGELOG.md](CHANGELOG.md) and [Releases](https://github.com/khemraj73-coder/HIMAL-OS/releases).

## Security
No telemetry and no account. The only network request HIMAL apps make on their own is the public GitHub Releases API.
Updates are verified with SHA-256 before installing. Report security problems privately to Khemraj73@gmail.com.

## License
Copyright (c) 2026 Khemraj Bhattarai. All rights reserved. Source-available proprietary license — see [LICENSE](LICENSE).
Debian and other third-party components keep their own licenses — see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
Releases before v0.5.0 were published under the MIT License.

---
<p align="center">
<b>Khemraj Bhattarai</b><br>
KRB — Developer • Builder • Innovator<br>
AI-powered software builder passionate about creating innovative applications, smart solutions, and open-source projects.<br>
🚀 Dream • Code • Build • Share.<br>
📧 Khemraj73@gmail.com · 💻 GitHub: <a href="https://github.com/Khemraj73-coder">@Khemraj73-coder</a><br>
<i>Turning Ideas into Digital Reality.</i>
</p>
