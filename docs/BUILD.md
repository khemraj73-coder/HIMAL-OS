# Build Guide

Build on Debian/Ubuntu (or WSL2 Debian) with sudo.

```bash
sudo ./scripts/bootstrap.sh
./scripts/qa-smoke.sh
sudo ./scripts/build-iso.sh
./scripts/test-qemu.sh out/himal-os-0.5.0-alpha-amd64.iso
```

Output: `out/himal-os-<VERSION>-amd64.iso` (version comes from the `VERSION` file)

Daily release:
- `.github/workflows/build-iso.yml` runs every day at 02:00 UTC.
- It bumps the patch version with `scripts/daily-bump.sh`, builds the ISO, and publishes it as a GitHub Release.
- Run it manually from Actions → **Daily ISO Release** → Run workflow.

Notes:
- First build downloads packages and takes time.
- `wine`/i386 support needs i386 architecture (bootstrap enables it).
- GitHub Actions workflow also builds ISO (`.github/workflows/build-iso.yml`).
