#!/usr/bin/env bash
set -euo pipefail
if [ "${EUID:-$(id -u)}" -ne 0 ]; then
  echo "Run as root: sudo ./scripts/bootstrap.sh"; exit 1
fi
dpkg --add-architecture i386 || true
apt-get update
apt-get install -y --no-install-recommends \
  live-build debootstrap squashfs-tools xorriso \
  isolinux syslinux-common syslinux-efi syslinux-utils \
  grub-common grub-pc-bin grub-efi-amd64-bin grub-efi-ia32-bin \
  mtools dosfstools parted cpio file librsvg2-bin apt-utils \
  qemu-system-x86 qemu-utils git curl ca-certificates python3
echo "Bootstrap complete."
