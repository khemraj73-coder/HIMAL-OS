# Build Guide

HIMAL OS v0.1 uses Debian `live-build` to produce a bootable ISO.

## Requirements

- Debian 12 / Ubuntu 22.04+ host (or WSL2 Debian on Windows)
- sudo access
- ~10 GB free disk space
- Internet connection

## Build

```bash
git clone https://github.com/khemraj73-coder/HIMAL-OS.git
cd HIMAL-OS
sudo ./scripts/bootstrap.sh
sudo ./scripts/build-iso.sh
```

Output:

- `out/himal-os-0.1.0-amd64.iso`
- `out/*.sha256`

## Test (QEMU)

```bash
./scripts/test-qemu.sh out/himal-os-0.1.0-amd64.iso
```

## Customize

- Packages: `build/config/package-lists/*.list.chroot`
- Branding/system files: `build/config/includes.chroot/`
- Hooks: `build/config/hooks/normal/`
- Version: set `HIMAL_VERSION` env var before building

## Notes

- First build downloads Debian packages and can take a while.
- Build on a real Linux filesystem for best results (WSL2 works; avoid building inside a Windows-mounted path for performance).
- This is an alpha scaffold; hardware validation is tracked in [HARDWARE_SUPPORT.md](HARDWARE_SUPPORT.md).
