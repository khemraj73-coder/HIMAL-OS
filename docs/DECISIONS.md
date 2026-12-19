# Architecture Decisions

## ADR-001: Base system for v0.1

- **Status**: Accepted (bootstrap)
- **Date**: 2026-12-20

### Context

HIMAL OS needs to be lightweight (Windows 7 feel) while supporting modern hardware/apps (Windows 11 era). Building a kernel+userspace from scratch would delay hardware/app support by years.

### Decision

Use **Debian Stable (bookworm, 12.x) as the base** for v0.1 images, built with `live-build`.

- Linux kernel from Debian stable (with backports option for newer hardware).
- Minimal userspace, curated package set.
- Xfce 4.18 as the **desktop MVP**, themed/configured for a Windows 7-like layout (classic taskbar, start menu, system tray, familiar file manager).
- HIMAL Shell (custom desktop shell) is a post-v0.1 goal once the base is stable.

### Why

- Debian stable gives broad driver coverage, security updates, and huge package ecosystem.
- Xfce is lightweight, mature, and highly themeable - fits the "light as Win7" goal now.
- live-build provides reproducible image builds.

### Consequences

- We inherit Debian's release cadence for the base; HIMAL-specific configs/packages live on top.
- Some components will be Debian packages rather than custom-built in early releases.
- We must keep default services minimal to hit performance targets.

## ADR-002: Target platform

- **Status**: Accepted
- **Date**: 2026-12-20

- v0.1 target: **x86_64 (amd64)**, UEFI boot with legacy BIOS fallback.
- ARM64 considered after x86_64 MVP is stable.

## ADR-003: Default apps / compatibility

- **Status**: Accepted
- **Date**: 2026-12-20

- Browser: Firefox ESR (modern web support).
- Package formats: Debian packages + Flatpak + AppImage.
- Media codecs: `ffmpeg`/gstreamer stack.
- Filesystems: ext4 default; NTFS/exFAT read-write support for interoperability.
