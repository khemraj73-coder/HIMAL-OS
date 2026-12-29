#!/usr/bin/env bash
# QA smoke test - checks repo consistency without building an ISO.
set -uo pipefail
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"
FAIL=0
fail() { echo "FAIL: $*"; FAIL=1; }
ok() { echo "OK: $*"; }

VERSION="$(tr -d '[:space:]' < VERSION 2>/dev/null || true)"
if [ -z "$VERSION" ]; then fail "VERSION is empty"; else ok "VERSION=$VERSION"; fi

# JSON validity (manifest.json must be valid JSON)
if [ -f manifest.json ]; then
  if python3 -c "import json,sys; d=json.load(open('manifest.json')); sys.exit(0 if d.get('version')==sys.argv[1] else 1)" "$VERSION" 2>/dev/null; then
    ok "manifest.json is valid and version matches VERSION"
  else
    fail "manifest.json is invalid JSON or version mismatch"
  fi
fi

# Bash syntax checks
while IFS= read -r -d '' f; do
  bash -n "$f" || fail "bash syntax error: $f"
done < <(find scripts build/config/includes.chroot/usr/local/bin -type f -print0 2>/dev/null)
ok "bash syntax checked"

# JS syntax checks
if command -v node >/dev/null 2>&1; then
  for f in desktop-shell.js sw-update.js; do
    node --check "$f" || fail "JS syntax error: $f"
  done
  ok "JS syntax checked"
fi

# Version consistency
grep -q "himal-os-v${VERSION}" sw-update.js || fail "sw-update.js cache version mismatch"
grep -q "this.version = \"${VERSION}\"" desktop-shell.js || fail "desktop-shell.js version mismatch"
grep -q "# HIMAL-OS v${VERSION}" README.md || fail "README.md version mismatch"
grep -q "HIMAL OS ${VERSION}" build/config/includes.chroot/usr/share/himal/os-info.txt || fail "os-info.txt version mismatch"
grep -q "version:.*\"${VERSION}\"" build/config/includes.chroot/etc/calamares/branding/himal/branding.desc || fail "calamares branding version mismatch"
VF="build/config/includes.chroot/usr/share/himal/version"
[ "$(tr -d '[:space:]' < "$VF" 2>/dev/null || true)" = "$VERSION" ] || fail "image version file mismatch"
ok "version consistency checked"

# No UTF-8 BOM in shipped config/desktop/HTML files (BOM breaks desktop-entry parsing)
if grep -rlI $'\xEF\xBB\xBF' build/config README.md CHANGELOG.md docs scripts >/dev/null 2>&1; then
  fail "UTF-8 BOM found in: $(grep -rlI $'\xEF\xBB\xBF' build/config README.md CHANGELOG.md docs scripts | tr '\n' ' ')"
else
  ok "no UTF-8 BOM in shipped files"
fi

# Desktop entries point to existing files/commands and have required keys
APPS="build/config/includes.chroot/usr/share/applications"
while IFS= read -r -d '' d; do
  head -n 1 "$d" | grep -q '^\[Desktop Entry\]' || fail "desktop entry $(basename "$d") missing [Desktop Entry] header"
  grep -q '^Name=' "$d" || fail "desktop entry $(basename "$d") missing Name="
  grep -q '^Type=' "$d" || fail "desktop entry $(basename "$d") missing Type="
  exec_line="$(grep -m1 '^Exec=' "$d" | cut -d= -f2- || true)"
  [ -n "$exec_line" ] || fail "desktop entry $(basename "$d") missing Exec="
  target="$(printf '%s' "$exec_line" | sed -n 's#.*\(/usr/local/bin/[A-Za-z0-9._-]*\).*#\1#p')"
  if [ -n "$target" ]; then
    local_path="build/config/includes.chroot${target}"
    [ -f "$local_path" ] || fail "desktop entry $(basename "$d") points to missing $target"
  fi
  html="$(printf '%s' "$exec_line" | sed -n 's#.*\(/usr/share/himal/[A-Za-z0-9./_-]*\).*#\1#p')"
  if [ -n "$html" ]; then
    local_path="build/config/includes.chroot${html}"
    [ -f "$local_path" ] || fail "desktop entry $(basename "$d") points to missing $html"
  fi
done < <(find "$APPS" -name 'himal-*.desktop' -print0 2>/dev/null)
ok "desktop entry targets checked"

# Calamares installer settings
CS="build/config/includes.chroot/etc/calamares/settings.conf"
if [ -f "$CS" ]; then
  grep -q '^branding: himal' "$CS" || fail "calamares settings.conf must use HIMAL branding"
  grep -q 'modules-search:.*/usr/lib/calamares/modules' "$CS" || fail "calamares settings.conf modules-search is incomplete"
  for mod in unpackfs grubcfg bootloader initramfs users finished; do
    grep -q "$mod" "$CS" || fail "calamares settings.conf missing module: $mod"
  done
  ok "calamares settings checked"
else
  fail "calamares settings.conf is missing"
fi

# Package lists: non-empty names, no duplicates across lists, basic package-name syntax
PKG_LIST_DIR="build/config/package-lists"
if ls "$PKG_LIST_DIR"/*.list.chroot >/dev/null 2>&1; then
  if ! python3 - "$PKG_LIST_DIR" <<'PYEOF'
import glob, os, re, sys
seen = {}
errors = []
for path in sorted(glob.glob(os.path.join(sys.argv[1], "*.list.chroot"))):
    for raw in open(path, encoding="utf-8"):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        if not re.match(r"^[a-z0-9][a-z0-9+.\-]*(:[a-z0-9]+)?$", line):
            errors.append(f"invalid package name '{line}' in {os.path.basename(path)}")
        if line in seen:
            errors.append(f"duplicate package '{line}' in {os.path.basename(path)} and {seen[line]}")
        seen[line] = os.path.basename(path)
for e in errors:
    print("FAIL:", e)
sys.exit(1 if errors else 0)
PYEOF
  then
    FAIL=1
  else
    ok "package lists checked"
  fi
fi

# Workflow YAML syntax (if PyYAML is available)
if command -v python3 >/dev/null 2>&1 && python3 -c "import yaml" 2>/dev/null; then
  for wf in .github/workflows/*.yml; do
    python3 -c "import sys, yaml; yaml.safe_load(open(sys.argv[1]))" "$wf" || fail "invalid YAML: $wf"
  done
  ok "workflow YAML checked"
fi

if [ "$FAIL" -eq 0 ]; then
  echo "QA smoke test PASSED"
  exit 0
else
  echo "QA smoke test FAILED"
  exit 1
fi
