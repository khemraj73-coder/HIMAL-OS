#!/usr/bin/env bash
set -euo pipefail

# Build HIMAL OS amd64 live ISO using Debian live-build.

if [ "${EUID:-$(id -u)}" -ne 0 ]; then
  echo "Please run as root (sudo ./scripts/build-iso.sh)"
  exit 1
fi

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILD_DIR="$ROOT_DIR/build"
OUT_DIR="$ROOT_DIR/out"
VERSION="${HIMAL_VERSION:-0.1.0}"
ARCH="${HIMAL_ARCH:-amd64}"

mkdir -p "$OUT_DIR"
cd "$BUILD_DIR"

# Clean previous build artifacts (keeps config/)
lb clean --purge || true

lb config \
  --mode debian \
  --distribution bookworm \
  --architectures "$ARCH" \
  --archive-areas "main contrib non-free non-free-firmware" \
  --binary-images iso-hybrid \
  --bootappend-live "boot=live components quiet splash username=himal hostname=himal" \
  --debian-installer live \
  --firmware-binary true \
  --firmware-chroot true \
  --iso-application "HIMAL OS" \
  --iso-publisher "HIMAL OS Project" \
  --iso-volume "HIMAL-OS-${VERSION}-${ARCH}" \
  --image-name "himal-os-${VERSION}-${ARCH}" \
  --checksums sha256 \
  --apt-recommends false \
  --memtest none

lb build

ISO_PATH="$(ls -1 "$BUILD_DIR"/*.iso 2>/dev/null | head -n 1 || true)"
if [ -z "$ISO_PATH" ]; then
  echo "Build finished but no ISO found in $BUILD_DIR" >&2
  exit 1
fi

cp -f "$ISO_PATH" "$OUT_DIR/"
if [ -f "$BUILD_DIR"/*.sha256 ]; then
  cp -f "$BUILD_DIR"/*.sha256 "$OUT_DIR/"
fi

echo "Built: $OUT_DIR/$(basename "$ISO_PATH")"
