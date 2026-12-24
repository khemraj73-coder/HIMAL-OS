import path from 'node:path';
import fs from 'node:fs';

/**
 * Security headers applied to every HTTP response.
 */
export function applySecurityHeaders(res) {
  res.setHeader('X-Content-Type-Options', 'nosniff');
  res.setHeader('X-Frame-Options', 'SAMEORIGIN');
  res.setHeader('Referrer-Policy', 'strict-origin-when-cross-origin');
  res.setHeader(
    'Content-Security-Policy',
    "default-src 'self'; img-src 'self' data: blob:; style-src 'self' 'unsafe-inline'; script-src 'self'; connect-src 'self'; font-src 'self' data:"
  );
  res.setHeader('Permissions-Policy', 'camera=(), microphone=(), geolocation=()');
}

/**
 * Resolves a user-supplied relative path safely inside `rootDir`.
 * Throws an Error if the path escapes `rootDir` (path traversal protection).
 */
export function resolveSafePath(rootDir, userPath = '') {
  const normalizedRoot = path.resolve(rootDir);
  const cleaned = String(userPath || '').replace(/\0/g, '');
  const candidate = path.resolve(normalizedRoot, cleaned.replace(/^[/\\]+/, ''));
  if (candidate !== normalizedRoot && !candidate.startsWith(normalizedRoot + path.sep)) {
    const err = new Error('Access denied: path escapes sandbox root');
    err.statusCode = 403;
    throw err;
  }
  return candidate;
}

/**
 * Validate a filename (no path separators, no null bytes, not . or ..).
 */
export function validateFileName(name) {
  if (typeof name !== 'string') {
    const err = new Error('Name must be a string');
    err.statusCode = 400;
    throw err;
  }
  const trimmed = name.trim();
  if (!trimmed || trimmed === '.' || trimmed === '..' || /[/\\\0]/.test(trimmed) || trimmed.length > 255) {
    const err = new Error('Invalid file or folder name');
    err.statusCode = 400;
    throw err;
  }
  return trimmed;
}

/**
 * Read a JSON request body safely with a size limit.
 */
export function readJsonBody(req, maxBytes = 2 * 1024 * 1024) {
  return new Promise((resolve, reject) => {
    let size = 0;
    const chunks = [];
    req.on('data', (chunk) => {
      size += chunk.length;
      if (size > maxBytes) {
        const err = new Error('Payload too large');
        err.statusCode = 413;
        req.destroy();
        reject(err);
        return;
      }
      chunks.push(chunk);
    });
    req.on('end', () => {
      if (chunks.length === 0) return resolve({});
      try {
        const parsed = JSON.parse(Buffer.concat(chunks).toString('utf8'));
        resolve(parsed);
      } catch {
        const err = new Error('Invalid JSON payload');
        err.statusCode = 400;
        reject(err);
      }
    });
    req.on('error', reject);
  });
}

/**
 * Send a JSON response with status code.
 */
export function sendJson(res, statusCode, payload) {
  const body = JSON.stringify(payload);
  res.writeHead(statusCode, {
    'Content-Type': 'application/json; charset=utf-8',
    'Cache-Control': 'no-store',
    'Content-Length': Buffer.byteLength(body)
  });
  res.end(body);
}

/**
 * Ensure directory exists.
 */
export function ensureDir(dirPath) {
  fs.mkdirSync(dirPath, { recursive: true });
}
