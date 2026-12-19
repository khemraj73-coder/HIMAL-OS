# HIMAL OS Vision

## One-line vision

A lightweight, familiar desktop OS that feels as fast and simple as Windows 7, with the hardware and application support expected from a modern Windows 11-era system.

## Problem

- Modern operating systems often feel heavy on modest hardware.
- Older systems were light, but lack modern driver, security, and app support.
- Users want a simple desktop without giving up modern compatibility.

## Product Principles

1. **Light first** - every default service and UI choice must justify its cost.
2. **Familiar, not flashy** - classic desktop patterns over visual noise.
3. **Works on real hardware** - install, boot, connect, browse, work.
4. **Modern compatibility** - current web, media, peripherals, and file formats.
5. **Transparent & open** - open development, clear decisions, reproducible builds.

## What "Windows 7 light" means (target)

- Fast boot and login on modest hardware.
- Low idle memory footprint.
- Responsive windowing and file management.
- Classic taskbar/start-menu mental model.
- No forced bloat or unnecessary background load.

## What "Windows 11-like support" means (target)

- UEFI boot support (and legacy BIOS where feasible).
- Modern CPU/GPU/Wi-Fi/Bluetooth/audio support through up-to-date drivers.
- Modern browser and web app compatibility.
- Common media codecs and peripherals (USB, printers, webcams).
- Flatpak/AppImage support for modern desktop apps.
- Security baseline: updates, firewall, disk encryption option, secure boot path.

## Non-goals (for now)

- Windows binary compatibility as a primary milestone (may be explored later via compatibility layers).
- Chasing every visual effect; performance and clarity come first.
- Lock-in or telemetry-heavy defaults.

## Success Criteria (v1)

- Boots on common UEFI hardware.
- Runs smoothly on 4 GB RAM class machines (and acceptably on 2 GB where possible).
- Connects to Wi-Fi, plays media, browses the modern web.
- Installs via a graphical installer in under 20 minutes on typical hardware.
- Provides a stable, familiar desktop for daily basic use.
