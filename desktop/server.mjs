import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import { fileURLToPath } from 'node:url';
import {
  applySecurityHeaders,
  ensureDir,
  readJsonBody,
  resolveSafePath,
  sendJson,
  validateFileName
} from './lib/security.mjs';
import { HimalStore } from './lib/store.mjs';
import { getSystemMetrics } from './lib/sysinfo.mjs';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const REPO_ROOT = path.resolve(__dirname, '..');
const PUBLIC_DIR = path.join(__dirname, 'public');
const WALLPAPERS_DIR = path.join(REPO_ROOT, 'branding', 'wallpapers');
const BRANDING_DIR = path.join(REPO_ROOT, 'branding');

const DATA_DIR = process.env.HIMAL_DATA_DIR || path.join(__dirname, '.data');
const USER_FILES_DIR = process.env.HIMAL_FILES_DIR || path.join(DATA_DIR, 'home');

ensureDir(DATA_DIR);
ensureDir(USER_FILES_DIR);
for (const folder of ['Desktop', 'Documents', 'Downloads', 'Pictures', 'Music', 'Videos']) {
  ensureDir(path.join(USER_FILES_DIR, folder));
}
const welcomeFile = path.join(USER_FILES_DIR, 'Documents', 'Welcome to HIMAL OS.txt');
if (!fs.existsSync(welcomeFile)) {
  fs.writeFileSync(
    welcomeFile,
    [
      'HIMAL OS v0.3.0',
      '================',
      'Free OS. Windows 7 look. Modern support.',
      '',
      'This is your sandboxed HIMAL OS Documents folder.',
      'You can create, edit, rename, copy, search, and organize files safely.',
      '',
      'Designed & Developed by Khemraj Bhattarai',
      'Made in Nepal • For Everyone'
    ].join('\n'),
    'utf8'
  );
}

const MIME_TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.js': 'application/javascript; charset=utf-8',
  '.mjs': 'application/javascript; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.webp': 'image/webp',
  '.ico': 'image/x-icon',
  '.txt': 'text/plain; charset=utf-8',
  '.md': 'text/plain; charset=utf-8'
};

function readVersion() {
  try {
    return fs.readFileSync(path.join(REPO_ROOT, 'VERSION'), 'utf8').trim() || '0.3.0';
  } catch {
    return '0.3.0';
  }
}

function listWallpapers() {
  if (!fs.existsSync(WALLPAPERS_DIR)) return [];
  return fs
    .readdirSync(WALLPAPERS_DIR)
    .filter((f) => /\.(jpe?g|png|webp)$/i.test(f))
    .sort()
    .map((file) => {
      const label = file
        .replace(/^\d+_/, '')
        .replace(/\.[^.]+$/, '')
        .replace(/_/g, ' ')
        .replace(/\b\w/g, (c) => c.toUpperCase());
      return { file, label, url: `/wallpapers/${encodeURIComponent(file)}` };
    });
}

function serveStaticFile(res, filePath) {
  if (!fs.existsSync(filePath) || fs.statSync(filePath).isDirectory()) {
    return false;
  }
  const ext = path.extname(filePath).toLowerCase();
  const mime = MIME_TYPES[ext] || 'application/octet-stream';
  const stream = fs.createReadStream(filePath);
  res.writeHead(200, {
    'Content-Type': mime,
    'Cache-Control': ext === '.jpg' || ext === '.png' || ext === '.svg' ? 'public, max-age=3600' : 'no-cache'
  });
  stream.pipe(res);
  return true;
}

