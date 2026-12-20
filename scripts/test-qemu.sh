#!/usr/bin/env bash
set -euo pipefail
ISO="${1:-}"
if [ -z "$ISO" ]; then echo "Usage: ./scripts/test-qemu.sh path/to.iso"; exit 1; fi
[ -f "$ISO" ] || { echo "ISO not found: $ISO"; exit 1; }
qemu-system-x86_64 -m 3072 -smp 2 -cdrom "$ISO" -boot d -enable-kvm -vga virtio -usb -device usb-tablet
