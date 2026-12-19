# HIMAL OS

**Light as Windows 7. Ready like Windows 11.**

HIMAL OS is an open-source operating system project aimed at delivering a familiar, lightweight desktop experience with the hardware and software support people expect from a modern OS.

> Status: **Early concept / project bootstrap**. This repository currently defines the vision, architecture direction, and roadmap for HIMAL OS.

## Why HIMAL OS

Many PCs still work well but feel slow on heavy modern systems. HIMAL OS aims to bring back the speed and simplicity of the Windows 7 era while supporting modern hardware, security expectations, and everyday applications.

## Goals

- **Lightweight**: fast boot, low idle RAM/CPU use, responsive on older hardware.
- **Familiar desktop**: clean, classic desktop workflow inspired by Windows 7 simplicity.
- **Modern compatibility**: support for current hardware, file systems, networking, and app ecosystems.
- **Secure by default**: sensible security model, updates, and signed releases.
- **Practical**: easy installer, drivers, and everyday usability.

## Target Experience

| Area | HIMAL OS target |
|---|---|
| Feel | Simple, fast, no clutter |
| UI | Classic desktop (taskbar, start menu, system tray, file manager) |
| Performance | Usable on low-end/older PCs |
| Hardware | UEFI boot, modern GPUs/Wi-Fi/Bluetooth/storage where possible |
| Apps | Modern browser, office, media, and developer tools |
| Updates | Reliable system and app updates |

## Planned Technical Direction

The project is being bootstrapped with a pragmatic, Linux-based foundation to reach real hardware/app compatibility quickly, while keeping room for custom components.

- **Base**: Linux kernel + curated userspace
- **Display**: Wayland (with X11 compatibility layer for legacy apps)
- **Packaging**: native packages + Flatpak/AppImage support
- **Installer**: graphical installer for everyday users
- **Desktop shell**: custom lightweight HIMAL desktop environment

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for details.

## Repository Layout

```text
HIMAL-OS/
├── branding/      # Name, logo, visual identity
├── desktop/       # Desktop shell, themes, UI components
├── docs/          # Vision, architecture, roadmap, build notes
├── installer/     # Installer and first-boot experience
├── kernel/        # Kernel configs/patches (as the project evolves)
├── packages/      # Package definitions and app selections
├── scripts/       # Build and development scripts
└── system/        # Base system configuration and services
```

## Roadmap (High Level)

1. **Foundation** - define specs, branding, repo structure, build host setup.
2. **Bootable base** - minimal bootable image with kernel + init + shell.
3. **Desktop MVP** - taskbar, start menu, file manager, settings, network.
4. **Hardware & drivers** - graphics, Wi-Fi, audio, Bluetooth, power management.
5. **App support** - browser, media codecs, Flatpak/AppImage, common apps.
6. **Installer & release** - stable ISO, updater, docs.

Full roadmap: [docs/ROADMAP.md](docs/ROADMAP.md).

## Contributing

HIMAL OS is at the beginning. Contributions are welcome in design, documentation, packaging, desktop UI, and system engineering.

- Read [CONTRIBUTING.md](CONTRIBUTING.md)
- Check the roadmap and open an issue before large changes

## License

This repository is licensed under the [MIT License](LICENSE). Individual components added later may carry their own compatible licenses.

## Name

**HIMAL** (हिमाल) means mountain range in Nepali - a nod to strength, stability, and roots.
