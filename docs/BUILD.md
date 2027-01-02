# Build Guide

Build on Debian 12 (bookworm) or WSL2 Debian 12 with sudo.

```bash
sudo ./scripts/bootstrap.sh
./scripts/qa-smoke.sh
sudo ./scripts/build-iso.sh
./scripts/test-qemu.sh out/himal-os-<VERSION>-amd64.iso
```

Output:
- `out/himal-os-<VERSION>-amd64.iso`
- `out/himal-os-<VERSION>-amd64.iso.sha256`
- `out/*.contents` / `out/*.packages` (build metadata, when produced)

The version comes from the `VERSION` file. `HIMAL_VERSION` can override it for a build.

What the ISO contains:
- Live XFCE desktop (bookworm, `iso-hybrid`: BIOS + UEFI boot).
- UEFI Secure Boot support (`shim-signed` + `grub-efi-amd64-signed` in the image).
- Calamares installer with HIMAL branding (`/usr/local/bin/himal-installer`).
- Boot options: Nepal timezone (`Asia/Kathmandu`), `en_US.UTF-8` locale, serial console `ttyS0` (used by the QEMU smoke test).
- No Debian Installer (d-i); Calamares is the only installer.

Host tools installed by `scripts/bootstrap.sh`:
`live-build debootstrap squashfs-tools xorriso isolinux syslinux-common syslinux-efi syslinux-utils grub-common grub-pc-bin grub-efi-amd64-bin grub-efi-ia32-bin mtools dosfstools parted cpio file librsvg2-bin apt-utils qemu-system-x86`.

ISO build and releases:
- `Build ISO` is started by hand (Actions → Build ISO → Run workflow). It runs `scripts/qa-smoke.sh`, builds the ISO, runs a best-effort QEMU boot test, uploads the artifact and, when asked, attaches the ISO (≤ 2 GB) to the existing release `v<version>`. Releases themselves are made by `release.yml` when a `v*` tag is pushed; set the version first with `scripts/set-version.sh`.

Notes:
- First build downloads packages and takes time (30-60+ minutes on 2 cores).
- The squashfs uses `xz` compression. GitHub Release assets have a 2 GB limit. If the ISO is larger than 2000 MB it is not attached to the release (it stays available as a workflow artifact for 14 days); `build-iso.sh` prints a warning when the ISO is larger than 2000 MB.
- If the Windows 7 theme clone fails during build, the hook falls back to `Greybird` + `elementary-xfce` themes.
- QEMU boot test looks for the serial console boot marker (`login:`) in `qemu-boot.log`. It is informational only.
- `wine`/i386 support needs the i386 architecture (bootstrap enables it).