function runSafeTerminalCommand(rawInput, userFilesDir, store) {
  const input = String(rawInput || '').trim();
  if (!input) return { output: '' };
  const parts = input.split(/\s+/);
  const cmd = parts[0].toLowerCase();
  const args = parts.slice(1);

  switch (cmd) {
    case 'help':
      return {
        output: [
          'HIMAL OS Safe Terminal — Available Commands:',
          '  help        Show this help message',
          '  date        Show current date and time',
          '  whoami      Show active HIMAL OS user',
          '  hostname    Show host machine name',
          '  uname       Show system platform and architecture',
          '  uptime      Show system uptime',
          '  pwd         Show sandbox home directory',
          '  ls [dir]    List files in sandbox directory',
          '  cat <file>  Read a text file from sandbox directory',
          '  echo <text> Print text',
          '  ver         Show HIMAL OS version',
          '  clear       Clear terminal screen',
          '',
          'Note: Arbitrary shell execution is disabled for security.'
        ].join('\n')
      };
    case 'date':
      return { output: new Date().toString() };
    case 'whoami':
      return { output: store.getAll().profile?.username || 'himal' };
    case 'hostname':
      return { output: os.hostname() };
    case 'uname':
      return { output: `HIMAL OS (${os.platform()} ${os.release()} ${os.arch()})` };
    case 'uptime': {
      const s = Math.floor(os.uptime());
      const h = Math.floor(s / 3600);
      const m = Math.floor((s % 3600) / 60);
      return { output: `up ${h}h ${m}m (${s}s)` };
    }
    case 'pwd':
      return { output: '/home/himal' };
    case 'ver':
      return { output: `HIMAL OS v${readVersion()}` };
    case 'echo':
      return { output: args.join(' ') };
    case 'clear':
      return { clear: true, output: '' };
    case 'ls': {
      const target = resolveSafePath(userFilesDir, args[0] || '');
      if (!fs.existsSync(target) || !fs.statSync(target).isDirectory()) {
        return { output: `ls: cannot access '${args[0] || ''}': No such directory` };
      }
      const entries = fs.readdirSync(target).sort();
      return { output: entries.length ? entries.join('  ') : '(empty)' };
    }
    case 'cat': {
      if (!args[0]) return { output: 'cat: missing file operand' };
      const target = resolveSafePath(userFilesDir, args.join(' '));
      if (!fs.existsSync(target) || fs.statSync(target).isDirectory()) {
        return { output: `cat: ${args.join(' ')}: No such file` };
      }
      const stat = fs.statSync(target);
      if (stat.size > 128 * 1024) {
        return { output: 'cat: file too large to display in terminal (>128 KB)' };
      }
      return { output: fs.readFileSync(target, 'utf8') };
    }
    default:
      return {
        output: `Command '${cmd}' is not allowed in HIMAL Safe Terminal. Type 'help' for supported commands.`
      };
  }
}

