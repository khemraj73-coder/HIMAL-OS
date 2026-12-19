# HIMAL OS

**Light as Windows 7. Ready like Windows 11.**

HIMAL OS is an open-source desktop operating system project aimed at a familiar, lightweight experience with the hardware and app support people expect from a modern OS.

> Status: **v0.1 Alpha (ISO build passing in CI)**. The repo includes the vision, architecture decisions, a Debian live-build image config, branding, desktop defaults, and a CI-built ISO artifact. Boot/hardware validation is still pending.

## Why HIMAL OS

Many PCs still work well but feel slow on heavy modern systems. HIMAL OS brings back the speed and simplicity of the Windows 7 era while supporting modern hardware, security expectations, and everyday applications.

## Goals

- **Lightweight**: fast boot, low idle RAM/CPU use, responsive on older hardware.
- **Familiar desktop**: classic workflow (taskbar, start menu, tray, file manager).
- **Modern compatibility**: current hardware, networking, browsers, codecs, Flatpak/AppImage.
- **Secure by default**: firewall, updates, optional disk encryption, signed-release path.
- **Practical**: graphical installer and everyday usability.

## What "Win7 light / Win11 support" means

| Area | Target |
|---|---|
| Feel | Simple, fast, no clutter |
| UI | Classic desktop layout (Win7-inspired) |
| Performance | Usable on 4 GB RAM class machines (2 GB target where possible) |
| Boot | UEFI + legacy BIOS fallback (x86_64) |
| Hardware | Modern Wi-Fi/Bluetooth/audio/GPU via Linux drivers |
| Apps | Firefox, media codecs, Flatpak/AppImage, office/PDF tools |
| Files | ext4 default + NTFS/exFAT interoperability |

## Technical Direction (v0.1)

- **Base**: Debian 12 (bookworm) + Linux kernel (see [docs/DECISIONS.md](docs/DECISIONS.md))
- **Build**: Debian `live-build` (reproducible ISO scaffold)
- **Desktop MVP**: Xfce 4.18 themed for a Windows 7-like layout (HIMAL Shell planned post-v0.1)
- **Display**: X11/Xfce session now; Wayland path evaluated post-MVP
- **Packaging**: Debian packages + Flatpak + AppImage
- **Installer**: Calamares

Details: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)

## Repository Layout

```text
HIMAL-OS/
├── branding/      # Logo, palette, identity
├── build/         # live-build config (package lists, hooks, includes)
├── desktop/       # Desktop layout spec + UI mockup
├── docs/          # Vision, architecture, decisions, roadmap, build
├── installer/     # Installer notes/config (Calamares)
├── kernel/        # Kernel config/patch notes
├── packages/      # Package/app selection notes
├── scripts/       # bootstrap/build/test scripts
└── system/        # Base system config
```

## Quick Start (build an ISO)

> Requires a Debian/Ubuntu Linux host (or WSL2 Debian). Building is not supported natively on Windows.

```bash
git clone https://github.com/khemraj73-coder/HIMAL-OS.git
cd HIMAL-OS
sudo ./scripts/bootstrap.sh
sudo ./scripts/build-iso.sh
```

Test the built ISO in QEMU:

```bash
./scripts/test-qemu.sh out/himal-os-0.1.0-amd64.iso
```

You can also build via GitHub Actions: **Actions → Build ISO → Run workflow** (or push a `v*` tag). The ISO is uploaded as a workflow artifact.

## Desktop Mockup

Open `desktop/mockup/index.html` in a browser to see the HIMAL desktop concept.

## Roadmap

- [x] Project vision and repository bootstrap
- [x] Base-system decision (Debian stable + live-build)
- [x] Initial build scaffold and package selection
- [x] Branding and desktop concept
- [ ] Build and boot first ISO on QEMU
- [ ] Hardware testing (Wi-Fi/GPU/audio/suspend)
- [ ] HIMAL theme/panel defaults
- [ ] Installer branding and first-boot setup
- [ ] v0.1 Alpha ISO release

Full roadmap: [docs/ROADMAP.md](docs/ROADMAP.md)

## Contributing

Contributions are welcome (build, packaging, desktop theming, hardware testing, docs).

- Read [CONTRIBUTING.md](CONTRIBUTING.md)
- Open an issue before large changes

## License

[MIT License](LICENSE). Components added later may carry their own compatible licenses.

## Name

**HIMAL** (हिमाल) means mountain range in Nepali - strength, stability, and roots.
