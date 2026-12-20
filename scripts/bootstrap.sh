#!/usr/bin/env bash
set -euo pipefail
if [ "${EUID:-$(id -u)}" -ne 0 ]; then
  echo "Run as root: sudo ./scripts/bootstrap.sh"; exit 1
fi
dpkg --add-architecture i386 || true
apt-get update
apt-get install -y \
  live-build debootstrap squashfs-tools xorriso isolinux syslinux-efi \
  grub-pc-bin grub-efi-amd64-bin grub-efi-ia32-bin mtools dosfstools \
  qemu-system-x86 qemu-utils git curl ca-certificates
echo "Bootstrap complete."
