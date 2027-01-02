# Changelog

## v0.5.0 — 2027-01-02
यो release मा सिधै install गर्न मिल्ने `himal-os-tools` .deb र SHA256SUMS छन्।

**नयाँ / New**
- Premium About app (glass design, animated version, developer branding, license, live update check) — `himal-about` अब यो पेज खोल्छ (`--cli` ले terminal info)
- Update popup सबै HIMAL एपमा: GitHub Releases जाँच (8s timeout, offline मा चुपचाप, online भएपछि backoff सहित फेरि), "अहिले अपडेट गर्नुहोस्" / "पछि" / "यो संस्करण छोड्नुहोस्"
- `himal-update --check | --self-update | --rollback | --history`: .deb डाउनलोड, SHA-256 जाँच, असफल भए पुरानो संस्करण नै, अघिल्लो package बाट rollback, update history log
- `himal-os-tools` Debian package (HIMAL एप र tools) — HIMAL OS र Debian 12/Ubuntu मा सिधै install
- Welcome app नयाँ: पहिलो-सेटअप checklist (प्रगति सुरक्षित), सबै offline HIMAL एपमा सिधा launcher, `himal-welcome --disable-autostart/--enable-autostart`
- Notes र To-Do: JSON backup export/import (de-duplicate र validation सहित); To-Do मा "Clear completed"
- Light/Dark theme र EN/ने भाषा switch (About), offline/online सूचना
- CI (`ci.yml`): QA smoke, ShellCheck, JS unit tests, himal-update integration tests, Playwright UI tests (360/412/768/1366, offline, popup), .deb build
- Release workflow (`release.yml`): tag मा .deb + SHA256SUMS + notes सहित GitHub Release; ISO build छुट्टै job (best effort, ≤2 GB भए मात्र attach)

**Bug fix**
- बिग्रिएको localStorage ले Notes/To-Do crash हुँदैन (पुरानो डेटा `.corrupt.*` key मा सुरक्षित)
- `himal-update` मा टाइमआउट; इन्टरनेट नभए स्पष्ट सन्देश
- हरेक दिन आफैं version bump गरेर main मा push र release गर्ने cron हटाइयो (review नभएको release रोक्न)
- काम नगर्ने `desktop-shell.js`, `sw-update.js`, `manifest.json` हटाइयो (कुनै पेजले load गर्दैनथ्यो; README का गलत "Windows/Android PWA" दाबी सच्याइयो)

**License / branding**
- Source-available proprietary license: Copyright (c) 2026 Khemraj Bhattarai. All rights reserved. (v0.5.0 अघिका release MIT मै रहन्छन्)
- `THIRD_PARTY_NOTICES.md`; ISO publisher, /etc/issue, os-info मा Khemraj Bhattarai · KRB — Developer • Builder • Innovator

**Included from the unreleased 0.5.0-alpha work (PR #2)**
- १५ नयाँ फिचर: Notes, To-Do, Timer, Shortcuts, About, USB Writer, Power Mode, Firewall, Driver Check, Default Apps, Calendar सुधार, Backup restore, Update सुधार, Smoothness tuning, Daily ISO release
- Stability: manifest.json मान्य JSON, desktop-shell fallback, sw-update cache सुधार, version sync
- Daily GitHub Actions workflow ले version bump गरेर ISO release गर्छ
- ISO build सुधार: ISO नाम `himal-os-<version>-amd64.iso`, `.sha256` फाइल, Calamares sequence पूरा (initramfs, grubcfg, sources-media, bootloader-config), `himal-installer` launcher, UEFI Secure Boot (shim + signed grub), boot options (Asia/Kathmandu, serial console), d-i हटाइयो
- Cleanup: desktop/config फाइलहरूबाट UTF-8 BOM हटाइयो, duplicate/heavy packages (qbittorrent, gnome-disk-utility, playonlinux, papirus-icon-theme) हटाइयो, workflow मा QEMU boot marker check र release notes सुधार
- Release: ISO 2 GB भन्दा ठूलो भए 1800 MB parts मा बाँडेर REASSEMBLE.txt सहित अपलोड हुन्छ; Windows 7 theme clone fail भए Greybird/elementary fallback

## v0.4.1-alpha — 2026-12-29
- दैनिक स्वचालित अपडेट (नयाँ संस्करण जारी)
