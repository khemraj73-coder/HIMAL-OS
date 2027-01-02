/*
 * HIMAL OS local data helpers: safe load, JSON export/import backup.
 * Copyright (c) 2026 Khemraj Bhattarai. All rights reserved.
 */
(function (global) {
  "use strict";

  /** Read a JSON array from localStorage; a damaged value is kept aside, never crashes the app. */
  function loadList(key) {
    var raw = null;
    try { raw = global.localStorage.getItem(key); } catch (e) { return []; }
    if (!raw) return [];
    try {
      var v = JSON.parse(raw);
      if (Array.isArray(v)) return v;
    } catch (e) { /* fall through */ }
    try { global.localStorage.setItem(key + ".corrupt." + Date.now(), raw); } catch (e) { /* ignore */ }
    return [];
  }

  function saveList(key, list) {
    try { global.localStorage.setItem(key, JSON.stringify(list)); return true; }
    catch (e) { if (global.HIMAL) global.HIMAL.toast("Could not save (storage full?)", "warn"); return false; }
  }

  /** Download items as a versioned JSON backup file. */
  function exportList(app, items) {
    var payload = { app: app, format: 1, exportedAt: new Date().toISOString(),
      himalVersion: String(global.HIMAL_VERSION || ""), items: items };
    var blob = new Blob([JSON.stringify(payload, null, 2)], { type: "application/json" });
    var a = document.createElement("a");
    a.href = URL.createObjectURL(blob);
    a.download = app + "-backup-" + new Date().toISOString().slice(0, 10) + ".json";
    document.body.appendChild(a); a.click(); a.remove();
    setTimeout(function () { URL.revokeObjectURL(a.href); }, 1000);
  }

  /**
   * Validate a backup text and merge it with current items by id.
   * Returns {items, added} or throws Error with a readable message.
   */
  function mergeBackup(app, text, current, isValid) {
    var data;
    try { data = JSON.parse(text); } catch (e) { throw new Error("Not a valid JSON file"); }
    var items = Array.isArray(data) ? data : data && data.items;
    if (!Array.isArray(items)) throw new Error("No items found in the file");
    if (data && data.app && data.app !== app) throw new Error("This backup is for " + data.app);
    var seen = {};
    current.forEach(function (i) { seen[i.id] = true; });
    var added = 0, out = current.slice();
    items.forEach(function (i) {
      if (!i || typeof i !== "object" || !i.id || seen[i.id] || (isValid && !isValid(i))) return;
      seen[i.id] = true; out.push(i); added++;
    });
    return { items: out, added: added };
  }

  /** Let the user pick a file, then call done(text). */
  function pickFile(done) {
    var input = document.createElement("input");
    input.type = "file"; input.accept = "application/json,.json";
    input.onchange = function () {
      var f = input.files && input.files[0];
      if (!f) return;
      if (f.size > 5 * 1024 * 1024) { done(null, new Error("File is too large")); return; }
      var r = new FileReader();
      r.onload = function () { done(String(r.result)); };
      r.onerror = function () { done(null, new Error("Could not read the file")); };
      r.readAsText(f);
    };
    input.click();
  }

  var api = { loadList: loadList, saveList: saveList, exportList: exportList, mergeBackup: mergeBackup, pickFile: pickFile };
  global.HIMALData = api;
  if (typeof module !== "undefined" && module.exports) module.exports = api;
})(typeof window !== "undefined" ? window : globalThis);
