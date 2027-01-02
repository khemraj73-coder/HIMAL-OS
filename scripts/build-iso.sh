#!/usr/bin/env bash
set -euo pipefail
if [ "${EUID:-$(id -u)}" -ne 0 ]; then
  echo "Run as root: sudo ./scripts/build-iso.sh"; exit 1
fi

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILD_DIR="$ROOT_DIR/build"
OUT_DIR="$ROOT_DIR/out"
FILE_VERSION="$(tr -d '[:space:]' < "$ROOT_DIR/VERSION" 2>/dev/null || true)"
VERSION="${HIMAL_VERSION:-${FILE_VERSION:-0.1.0}}"
ARCH="${HIMAL_ARCH:-amd64}"
IMAGE_NAME="himal-os-${VERSION}"
FINAL_ISO="himal-os-${VERSION}-${ARCH}.iso"

for tool in lb debootstrap xorriso mksquashfs; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "Missing build tool: $tool. Run: sudo ./scripts/bootstrap.sh" >&2
    exit 1
  fi
done

echo "Building HIMAL OS ${VERSION} (${ARCH})"
echo "  image name : ${IMAGE_NAME}"
echo "  output     : ${OUT_DIR}/${FINAL_ISO}"

# Keep the in-image version file in sync with the version used for this build.
mkdir -p "$OUT_DIR"
rm -f "$OUT_DIR"/*.iso "$OUT_DIR"/*.iso.sha256
printf '%s\n' "$VERSION" > "$BUILD_DIR/config/includes.chroot/usr/share/himal/version"

cd "$BUILD_DIR"
lb clean --purge || true

lb config \
  --mode debian \
  --distribution bookworm \
  --architectures "$ARCH" \
  --archive-areas "main contrib non-free non-free-firmware" \
  --binary-images iso-hybrid \
  --debian-installer none \
  --bootappend-live "boot=live components quiet splash console=tty0 console=ttyS0,115200 username=himal hostname=himalos locales=en_US.UTF-8 keyboard-layouts=us timezone=Asia/Kathmandu utc=no" \
  --iso-application "HIMAL OS" \
  --iso-publisher "Khemraj Bhattarai" \
  --iso-volume "HIMAL-OS-${VERSION}" \
  --image-name "${IMAGE_NAME}" \
  --checksums sha256 \
  --apt-recommends false \
  --memtest none

lb build

ISO_SRC="$(ls -1 "$BUILD_DIR"/*.iso 2>/dev/null | head -n 1 || true)"
if [ -z "$ISO_SRC" ]; then
  echo "ERROR: no ISO file was produced in $BUILD_DIR" >&2
  exit 1
fi

cp -f "$ISO_SRC" "$OUT_DIR/$FINAL_ISO"
(cd "$OUT_DIR" && sha256sum "$FINAL_ISO" > "$FINAL_ISO.sha256")

for meta in "$BUILD_DIR"/*.contents "$BUILD_DIR"/*.packages "$BUILD_DIR"/*.manifest; do
  [ -f "$meta" ] && cp -f "$meta" "$OUT_DIR/"
done

SIZE_MB=$(( $(stat -c%s "$OUT_DIR/$FINAL_ISO") / 1024 / 1024 ))
echo "Built: $OUT_DIR/$FINAL_ISO (${SIZE_MB} MB)"
echo "SHA256: $(cat "$OUT_DIR/$FINAL_ISO.sha256")"
if [ "$SIZE_MB" -gt 2000 ]; then
  echo "WARNING: ISO is ${SIZE_MB} MB. GitHub Release assets have a 2 GB (2048 MB) limit." >&2
fi
