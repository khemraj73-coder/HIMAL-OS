# HIMAL OS Build (v0.1 scaffold)

This directory contains the Debian `live-build` configuration for building a HIMAL OS ISO.

## Host requirements

- Debian 12 / Ubuntu 22.04+ (or WSL2 Debian)
- `sudo` access
- ~10 GB free disk

## Build

```bash
sudo ./scripts/bootstrap.sh
sudo ./scripts/build-iso.sh
```

The output ISO will be placed in `out/`.

## Test in QEMU

```bash
./scripts/test-qemu.sh out/himal-os-0.1.0-amd64.iso
```

## Layout

- `build/config/package-lists/` - package selections
- `build/config/hooks/normal/` - chroot hooks (branding, defaults)
- `build/config/includes.chroot/` - files copied into the live system
- `scripts/` - build/test helpers

> Note: Building requires a Linux host. On Windows, use WSL2 (Debian).
