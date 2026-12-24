# Roadmap

- [x] Free Debian 12 + Xfce 4.18 Linux-based HIMAL OS project
- [x] Classic Windows 7-style desktop layout/config + 24 Nepal/Himalayan wallpapers
- [x] HIMAL OS Desktop environment (`desktop/`) with 14 built-in apps, Aero Snap, Ultra-Lite Mode, EN/ने toggle
- [x] Calamares installer sequence fixed (`initramfs`, `grubcfg`, `removeuser`)
- [x] `VERSION` single source of truth across `build-iso.sh`, `/etc/os-release`, and `/etc/issue`
- [x] LightDM static live-user autologin removed; `i386` multiarch enabled for Wine32
- [x] CI workflows (`ci.yml`, `build-iso.yml` with BIOS/UEFI QEMU assertions, `windows-tauri.yml`)
- [x] Release `v0.3.1` published with automated ISO & Windows portable builds
- [ ] Full automated Calamares virtual-disk install + reboot test in CI
- [ ] Real-hardware certification (Wi-Fi, Bluetooth, audio, GPU, USB boot)
- [ ] Idle RAM, boot time, and ISO size before/after benchmark report
- [ ] Native Tauri 2 Windows `.exe`/`.msi` installer with Authenticode code signing
