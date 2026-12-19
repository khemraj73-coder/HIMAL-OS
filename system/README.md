# System

Base system configuration for HIMAL OS.

## v0.1 defaults

- Base: Debian 12 (bookworm)
- Init: systemd (Debian default)
- Network: NetworkManager
- Firewall: planned (`ufw` default)
- Filesystem: ext4 default (installer option)
- Locales: English included; Nepali locale support planned

System-level configs are applied via `build/config/includes.chroot/` and `build/config/hooks/normal/`.