export function createHimalServer({ dataDir = DATA_DIR, userFilesDir = USER_FILES_DIR } = {}) {
  const store = new HimalStore(dataDir);

  const server = http.createServer(async (req, res) => {
    applySecurityHeaders(res);

    const reqUrl = new URL(req.url || '/', `http://${req.headers.host || 'localhost'}`);
    const pathname = decodeURIComponent(reqUrl.pathname);
    const method = (req.method || 'GET').toUpperCase();

    try {
      // Static wallpapers
      if (method === 'GET' && pathname.startsWith('/wallpapers/')) {
        const name = path.basename(pathname.slice('/wallpapers/'.length));
        const full = resolveSafePath(WALLPAPERS_DIR, name);
        if (serveStaticFile(res, full)) return;
        return sendJson(res, 404, { error: 'Wallpaper not found' });
      }

      // Static branding assets (logo.svg, logo.png)
      if (method === 'GET' && pathname.startsWith('/branding/')) {
        const rel = pathname.slice('/branding/'.length);
        const full = resolveSafePath(BRANDING_DIR, rel);
        if (serveStaticFile(res, full)) return;
        return sendJson(res, 404, { error: 'Branding asset not found' });
      }

      // API Routes
      if (pathname === '/api/health' && method === 'GET') {
        return sendJson(res, 200, { status: 'ok', app: 'HIMAL OS', version: readVersion() });
      }

      if (pathname === '/api/about' && method === 'GET') {
        return sendJson(res, 200, {
          name: 'HIMAL OS',
          version: readVersion(),
          tagline: 'Free OS. Windows 7 look. Modern support.',
          edition: 'Desktop Environment (Web/Local) & Debian 12 ISO Build',
          author: 'Khemraj Bhattarai',
          license: 'MIT',
          repository: 'https://github.com/khemraj73-coder/HIMAL-OS'
        });
      }

      if (pathname === '/api/wallpapers' && method === 'GET') {
        return sendJson(res, 200, { wallpapers: listWallpapers() });
      }

      if (pathname === '/api/sysinfo' && method === 'GET') {
        return sendJson(res, 200, getSystemMetrics(userFilesDir));
      }

      if (pathname === '/api/settings' && method === 'GET') {
        return sendJson(res, 200, store.getAll());
      }

      if (pathname === '/api/settings' && (method === 'PATCH' || method === 'PUT')) {
        const body = await readJsonBody(req);
        const updated = store.update(body);
        return sendJson(res, 200, updated);
      }

      if (pathname === '/api/settings/reset' && method === 'POST') {
        const updated = store.reset();
        return sendJson(res, 200, updated);
      }

      if (pathname === '/api/recent-app' && method === 'POST') {
        const body = await readJsonBody(req);
        if (body.appId) store.recordRecentApp(String(body.appId).slice(0, 40));
        return sendJson(res, 200, { recentApps: store.getAll().recentApps });
      }

      if (pathname === '/api/backups' && method === 'GET') {
        return sendJson(res, 200, { backups: store.listBackups() });
      }

      if (pathname === '/api/backups' && method === 'POST') {
        const body = await readJsonBody(req);
        const created = store.createBackup(body.label || 'manual');
        return sendJson(res, 201, created);
      }

      if (pathname === '/api/backups/restore' && method === 'POST') {
        const body = await readJsonBody(req);
        const restored = store.restoreBackup(body.fileName);
        return sendJson(res, 200, { restored: true, settings: restored });
      }

      // Sandboxed File Manager API
      if (pathname === '/api/fs/list' && method === 'GET') {
        const rel = reqUrl.searchParams.get('path') || '';
        const target = resolveSafePath(userFilesDir, rel);
        if (!fs.existsSync(target) || !fs.statSync(target).isDirectory()) {
          return sendJson(res, 404, { error: 'Directory not found' });
        }
        const entries = fs.readdirSync(target).map((name) => {
          const full = path.join(target, name);
          const stat = fs.statSync(full);
          const entryRel = path.relative(userFilesDir, full).split(path.sep).join('/');
          return {
            name,
            path: entryRel,
            isDirectory: stat.isDirectory(),
            size: stat.isDirectory() ? 0 : stat.size,
            mtime: stat.mtime.toISOString(),
            ext: stat.isDirectory() ? '' : path.extname(name).toLowerCase()
          };
        });
        entries.sort((a, b) => {
          if (a.isDirectory !== b.isDirectory) return a.isDirectory ? -1 : 1;
          return a.name.localeCompare(b.name);
        });
        return sendJson(res, 200, {
          path: path.relative(userFilesDir, target).split(path.sep).join('/'),
          entries
        });
      }

      if (pathname === '/api/fs/read' && method === 'GET') {
        const rel = reqUrl.searchParams.get('path') || '';
        const target = resolveSafePath(userFilesDir, rel);
        if (!fs.existsSync(target) || fs.statSync(target).isDirectory()) {
          return sendJson(res, 404, { error: 'File not found' });
        }
        const stat = fs.statSync(target);
        if (stat.size > 1024 * 1024) {
          return sendJson(res, 413, { error: 'File exceeds 1 MB preview limit' });
        }
        return sendJson(res, 200, {
          path: path.relative(userFilesDir, target).split(path.sep).join('/'),
          name: path.basename(target),
          size: stat.size,
          mtime: stat.mtime.toISOString(),
          content: fs.readFileSync(target, 'utf8')
        });
      }

      if (pathname === '/api/fs/write' && method === 'POST') {
        const body = await readJsonBody(req);
        const rel = String(body.path || '');
        const target = resolveSafePath(userFilesDir, rel);
        if (target === path.resolve(userFilesDir)) {
          return sendJson(res, 400, { error: 'Invalid file path' });
        }
        ensureDir(path.dirname(target));
        fs.writeFileSync(target, String(body.content ?? ''), 'utf8');
        return sendJson(res, 200, {
          saved: true,
          path: path.relative(userFilesDir, target).split(path.sep).join('/')
        });
      }

      if (pathname === '/api/fs/mkdir' && method === 'POST') {
        const body = await readJsonBody(req);
        const parent = resolveSafePath(userFilesDir, body.parent || '');
        const name = validateFileName(body.name);
        const target = resolveSafePath(userFilesDir, path.join(path.relative(userFilesDir, parent), name));
        if (fs.existsSync(target)) {
          return sendJson(res, 409, { error: 'Folder already exists' });
        }
        fs.mkdirSync(target, { recursive: true });
        return sendJson(res, 201, { created: true, path: path.relative(userFilesDir, target).split(path.sep).join('/') });
      }

      if (pathname === '/api/fs/rename' && method === 'POST') {
        const body = await readJsonBody(req);
        const src = resolveSafePath(userFilesDir, body.path || '');
        if (!fs.existsSync(src) || src === path.resolve(userFilesDir)) {
          return sendJson(res, 404, { error: 'Item not found' });
        }
        const newName = validateFileName(body.newName);
        const dst = path.join(path.dirname(src), newName);
        resolveSafePath(userFilesDir, path.relative(userFilesDir, dst));
        if (fs.existsSync(dst)) {
          return sendJson(res, 409, { error: 'An item with that name already exists' });
        }
        fs.renameSync(src, dst);
        return sendJson(res, 200, { renamed: true, path: path.relative(userFilesDir, dst).split(path.sep).join('/') });
      }

      if (pathname === '/api/fs/copy' && method === 'POST') {
        const body = await readJsonBody(req);
        const src = resolveSafePath(userFilesDir, body.src || '');
        const dstDir = resolveSafePath(userFilesDir, body.dstDir || '');
        if (!fs.existsSync(src) || !fs.existsSync(dstDir)) {
          return sendJson(res, 404, { error: 'Source or destination not found' });
        }
        const base = path.basename(src);
        let dst = path.join(dstDir, base);
        if (fs.existsSync(dst)) {
          const ext = path.extname(base);
          const stem = path.basename(base, ext);
          dst = path.join(dstDir, `${stem} (copy)${ext}`);
        }
        fs.cpSync(src, dst, { recursive: true });
        return sendJson(res, 201, { copied: true, path: path.relative(userFilesDir, dst).split(path.sep).join('/') });
      }

      if (pathname === '/api/fs/delete' && method === 'POST') {
        const body = await readJsonBody(req);
        const target = resolveSafePath(userFilesDir, body.path || '');
        if (target === path.resolve(userFilesDir)) {
          return sendJson(res, 403, { error: 'Cannot delete sandbox root' });
        }
        if (!fs.existsSync(target)) {
          return sendJson(res, 404, { error: 'Item not found' });
        }
        fs.rmSync(target, { recursive: true, force: false });
        return sendJson(res, 200, { deleted: true });
      }

      if (pathname === '/api/fs/search' && method === 'GET') {
        const q = (reqUrl.searchParams.get('q') || '').trim().toLowerCase();
        if (!q) return sendJson(res, 200, { results: [] });
        const results = [];
        const walk = (dir, depth = 0) => {
          if (depth > 4 || results.length >= 100) return;
          for (const entry of fs.readdirSync(dir)) {
            const full = path.join(dir, entry);
            const stat = fs.statSync(full);
            if (entry.toLowerCase().includes(q)) {
              results.push({
                name: entry,
                path: path.relative(userFilesDir, full).split(path.sep).join('/'),
                isDirectory: stat.isDirectory(),
                size: stat.isDirectory() ? 0 : stat.size
              });
            }
            if (stat.isDirectory()) walk(full, depth + 1);
          }
        };
        walk(userFilesDir);
        return sendJson(res, 200, { results });
      }

      if (pathname === '/api/terminal/exec' && method === 'POST') {
        const body = await readJsonBody(req);
        const result = runSafeTerminalCommand(body.command, userFilesDir, store);
        return sendJson(res, 200, result);
      }

      // Unknown API route
      if (pathname.startsWith('/api/')) {
        return sendJson(res, 404, { error: 'API endpoint not found' });
      }

      // Serve static public assets
      const staticCandidate = resolveSafePath(PUBLIC_DIR, pathname === '/' ? 'index.html' : pathname);
      if (serveStaticFile(res, staticCandidate)) return;

      // SPA fallback to index.html
      if (serveStaticFile(res, path.join(PUBLIC_DIR, 'index.html'))) return;

      return sendJson(res, 404, { error: 'Not found' });
    } catch (err) {
      const code = err.statusCode || 500;
      return sendJson(res, code, { error: err.message || 'Internal server error' });
    }
  });

  return server;
}

const isMain = process.argv[1] && path.resolve(process.argv[1]) === __filename;
if (isMain) {
  const port = Number(process.env.PORT || 4173);
  const host = process.env.HOST || '0.0.0.0';
  const server = createHimalServer();
  server.listen(port, host, () => {
    console.log(`HIMAL OS Desktop v${readVersion()} running at http://${host}:${port}`);
  });
}
