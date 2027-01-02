# HIMAL OS — progress

## 2027-01-02 (monthly upgrade) — v0.4.1-alpha (main) → v0.5.0
Done: reviewed PR #2 (0.5.0-alpha tools) and built on it; premium About; update popup in all apps; himal-update self-update/rollback/history with SHA-256;
himal-os-tools .deb; welcome checklist + launcher; Notes/To-Do backup; proprietary license + THIRD_PARTY_NOTICES; CI (ci.yml) + release.yml; removed daily auto-release cron.

Open / next month:
- PR #1 (arena/8a4d21d4, a zero-dependency `desktop/` environment, basis of tags v0.3.0–v0.3.2) diverged from main; review and decide whether to port pieces.
- Draft release v0.3.2 (tag on the arena branch) is unpublished; decide to delete or keep as history.
- Run Build ISO (manual) and attach the ISO if ≤ 2 GB; trim package lists if it is larger.
- GPG-sign the .deb/SHA256SUMS; Nepali locale as default option in Calamares; first-boot setup app.
