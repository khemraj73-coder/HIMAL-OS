import { test, describe, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { createHimalServer } from '../server.mjs';

describe('HIMAL OS Desktop API & Security', () => {
  let server;
  let baseUrl;
  let tmpDir;

  before(async () => {
    tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'himal-test-'));
    server = createHimalServer({
      dataDir: path.join(tmpDir, 'data'),
      userFilesDir: path.join(tmpDir, 'home')
    });
    await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
    const { port } = server.address();
    baseUrl = `http://127.0.0.1:${port}`;
  });

  after(async () => {
    await new Promise((resolve) => server.close(resolve));
    fs.rmSync(tmpDir, { recursive: true, force: true });
  });

  test('health endpoint returns ok', async () => {
    const res = await fetch(`${baseUrl}/api/health`);
    assert.equal(res.status, 200);
    const data = await res.json();
    assert.equal(data.status, 'ok');
    assert.equal(data.app, 'HIMAL OS');
  });

  test('settings persist and can be backed up and restored', async () => {
    const patch = await fetch(`${baseUrl}/api/settings`, {
      method: 'PATCH',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ personalization: { theme: 'light' } })
    });
    assert.equal(patch.status, 200);
    const updated = await patch.json();
    assert.equal(updated.personalization.theme, 'light');

    const bkRes = await fetch(`${baseUrl}/api/backups`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ label: 'ci' })
    });
    assert.equal(bkRes.status, 201);
    const bk = await bkRes.json();
    assert.ok(bk.sha256 && bk.sha256.length === 64);

    await fetch(`${baseUrl}/api/settings`, {
      method: 'PATCH',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ personalization: { theme: 'dark' } })
    });

    const restore = await fetch(`${baseUrl}/api/backups/restore`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ fileName: bk.fileName })
    });
    assert.equal(restore.status, 200);
    const restored = await restore.json();
    assert.equal(restored.settings.personalization.theme, 'light');
  });

  test('filesystem CRUD works and blocks path traversal', async () => {
    const mk = await fetch(`${baseUrl}/api/fs/mkdir`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ parent: '', name: 'TestFolder' })
    });
    assert.equal(mk.status, 201);

    const wr = await fetch(`${baseUrl}/api/fs/write`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ path: 'TestFolder/hello.txt', content: 'Namaste HIMAL OS' })
    });
    assert.equal(wr.status, 200);

    const rd = await fetch(`${baseUrl}/api/fs/read?path=TestFolder/hello.txt`);
    assert.equal(rd.status, 200);
    const fileData = await rd.json();
    assert.equal(fileData.content, 'Namaste HIMAL OS');

    const traversal = await fetch(`${baseUrl}/api/fs/read?path=../../etc/passwd`);
    assert.equal(traversal.status, 403);
  });

  test('safe terminal allows help and blocks arbitrary shell commands', async () => {
    const ok = await fetch(`${baseUrl}/api/terminal/exec`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ command: 'help' })
    });
    assert.equal(ok.status, 200);
    const okData = await ok.json();
    assert.match(okData.output, /Available Commands/);

    const blocked = await fetch(`${baseUrl}/api/terminal/exec`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ command: 'rm -rf /' })
    });
    assert.equal(blocked.status, 200);
    const blockedData = await blocked.json();
    assert.match(blockedData.output, /not allowed/i);
  });

  test('sysinfo returns real host metrics', async () => {
    const res = await fetch(`${baseUrl}/api/sysinfo`);
    assert.equal(res.status, 200);
    const info = await res.json();
    assert.ok(info.cpu.cores >= 1);
    assert.ok(info.memory.totalBytes > 0);
  });
});
