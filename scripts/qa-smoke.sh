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
VF="build/config/includes.chroot/usr/share/himal/version"
[ "$(tr -d '[:space:]' < "$VF" 2>/dev/null || true)" = "$VERSION" ] || fail "image version file mismatch"
ok "version consistency checked"

# Desktop entries point to existing files/commands
APPS="build/config/includes.chroot/usr/share/applications"
while IFS= read -r -d '' d; do
  exec_line="$(grep -m1 '^Exec=' "$d" | cut -d= -f2- || true)"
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

if [ "$FAIL" -eq 0 ]; then
  echo "QA smoke test PASSED"
  exit 0
else
  echo "QA smoke test FAILED"
  exit 1
fi
