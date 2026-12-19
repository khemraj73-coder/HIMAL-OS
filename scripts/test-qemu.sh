#!/usr/bin/env bash
set -euo pipefail

ISO="${1:-}"
if [ -z "$ISO" ]; then
  echo "Usage: ./scripts/test-qemu.sh path/to/himal-os.iso"
  exit 1
fi

if [ ! -f "$ISO" ]; then
  echo "ISO not found: $ISO" >&2
  exit 1
fi

qemu-system-x86_64 \
  -m 2048 \
  -smp 2 \
  -cdrom "$ISO" \
  -boot d \
  -enable-kvm \
  -vga virtio \
  -usb -device usb-tablet
