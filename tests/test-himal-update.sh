#!/usr/bin/env bash
# Integration test for himal-update using a local fake GitHub Releases API.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
UPD="$ROOT/build/config/includes.chroot/usr/local/bin/himal-update"
W="$(mktemp -d)"
trap 'kill "${SRV:-0}" 2>/dev/null || true; rm -rf "$W"' EXIT
PORT="${PORT:-18765}"
mkdir -p "$W/srv" "$W/state"
echo "fake package" > "$W/srv/himal-os-tools_9.9.9_all.deb"
(cd "$W/srv" && sha256sum himal-os-tools_9.9.9_all.deb > SHA256SUMS)
cat > "$W/srv/latest.json" <<JSON
{"tag_name":"v9.9.9","html_url":"http://127.0.0.1:$PORT/","body":"- test",
 "assets":[{"name":"himal-os-tools_9.9.9_all.deb","browser_download_url":"http://127.0.0.1:$PORT/himal-os-tools_9.9.9_all.deb"},
           {"name":"SHA256SUMS","browser_download_url":"http://127.0.0.1:$PORT/SHA256SUMS"}]}
JSON
(cd "$W/srv" && exec python3 -m http.server "$PORT" --bind 127.0.0.1 >/dev/null 2>&1) & SRV=$!
for _ in $(seq 1 50); do curl -fs "http://127.0.0.1:$PORT/latest.json" >/dev/null && break; sleep 0.1; done
echo "0.5.0" > "$W/version"
export HIMAL_API_URL="http://127.0.0.1:$PORT/latest.json" HIMAL_VERSION_FILE="$W/version" \
       HIMAL_CACHE_DIR="$W/state/cache" HIMAL_HISTORY_FILE="$W/state/history.log" HIMAL_DRY_RUN=1
pass=0; fail=0
t() { local name="${*: -1}"; set -- "${@:1:$(($#-1))}"
  if "$@"; then pass=$((pass+1)); echo "ok   - $name"; else fail=$((fail+1)); echo "FAIL - $name"; fi; }

set +e
out="$("$UPD" --check)"; rc=$?
set -e
t test "$rc" -eq 10 "check reports update (rc 10)"
t grep -q "9.9.9" <<<"$out" "check names the new version"

t "$UPD" --self-update "self-update verifies checksum and installs (dry-run)"
t test -f "$W/state/cache/current.deb" "current package cached for rollback"
t grep -q "self-update: 0.5.0 -> 9.9.9" "$W/state/history.log" "history records the update"

echo "tampered" >> "$W/srv/himal-os-tools_9.9.9_all.deb"
set +e; HIMAL_FORCE=1 "$UPD" --self-update >/dev/null; rc=$?; set -e
t test "$rc" -eq 7 "tampered package is rejected (rc 7)"

set +e; "$UPD" --rollback >/dev/null; rc=$?; set -e
t test "$rc" -eq 9 "rollback without a previous package is refused (rc 9)"
cp "$W/state/cache/current.deb" "$W/state/cache/previous.deb"
t "$UPD" --rollback "rollback reinstalls previous package (dry-run)"

echo "9.9.9" > "$W/version"
t "$UPD" --check "up-to-date version exits 0"
echo "10.0.0-alpha" > "$W/version"
t "$UPD" --check "newer local pre-release counts as up to date"

set +e; HIMAL_API_URL="http://127.0.0.1:1/none" HIMAL_TIMEOUT=2 "$UPD" --check >/dev/null; rc=$?; set -e
t test "$rc" -eq 3 "offline is handled gracefully (rc 3)"

echo "passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
