// Unit tests for the shared HIMAL JS runtime (node --test).
"use strict";
const test = require("node:test");
const assert = require("node:assert");
const path = require("node:path");
const base = path.join(__dirname, "..", "build/config/includes.chroot/usr/share/himal/common");
const H = require(path.join(base, "himal.js"));
const D = require(path.join(base, "himal-data.js"));

test("compareVersions orders semver and pre-releases", () => {
  assert.strictEqual(H.compareVersions("0.5.0", "0.4.1-alpha"), 1);
  assert.strictEqual(H.compareVersions("v0.5.0", "0.5.0"), 0);
  assert.strictEqual(H.compareVersions("0.5.0-alpha", "0.5.0"), -1);
  assert.strictEqual(H.compareVersions("0.10.0", "0.9.9"), 1);
  assert.strictEqual(H.compareVersions("1.0.0-alpha.2", "1.0.0-alpha.10"), -1);
  assert.strictEqual(H.compareVersions("1.0.0-beta", "1.0.0-alpha"), 1);
  assert.strictEqual(H.compareVersions("garbage", "1.0.0"), null);
});

test("checkForUpdate reports update, latest and error", async () => {
  global.HIMAL_VERSION = "0.5.0";
  const ok = (tag) => async () => ({ ok: true, json: async () => ({ tag_name: tag, body: "- x", html_url: "u" }) });
  global.fetch = ok("v0.6.0");
  assert.strictEqual((await H.checkForUpdate()).status, "update");
  global.fetch = ok("v0.5.0");
  assert.strictEqual((await H.checkForUpdate()).status, "latest");
  global.fetch = async () => { throw new Error("network down"); };
  assert.strictEqual((await H.checkForUpdate()).status, "error");
  global.fetch = async () => ({ ok: false, status: 403, json: async () => ({}) });
  assert.strictEqual((await H.checkForUpdate()).status, "error");
});

test("mergeBackup validates and de-duplicates", () => {
  const cur = [{ id: "a", text: "one" }];
  const r = D.mergeBackup("himal-todo", JSON.stringify({ app: "himal-todo", items: [{ id: "a", text: "dup" }, { id: "b", text: "two" }, { id: "c" }] }), cur, (t) => typeof t.text === "string");
  assert.strictEqual(r.added, 1);
  assert.deepStrictEqual(r.items.map((i) => i.id), ["a", "b"]);
  assert.throws(() => D.mergeBackup("himal-todo", "{bad", cur), /valid JSON/);
  assert.throws(() => D.mergeBackup("himal-todo", JSON.stringify({ app: "himal-notes", items: [] }), cur), /himal-notes/);
  assert.throws(() => D.mergeBackup("himal-todo", JSON.stringify({ foo: 1 }), cur), /No items/);
});
