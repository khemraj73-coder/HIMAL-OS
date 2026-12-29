# Changelog

## v0.5.0-alpha — 2026-12-29
- १५ नयाँ फिचर: Notes, To-Do, Timer, Shortcuts, About, USB Writer, Power Mode, Firewall, Driver Check, Default Apps, Calendar सुधार, Backup restore, Update सुधार, Smoothness tuning, Daily ISO release
- Stability: manifest.json मान्य JSON, desktop-shell fallback, sw-update cache सुधार, version sync
- Daily GitHub Actions workflow ले version bump गरेर ISO release गर्छ
- ISO build सुधार: ISO नाम `himal-os-<version>-amd64.iso`, `.sha256` फाइल, Calamares sequence पूरा (initramfs, grubcfg, sources-media, bootloader-config), `himal-installer` launcher, UEFI Secure Boot (shim + signed grub), boot options (Asia/Kathmandu, serial console), d-i हटाइयो
- Cleanup: desktop/config फाइलहरूबाट UTF-8 BOM हटाइयो, duplicate/heavy packages (qbittorrent, gnome-disk-utility, playonlinux, papirus-icon-theme) हटाइयो, workflow मा QEMU boot marker check र release notes सुधार
- Release: ISO 2 GB भन्दा ठूलो भए 1800 MB parts मा बाँडेर REASSEMBLE.txt सहित अपलोड हुन्छ; Windows 7 theme clone fail भए Greybird/elementary fallback

## v0.4.1-alpha — 2026-12-29
- दैनिक स्वचालित अपडेट (नयाँ संस्करण जारी)
