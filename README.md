# HIMAL OS

**Free OS. Windows 7 look. Modern support.**

HIMAL OS is a free, open-source desktop operating system project with a familiar Windows 7-style interface and modern hardware/app support.  
Built to be lightweight, simple, and usable for everyone.

- ✅ Completely free
- ✅ No key / no activation / no crack
- ✅ Windows 7-style familiar desktop
- ✅ Modern drivers, apps, Wi-Fi, Bluetooth, sound, USB support
- ✅ Windows app compatibility (Wine, best-effort)

> Status: **v0.2.1 Alpha (ISO builds green; release assets being finalized)**

## Why

Windows 7 feel is simple and fast. HIMAL OS keeps that feel, but uses a modern Linux base so you get current hardware support and apps without licensing/activation.

## What you get

| Goal | HIMAL OS |
|---|---|
| Cost | Free / open-source |
| Activation | Not required |
| Look | Windows 7-style desktop (panel, Start menu, window buttons, icons/theme) |
| Performance | Lightweight + fast boot (Xfce, zram, minimal services) |
| Apps | Firefox, VLC, file manager, PDF/tools, Flatpak/AppImage |
| Windows apps | Wine + Winetricks (best-effort compatibility) |
| App Store | **HIMAL App Store** (Flatpak/Flathub catalog) |
| Hardware | Preinstalled drivers/firmware (Wi-Fi, Bluetooth, sound, USB, NVMe, GPU) |
| Install | Calamares graphical installer (easy/fast) |

## Tech (v0.1)

- Base: Debian 12 (bookworm)
- Desktop: Xfce 4.18 (Win7-style layout/theme)
- Build: `live-build`
- Installer: Calamares
- Formats: `.deb` + Flatpak + AppImage

## Build ISO

```bash
git clone https://github.com/khemraj73-coder/HIMAL-OS.git
cd HIMAL-OS
sudo ./scripts/bootstrap.sh
sudo ./scripts/build-iso.sh
```

Or use GitHub Actions: **Actions → Build ISO → Run workflow**.

## Test

```bash
./scripts/test-qemu.sh out/himal-os-0.1.0-amd64.iso
```

## Docs

- [docs/VISION.md](docs/VISION.md)
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)
- [docs/BUILD.md](docs/BUILD.md)
- [docs/ROADMAP.md](docs/ROADMAP.md)
- [docs/LIMITATIONS.md](docs/LIMITATIONS.md)

## Credits

**Designed & Developed by Khemraj Bhattarai**  
Email: khemraj73@gmail.com  
Made in Nepal • For Everyone

## License

MIT (repo). Linux/components include their own open-source licenses.
