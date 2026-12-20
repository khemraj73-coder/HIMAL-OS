# Build Guide

Build on Debian/Ubuntu (or WSL2 Debian) with sudo.

```bash
sudo ./scripts/bootstrap.sh
sudo ./scripts/build-iso.sh
./scripts/test-qemu.sh out/himal-os-0.1.0-amd64.iso
```

Output: `out/himal-os-0.1.0-amd64.iso`

Notes:
- First build downloads packages and takes time.
- `wine`/i386 support needs i386 architecture (bootstrap enables it).
- GitHub Actions workflow also builds ISO (`.github/workflows/build-iso.yml`).
