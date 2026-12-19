#!/usr/bin/env bash
set -euo pipefail

# HIMAL OS build host bootstrap (Debian/Ubuntu)
# Run with sudo on a Debian/Ubuntu host or WSL2.

if [ "${EUID:-$(id -u)}" -ne 0 ]; then
  echo "Please run as root (sudo ./scripts/bootstrap.sh)"
  exit 1
fi

apt-get update
apt-get install -y \
  live-build \
  debootstrap \
  squashfs-tools \
  xorriso \
  isolinux \
  syslinux-efi \
  grub-pc-bin \
  grub-efi-amd64-bin \
  grub-efi-ia32-bin \
  mtools \
  dosfstools \
  qemu-system-x86 \
  qemu-utils \
  git \
  curl \
  ca-certificates

echo "Bootstrap complete. Next: ./scripts/build-iso.sh"
