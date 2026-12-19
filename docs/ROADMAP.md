# HIMAL OS Roadmap

This roadmap tracks project milestones. Items marked `[x]` are completed in this repository; real-world validation (boot/hardware testing) is tracked via issues/releases.

## Milestone 0 - Bootstrap

- [x] Project name and vision
- [x] Initial repository structure
- [x] Base system decision (Debian 12 + live-build, Xfce MVP)
- [x] Build environment/bootstrap scripts
- [x] Branding (logo, palette, wallpaper)
- [x] Desktop concept (layout spec + mockup)

## Milestone 1 - Bootable Base

- [x] Live-build config scaffold (packages, hooks, includes)
- [x] CI workflow to build ISO on GitHub Actions
- [ ] First successful ISO build (CI or local Debian host)
- [ ] Boot validation on QEMU/VirtualBox
- [ ] Install validation (Calamares)

## Milestone 2 - Desktop MVP

- [x] Default Xfce layout config (Win7-style panel/menu)
- [x] Default theme/icon/font selections
- [x] Default wallpaper and branding assets
- [ ] Verify desktop session on built image
- [ ] Refine panel/menu/apps defaults from testing

## Milestone 3 - Hardware & Connectivity

- [x] Firmware packages included (Wi-Fi/GPU/microcode)
- [x] NetworkManager/Bluetooth enabled
- [ ] Real hardware test matrix (Wi-Fi, audio, GPU, suspend)
- [ ] NVIDIA/extra driver guidance

## Milestone 4 - Everyday Apps & Compatibility

- [x] Browser/media/archive/PDF tools selected
- [x] Flatpak + AppImage support included
- [x] NTFS/exFAT support included
- [ ] Validate codecs, printers, scanners on real installs

## Milestone 5 - Installer & Release

- [x] Calamares installer package/config scaffold
- [x] Release/checksum process in build script
- [ ] Branded installer slideshow/assets finalized
- [ ] v0.1 Alpha ISO published on GitHub Releases

## Definition of "v0.1 Alpha"

A user can install HIMAL OS on common x86_64 hardware, connect to Wi-Fi, open a modern browser, play media, and manage files comfortably on a low-spec machine.
