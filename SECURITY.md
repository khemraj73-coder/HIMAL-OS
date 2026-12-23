# Security Policy

## Reporting a Vulnerability

If you discover a security issue in HIMAL OS (either the Debian 12 ISO build configuration or the `desktop/` environment), please report it privately via email to **khemraj73@gmail.com** rather than opening a public issue.

## Security Design Principles

- **Sandboxed File Manager:** All file API calls in `desktop/server.mjs` validate paths via `resolveSafePath()` to prevent directory traversal (`../`) and null-byte injection.
- **No Arbitrary Shell Execution:** The built-in HIMAL Safe Terminal only permits an explicit allowlist of safe read-only commands.
- **HTTP Security Headers:** Strict CSP, `X-Content-Type-Options: nosniff`, `X-Frame-Options: SAMEORIGIN`, and `Referrer-Policy` headers are applied to every response.
- **Atomic Persistence & Integrity:** Configuration writes are atomic (write temp + rename). Manual and pre-reset backups include a SHA-256 digest checked before restore.
- **Zero Telemetry & No Secrets:** HIMAL OS collects no telemetry and stores no plaintext credentials or hardcoded secrets in source code.
