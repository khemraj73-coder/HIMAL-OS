#!/usr/bin/env bash
set -euo pipefail
if [ "${EUID:-$(id -u)}" -ne 0 ]; then
  echo "Run as root: sudo ./scripts/build-iso.sh"; exit 1
fi
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILD_DIR="$ROOT_DIR/build"
OUT_DIR="$ROOT_DIR/out"
VERSION="${HIMAL_VERSION:-$(cat "$ROOT_DIR/VERSION" 2>/dev/null | tr -d '[:space:]' || echo 0.3.0)}"
ARCH="${HIMAL_ARCH:-amd64}"

mkdir -p "$OUT_DIR" "$BUILD_DIR/config/includes.chroot/etc"
printf '%s\n' "$VERSION" > "$BUILD_DIR/config/includes.chroot/etc/himal-version"
cd "$BUILD_DIR"
lb clean --purge || true

lb config \
  --mode debian \
  --distribution bookworm \
  --architectures "$ARCH" \
  --archive-areas "main contrib non-free non-free-firmware" \
  --binary-images iso-hybrid \
  --bootappend-live "boot=live components quiet splash username=himal hostname=himalos" \
  --debian-installer live \
  --firmware-binary true \
  --firmware-chroot true \
  --iso-application "HIMAL OS" \
  --iso-publisher "HIMAL OS Project" \
  --iso-volume "HIMAL-OS-${VERSION}" \
  --image-name "himal-os-${VERSION}-${ARCH}" \
  --checksums sha256 \
  --apt-recommends false \
  --memtest none

lb build

ISO_PATH="$(ls -1 "$BUILD_DIR"/*.iso 2>/dev/null | head -n 1 || true)"
[ -n "$ISO_PATH" ] || { echo "No ISO produced"; exit 1; }
cp -f "$ISO_PATH" "$OUT_DIR/"
cp -f "$BUILD_DIR"/*.sha256 "$OUT_DIR/" 2>/dev/null || true
echo "Built: $OUT_DIR/$(basename "$ISO_PATH")"
