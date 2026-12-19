# Release Process (v0.1)

## Build

1. Trigger the **Build ISO** GitHub Actions workflow (or build locally on Debian/WSL2).
2. Download the ISO artifact from Actions.
3. Test in QEMU: `./scripts/test-qemu.sh <iso>`.
4. Smoke test: boot, install, Wi-Fi, audio, browser, media, file manager.

## Publish

1. Create a git tag: `v0.1.0-alpha`.
2. Push tag to GitHub (triggers build workflow).
3. Create a GitHub Release and attach:
   - `himal-os-<version>-amd64.iso`
   - SHA256 checksum file
   - release notes (known issues, tested hardware)

## Release checklist

- [ ] ISO boots (UEFI and BIOS)
- [ ] Installer completes
- [ ] Desktop loads with HIMAL defaults
- [ ] Network/audio/browser work
- [ ] Checksums published
