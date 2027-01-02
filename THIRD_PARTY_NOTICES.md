# Third-party notices

HIMAL OS's own files are covered by [LICENSE](LICENSE) (Copyright (c) 2026 Khemraj Bhattarai).
The following third-party components are used and keep their own licenses. HIMAL OS claims no ownership of them.

| Component | Where it is used | License |
|---|---|---|
| Debian GNU/Linux 12 packages (kernel, Xfce, Firefox ESR, Calamares, LightDM, fonts, firmware …) | Installed into the ISO from Debian mirrors by `live-build` | Each package's own license; see `/usr/share/doc/<package>/copyright` in the system |
| Non-free firmware packages (`firmware-*`, microcode) | ISO, for hardware support | Vendor redistribution licenses shipped with each package |
| Windows 7 GTK theme and icon theme, B00merang Project | Downloaded at build time by `010-himal-branding.hook.chroot` (optional) | GPL-3.0 (see the upstream repositories) |
| Noto fonts (Google) | Debian packages `fonts-noto-*` | SIL Open Font License 1.1 |
| Flathub remote | Added at build time | Each Flatpak app has its own license |

Wallpapers under `branding/wallpapers/` and `build/config/includes.chroot/usr/share/backgrounds/himal/` were added to this repository by the owner for HIMAL OS.
If you believe any file here is yours and is used without permission, write to Khemraj73@gmail.com and it will be removed.
