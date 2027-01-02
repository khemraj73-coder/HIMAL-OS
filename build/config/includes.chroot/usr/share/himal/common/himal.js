/*
 * HIMAL OS shared app runtime (no network at startup, no telemetry).
 * Copyright (c) 2026 Khemraj Bhattarai. All rights reserved.
 *
 * Provides:
 *  - HIMAL.compareVersions(a, b)     semantic version compare (pre-release aware)
 *  - HIMAL.checkForUpdate(opts)      GitHub Releases check with timeout
 *  - update popup (NE/EN): "Update now", "Later", "Skip this version"
 *  - offline/online banner with automatic retry (exponential backoff)
 *  - theme (light/dark/system) shared by every HIMAL page
 */
(function (global) {
  "use strict";

  var REPO = "khemraj73-coder/HIMAL-OS";
  var API = "https://api.github.com/repos/" + REPO + "/releases/latest";
  var RELEASES_PAGE = "https://github.com/" + REPO + "/releases/latest";
  var CHECK_EVERY_MS = 6 * 60 * 60 * 1000; // every 6 hours while open
  var TIMEOUT_MS = 8000;
  var KEYS = {
    last: "himal.update.lastCheck",
    skip: "himal.update.skipVersion",
    later: "himal.update.remindAfter",
    history: "himal.update.history",
    theme: "himal.theme",
    lang: "himal.lang"
  };

  function store() {
    try { return global.localStorage; } catch (e) { return null; }
  }
  function get(k) { var s = store(); try { return s ? s.getItem(k) : null; } catch (e) { return null; } }
  function set(k, v) { var s = store(); try { if (s) s.setItem(k, v); } catch (e) { /* storage full or disabled */ } }

  function parse(v) {
    var m = String(v || "").trim().replace(/^v/i, "").match(/^(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?/);
    if (!m) return null;
    return { n: [+m[1], +m[2], +m[3]], pre: m[4] ? m[4].split(".") : [] };
  }

  /** Returns 1 if a > b, -1 if a < b, 0 if equal, null if either is not semver. */
  function compareVersions(a, b) {
    var x = parse(a), y = parse(b);
    if (!x || !y) return null;
    for (var i = 0; i < 3; i++) {
      if (x.n[i] !== y.n[i]) return x.n[i] > y.n[i] ? 1 : -1;
    }
    if (!x.pre.length && !y.pre.length) return 0;
    if (!x.pre.length) return 1;   // 1.0.0 > 1.0.0-alpha
    if (!y.pre.length) return -1;
    for (var j = 0; j < Math.max(x.pre.length, y.pre.length); j++) {
      var p = x.pre[j], q = y.pre[j];
      if (p === undefined) return -1;
      if (q === undefined) return 1;
      var pn = /^\d+$/.test(p), qn = /^\d+$/.test(q);
      if (pn && qn && +p !== +q) return +p > +q ? 1 : -1;
      if (pn !== qn) return pn ? -1 : 1;
      if (p !== q) return p > q ? 1 : -1;
    }
    return 0;
  }

  function currentVersion() {
    return String(global.HIMAL_VERSION || "0.0.0");
  }

  function lang() {
    var l = get(KEYS.lang);
    if (l === "en" || l === "ne") return l;
    return "ne"; // Nepali first
  }

  var T = {
    ne: {
      title: "नयाँ संस्करण उपलब्ध छ",
      body: "HIMAL OS {v} तयार छ। तपाईंसँग {c} छ।",
      now: "अहिले अपडेट गर्नुहोस्", later: "पछि", skip: "यो संस्करण छोड्नुहोस्",
      whatsnew: "के नयाँ छ",
      howto: "टर्मिनलमा: himal-update --self-update (SHA-256 जाँच सहित)",
      offline: "इन्टरनेट छैन — जोडिएपछि अपडेट जाँच आफैं हुन्छ।",
      online: "इन्टरनेट जोडियो।",
      latest: "तपाईंसँग नयाँ संस्करण नै छ।",
      failed: "अपडेट जाँच अहिले सकिएन — पछि फेरि प्रयास हुन्छ।"
    },
    en: {
      title: "A new version is available",
      body: "HIMAL OS {v} is ready. You have {c}.",
      now: "Update now", later: "Later", skip: "Skip this version",
      whatsnew: "What's new",
      howto: "In a terminal: himal-update --self-update (SHA-256 verified)",
      offline: "No internet — the update check will run by itself once you are online.",
      online: "Back online.",
      latest: "You are on the latest version.",
      failed: "Could not check for updates right now — will retry later."
    }
  };
  function t(key) { return (T[lang()] || T.ne)[key]; }

  function addHistory(entry) {
    var list = [];
    try { list = JSON.parse(get(KEYS.history) || "[]"); } catch (e) { list = []; }
    if (!Array.isArray(list)) list = [];
    entry.at = new Date().toISOString();
    list.unshift(entry);
    set(KEYS.history, JSON.stringify(list.slice(0, 20)));
  }
  function history() {
    try { var l = JSON.parse(get(KEYS.history) || "[]"); return Array.isArray(l) ? l : []; } catch (e) { return []; }
  }

  function fetchWithTimeout(url, ms) {
    var ctrl = typeof AbortController !== "undefined" ? new AbortController() : null;
    var timer = setTimeout(function () { if (ctrl) ctrl.abort(); }, ms);
    return fetch(url, { signal: ctrl ? ctrl.signal : undefined, headers: { Accept: "application/vnd.github+json" }, cache: "no-store" })
      .then(function (r) { clearTimeout(timer); if (!r.ok) throw new Error("HTTP " + r.status); return r.json(); },
            function (e) { clearTimeout(timer); throw e; });
  }

  /**
   * Check GitHub Releases. Resolves to
   * {status: "update"|"latest"|"offline"|"error", latest, current, notes, url}
   */
  function checkForUpdate(opts) {
    opts = opts || {};
    var current = currentVersion();
    if (typeof navigator !== "undefined" && navigator.onLine === false) {
      return Promise.resolve({ status: "offline", current: current });
    }
    return fetchWithTimeout(opts.url || API, opts.timeout || TIMEOUT_MS).then(function (rel) {
      set(KEYS.last, String(Date.now()));
      var latest = String(rel.tag_name || "").replace(/^v/i, "");
      var cmp = compareVersions(latest, current);
      var res = { latest: latest, current: current, notes: String(rel.body || ""), url: rel.html_url || RELEASES_PAGE };
      res.status = cmp === 1 ? "update" : "latest";
      addHistory({ type: "check", result: res.status, latest: latest, current: current });
      return res;
    }).catch(function (e) {
      var off = typeof navigator !== "undefined" && navigator.onLine === false;
      return { status: off ? "offline" : "error", current: current, error: String(e && e.message || e) };
    });
  }

  function shortNotes(md) {
    return String(md || "").split(/\r?\n/)
      .filter(function (l) { return /^\s*[-*]\s+/.test(l); })
      .slice(0, 5)
      .map(function (l) { return l.replace(/^\s*[-*]\s+/, "").replace(/[*_`]/g, ""); });
  }

  function el(tag, cls, text) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text != null) e.textContent = text;
    return e;
  }

  function toast(msg, kind) {
    if (typeof document === "undefined" || !document.body) return;
    var old = document.getElementById("himal-toast");
    if (old) old.remove();
    var d = el("div", "himal-toast " + (kind || ""), msg);
    d.id = "himal-toast";
    d.setAttribute("role", "status");
    document.body.appendChild(d);
    setTimeout(function () { if (d.parentNode) d.remove(); }, 4500);
  }

  function showPopup(res) {
    if (typeof document === "undefined" || document.getElementById("himal-update")) return;
    var back = el("div", "himal-modal-back");
    back.id = "himal-update";
    var box = el("div", "himal-modal glass");
    box.setAttribute("role", "dialog");
    box.setAttribute("aria-modal", "true");
    box.setAttribute("aria-labelledby", "himal-update-title");
    var h = el("h2", null, t("title")); h.id = "himal-update-title";
    box.appendChild(h);
    box.appendChild(el("p", null, t("body").replace("{v}", res.latest).replace("{c}", res.current)));
    var items = shortNotes(res.notes);
    if (items.length) {
      box.appendChild(el("h3", null, t("whatsnew")));
      var ul = el("ul");
      items.forEach(function (i) { ul.appendChild(el("li", null, i)); });
      box.appendChild(ul);
    }
    box.appendChild(el("p", "himal-muted", t("howto")));
    var row = el("div", "himal-row");
    var now = el("button", "himal-btn primary", t("now"));
    var later = el("button", "himal-btn", t("later"));
    var skip = el("button", "himal-btn ghost", t("skip"));
    function close() { back.remove(); }
    now.onclick = function () {
      addHistory({ type: "open-release", latest: res.latest });
      try { global.open(res.url || RELEASES_PAGE, "_blank", "noopener"); } catch (e) { /* popup blocked */ }
      close();
    };
    later.onclick = function () { set(KEYS.later, String(Date.now() + 24 * 3600 * 1000)); close(); };
    skip.onclick = function () { set(KEYS.skip, res.latest); addHistory({ type: "skip", latest: res.latest }); close(); };
    back.addEventListener("keydown", function (e) { if (e.key === "Escape") later.onclick(); });
    row.appendChild(now); row.appendChild(later); row.appendChild(skip);
    box.appendChild(row);
    back.appendChild(box);
    document.body.appendChild(back);
    now.focus();
  }

  var retryDelay = 30000;
  var retryTimer = null;
  function scheduleRetry() {
    clearTimeout(retryTimer);
    retryTimer = setTimeout(function () { autoCheck(true); }, retryDelay);
    retryDelay = Math.min(retryDelay * 2, 60 * 60 * 1000);
  }

  /** Background check: never blocks startup, silent when offline. */
  function autoCheck(force) {
    var last = +(get(KEYS.last) || 0);
    if (!force && Date.now() - last < CHECK_EVERY_MS) return Promise.resolve(null);
    var remind = +(get(KEYS.later) || 0);
    return checkForUpdate().then(function (res) {
      if (res.status === "offline" || res.status === "error") { scheduleRetry(); return res; }
      retryDelay = 30000;
      if (res.status === "update" && get(KEYS.skip) !== res.latest && Date.now() >= remind) showPopup(res);
      return res;
    });
  }

  function applyTheme(mode) {
    if (typeof document === "undefined") return;
    var m = mode || get(KEYS.theme) || "system";
    var dark = m === "dark" || (m === "system" && global.matchMedia && global.matchMedia("(prefers-color-scheme: dark)").matches);
    document.documentElement.setAttribute("data-theme", dark ? "dark" : "light");
  }
  function setTheme(mode) { set(KEYS.theme, mode); applyTheme(mode); }

  function boot() {
    applyTheme();
    document.querySelectorAll("[data-himal-version]").forEach(function (n) { n.textContent = currentVersion(); });
    global.addEventListener("offline", function () { toast(t("offline"), "warn"); });
    global.addEventListener("online", function () { toast(t("online"), "ok"); autoCheck(true); });
    if (document.documentElement.getAttribute("data-update-check") !== "off") {
      // Defer so the page paints first; the network never delays startup.
      setTimeout(function () { autoCheck(false); }, 1500);
      setInterval(function () { autoCheck(false); }, CHECK_EVERY_MS);
    }
  }

  var api = {
    REPO: REPO, RELEASES_PAGE: RELEASES_PAGE,
    compareVersions: compareVersions, checkForUpdate: checkForUpdate, autoCheck: autoCheck,
    showPopup: showPopup, toast: toast, t: t, lang: lang, history: history,
    setTheme: setTheme, applyTheme: applyTheme, version: currentVersion
  };
  global.HIMAL = api;
  if (typeof module !== "undefined" && module.exports) module.exports = api;
  if (typeof document !== "undefined") {
    if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", boot);
    else boot();
  }
})(typeof window !== "undefined" ? window : globalThis);
