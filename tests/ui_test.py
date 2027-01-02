"""UI checks for the HIMAL OS offline apps (Playwright, Chromium).

For every page and screen size: no horizontal overflow, no console/page errors.
Also checks the update popup (with a faked newer GitHub release), offline start,
and the notes export/import round-trip. Screenshots go to tests/out/.
"""
import http.server, json, os, socketserver, sys, threading
from functools import partial
from playwright.sync_api import sync_playwright

ROOT = os.path.join(os.path.dirname(__file__), "..", "build/config/includes.chroot/usr/share/himal")
OUT = os.path.join(os.path.dirname(__file__), "out")
os.makedirs(OUT, exist_ok=True)
PAGES = ["welcome", "about", "calendar", "notes", "todo", "timer", "shortcuts", "apps"]
SIZES = [(360, 740), (412, 915), (768, 1024), (1366, 768)]
FAKE = {"tag_name": "v99.0.0", "html_url": "https://github.com/khemraj73-coder/HIMAL-OS/releases/latest",
        "body": "## New\n- Faster boot\n- New apps", "assets": []}

class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *a): pass

srv = socketserver.TCPServer(("127.0.0.1", 0), partial(Quiet, directory=ROOT))
port = srv.server_address[1]
threading.Thread(target=srv.serve_forever, daemon=True).start()
BASE = f"http://127.0.0.1:{port}"
failures = []

def fail(msg):
    print("FAIL:", msg); failures.append(msg)

def fake_api(route):
    route.fulfill(status=200, content_type="application/json", body=json.dumps(FAKE),
                  headers={"Access-Control-Allow-Origin": "*"})

with sync_playwright() as p:
    b = p.chromium.launch()
    for name in PAGES:
        for w, h in SIZES:
            ctx = b.new_context(viewport={"width": w, "height": h})
            ctx.route("https://api.github.com/**", fake_api)
            pg = ctx.new_page(); errs = []
            pg.on("console", lambda m: errs.append(m.text) if m.type == "error" else None)
            pg.on("pageerror", lambda e: errs.append(str(e)))
            pg.goto(f"{BASE}/{name}/index.html")
            pg.wait_for_timeout(300)
            sw, iw = pg.evaluate("[document.documentElement.scrollWidth, innerWidth]")
            if sw > iw: fail(f"{name} {w}x{h}: horizontal overflow {sw}>{iw}")
            if errs: fail(f"{name} {w}x{h}: console errors {errs}")
            if name in ("about", "welcome") or w == 360:
                pg.screenshot(path=f"{OUT}/{name}-{w}.png")
            ctx.close()
        print("ok  ", name)

    # Update popup appears for a newer release, and "Skip this version" is remembered.
    ctx = b.new_context(viewport={"width": 412, "height": 915}); ctx.route("https://api.github.com/**", fake_api)
    pg = ctx.new_page(); pg.goto(f"{BASE}/about/index.html")
    try:
        pg.wait_for_selector("#himal-update", timeout=6000)
        sw, iw = pg.evaluate("[document.documentElement.scrollWidth, innerWidth]")
        if sw > iw: fail("update popup overflows")
        pg.screenshot(path=f"{OUT}/update-popup-412.png")
        pg.click("#himal-update .himal-btn.ghost")
        if pg.evaluate("localStorage.getItem('himal.update.skipVersion')") != "99.0.0": fail("skip version not stored")
        pg.evaluate("localStorage.removeItem('himal.update.lastCheck')"); pg.reload(); pg.wait_for_timeout(2500)
        if pg.query_selector("#himal-update"): fail("popup shown again for a skipped version")
        print("ok   update popup + skip")
    except Exception as e:
        fail(f"update popup not shown: {e}")
    ctx.close()

    # Offline: pages work and no popup/error; the About check button reports offline.
    ctx = b.new_context(viewport={"width": 360, "height": 740}); pg = ctx.new_page(); errs = []
    pg.on("pageerror", lambda e: errs.append(str(e)))
    pg.goto(f"{BASE}/about/index.html"); ctx.set_offline(True)
    pg.click("#check"); pg.wait_for_timeout(1500)
    status = pg.inner_text("#upd-status")
    if "इन्टरनेट" not in status and "internet" not in status.lower(): fail(f"offline status not shown: {status!r}")
    if errs: fail(f"offline errors: {errs}")
    ctx.set_offline(False); ctx.close(); print("ok   offline")

    # Notes: save, export, import round-trip (duplicates are skipped).
    ctx = b.new_context(accept_downloads=True); pg = ctx.new_page()
    pg.goto(f"{BASE}/notes/index.html")
    pg.fill("#title", "Test"); pg.fill("#body", "नमस्ते"); pg.click("#save")
    with pg.expect_download() as dl: pg.click("#export")
    path = os.path.join(OUT, "notes-backup.json"); dl.value.save_as(path)
    data = json.load(open(path, encoding="utf-8"))
    if data.get("app") != "himal-notes" or len(data.get("items", [])) != 1: fail("notes export content wrong")
    data["items"].append({"id": "zz1", "title": "Imported", "body": "x", "time": 1})
    json.dump(data, open(path, "w", encoding="utf-8"))
    with pg.expect_file_chooser() as fc: pg.click("#import")
    fc.value.set_files(path); pg.wait_for_timeout(500)
    if "1 notes imported" not in pg.inner_text("#msg"): fail("notes import did not report 1 new note: " + pg.inner_text("#msg"))
    # Corrupt storage must not crash the page.
    pg.evaluate("localStorage.setItem('himal-notes-v1','{broken')"); errs = []
    pg.on("pageerror", lambda e: errs.append(str(e))); pg.reload(); pg.wait_for_timeout(300)
    if errs: fail(f"corrupt storage crashed notes: {errs}")
    ctx.close(); print("ok   notes backup")
    b.close()

srv.shutdown()
print("UI tests:", "FAILED" if failures else "PASSED", len(failures), "failure(s)")
sys.exit(1 if failures else 0)
