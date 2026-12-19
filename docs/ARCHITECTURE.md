# HIMAL OS Architecture (Draft)

> This is an initial direction document. Decisions will be validated with prototypes.

## 1. Base System

**Chosen direction (bootstrap): Linux-based.**

Reason: a Linux base gives immediate access to modern hardware drivers, filesystems, networking, and application ecosystems, making the "modern support" goal realistic while we focus on a lightweight, familiar desktop experience.

Core pieces:
- Linux kernel (LTS-focused config, trimmed for desktop use)
- systemd or a lighter init (to be evaluated against boot/memory goals)
- Core userspace (GNU + essential utilities)
- Firmware and driver bundles for common hardware

## 2. Desktop Layer

A custom lightweight desktop shell ("HIMAL Desktop") with Windows 7-like workflow:
- Panel/taskbar with running apps and system tray
- Start menu / app launcher
- File manager
- Settings center
- Notification area
- Light theme by default, classic layout

Display stack:
- Wayland session as default target
- XWayland for legacy X11 apps

## 3. Package & App Strategy

- Native base packages for the core OS.
- Flatpak support for sandboxed modern apps.
- AppImage support for portable apps.
- Curated default app set: browser, file manager, media player, text editor, terminal, archive tool.

## 4. Hardware Support Targets

- Boot: UEFI (x86_64 first), Secure Boot path planned.
- Storage: NVMe, SATA, USB, ext4/btrfs (to be finalized).
- Graphics: Intel/AMD open drivers; NVIDIA via common driver options.
- Networking: Ethernet, Wi-Fi, Bluetooth.
- Power: laptop battery/brightness/suspend basics.

## 5. Security & Updates

- User accounts with least privilege.
- Firewall enabled by default.
- Optional full-disk encryption at install.
- Signed update mechanism (design TBD).
- Minimal default attack surface (few always-on services).

## 6. Build & Release

- Reproducible image build scripts.
- CI-built bootable ISO images.
- Versioned releases with checksums.

## 7. Open Decisions

- Base distro lineage (independent from scratch vs. Debian/Arch/minimal base).
- Init system choice (systemd vs. lighter alternative) based on measured boot/RAM.
- Default filesystem (ext4 vs. btrfs).
- Desktop toolkit (GTK/Qt/custom) for the HIMAL shell.

Decisions will be recorded in `docs/` as ADR-style notes as the project matures.
