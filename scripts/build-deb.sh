#!/usr/bin/env bash
# Build himal-os-tools_<version>_all.deb: the HIMAL apps, tools and branding,
# installable on HIMAL OS and on Debian 12 / Ubuntu 22.04+ (used by himal-update --self-update).
# Copyright (c) 2026 Khemraj Bhattarai. All rights reserved.
set -euo pipefail
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"
VERSION="$(tr -d '[:space:]' < VERSION)"
INC="build/config/includes.chroot"
OUT="${OUT_DIR:-$ROOT_DIR/out}"
PKG="himal-os-tools"
STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT
D="$STAGE/$PKG"
mkdir -p "$D/DEBIAN" "$D/usr/local/bin" "$D/usr/share/applications" "$D/usr/share/himal" \
         "$D/usr/share/pixmaps" "$D/usr/share/icons/hicolor/256x256/apps" "$D/usr/share/doc/$PKG" \
         "$D/etc/xdg/autostart"
install -m 0755 "$INC"/usr/local/bin/himal-* "$D/usr/local/bin/"
install -m 0644 "$INC"/usr/share/applications/himal-*.desktop "$D/usr/share/applications/"
cp -R "$INC"/usr/share/himal/. "$D/usr/share/himal/"
install -m 0644 "$INC"/usr/share/pixmaps/himal-os.* "$D/usr/share/pixmaps/"
install -m 0644 "$INC"/usr/share/icons/hicolor/256x256/apps/himal-os.png "$D/usr/share/icons/hicolor/256x256/apps/"
install -m 0644 "$INC"/etc/xdg/autostart/himal-welcome.desktop "$D/etc/xdg/autostart/"
install -m 0644 LICENSE "$D/usr/share/doc/$PKG/copyright"
install -m 0644 THIRD_PARTY_NOTICES.md CHANGELOG.md "$D/usr/share/doc/$PKG/"
find "$D/usr/share" -type f -exec chmod 0644 {} +
find "$D" -type d -exec chmod 0755 {} +
SIZE_KB="$(du -sk "$D/usr" "$D/etc" | awk '{s+=$1} END{print s}')"
DEB_VERSION="${VERSION/-/\~}"   # 1.0.0-beta -> 1.0.0~beta so pre-releases sort first
cat > "$D/DEBIAN/control" <<CTRL
Package: $PKG
Version: $DEB_VERSION
Section: misc
Priority: optional
Architecture: all
Maintainer: Khemraj Bhattarai <Khemraj73@gmail.com>
Installed-Size: $SIZE_KB
Depends: bash, coreutils, curl, ca-certificates, python3, xdg-utils
Recommends: xfce4-terminal | x-terminal-emulator, firefox-esr | www-browser
Suggests: flatpak, fwupd, timeshift, ufw
Homepage: https://github.com/khemraj73-coder/HIMAL-OS
Description: HIMAL OS apps, tools and branding
 Offline HIMAL apps (welcome, About, BS calendar, notes, to-do, timer,
 shortcuts) and HIMAL system tools (update with SHA-256 verification and
 rollback, backup, cleanup, hardware report, power mode, firewall, USB writer).
 By Khemraj Bhattarai - KRB, Developer - Builder - Innovator.
CTRL
cat > "$D/DEBIAN/postinst" <<'POST'
#!/bin/sh
set -e
if command -v update-desktop-database >/dev/null 2>&1; then update-desktop-database -q /usr/share/applications || true; fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then gtk-update-icon-cache -q /usr/share/icons/hicolor || true; fi
exit 0
POST
chmod 0755 "$D/DEBIAN/postinst"
mkdir -p "$OUT"
DEB="$OUT/${PKG}_${VERSION}_all.deb"
dpkg-deb --root-owner-group --build "$D" "$DEB" >/dev/null
echo "Built: $DEB"
dpkg-deb --info "$DEB" | sed -n '1,12p'
