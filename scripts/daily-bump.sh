#!/usr/bin/env bash
# Bump patch version and sync it across the repository.
# Usage: ./scripts/daily-bump.sh [--date YYYY-MM-DD]
set -euo pipefail
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

OLD_VERSION="$(tr -d '[:space:]' < VERSION)"
if ! [[ "$OLD_VERSION" =~ ^([0-9]+)\.([0-9]+)\.([0-9]+)(-.*)?$ ]]; then
  echo "Invalid VERSION format: $OLD_VERSION" >&2
  exit 1
fi
MAJOR="${BASH_REMATCH[1]}"
MINOR="${BASH_REMATCH[2]}"
PATCH="${BASH_REMATCH[3]}"
SUFFIX="${BASH_REMATCH[4]:--alpha}"
NEW_VERSION="${MAJOR}.${MINOR}.$((PATCH + 1))${SUFFIX}"

TODAY="$(date -u +%F)"
if [ "${1:-}" = "--date" ] && [ -n "${2:-}" ]; then TODAY="$2"; fi

echo "Bumping version: $OLD_VERSION -> $NEW_VERSION ($TODAY)"

printf '%s\n' "$NEW_VERSION" > VERSION
sed -i "s|HIMAL-OS v${OLD_VERSION}|HIMAL-OS v${NEW_VERSION}|g; s|(v${OLD_VERSION})|(v${NEW_VERSION})|g" README.md
sed -i "s|\"version\": \"${OLD_VERSION}\"|\"version\": \"${NEW_VERSION}\"|g" manifest.json
sed -i "s|himal-os-v${OLD_VERSION}|himal-os-v${NEW_VERSION}|g" sw-update.js
sed -i "s|this.version = \"${OLD_VERSION}\"|this.version = \"${NEW_VERSION}\"|g" desktop-shell.js
VERSION_FILE="build/config/includes.chroot/usr/share/himal/version"
if [ -f "$VERSION_FILE" ]; then printf '%s\n' "$NEW_VERSION" > "$VERSION_FILE"; fi
if [ -f build/config/includes.chroot/usr/share/himal/os-info.txt ]; then
  sed -i "s|HIMAL OS ${OLD_VERSION}|HIMAL OS ${NEW_VERSION}|g" build/config/includes.chroot/usr/share/himal/os-info.txt
fi
BRANDING="build/config/includes.chroot/etc/calamares/branding/himal/branding.desc"
if [ -f "$BRANDING" ]; then
  sed -i \
    -e "s|^\([[:space:]]*version:[[:space:]]*\).*|\1\"${NEW_VERSION}\"|" \
    -e "s|^\([[:space:]]*shortVersion:[[:space:]]*\).*|\1\"${NEW_VERSION}\"|" \
    -e "s|^\([[:space:]]*versionedName:[[:space:]]*\).*|\1\"HIMAL OS ${NEW_VERSION}\"|" \
    -e "s|^\([[:space:]]*shortVersionedName:[[:space:]]*\).*|\1\"HIMAL OS ${NEW_VERSION}\"|" \
    "$BRANDING"
fi

if [ -f CHANGELOG.md ]; then
  TMP_CHANGELOG="$(mktemp)"
  {
    echo "# Changelog"
    echo ""
    echo "## v${NEW_VERSION} — ${TODAY}"
    echo "- दैनिक स्वचालित अपडेट (नयाँ संस्करण जारी)"
    echo ""
    tail -n +3 CHANGELOG.md
  } > "$TMP_CHANGELOG"
  mv "$TMP_CHANGELOG" CHANGELOG.md
fi

echo "New version: $NEW_VERSION"
