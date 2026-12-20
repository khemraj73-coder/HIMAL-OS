# Architecture (v0.1)

## Base
- Debian 12 (bookworm) amd64
- Linux kernel (Debian stable) + firmware packages

## Desktop
- Xfce 4.18 (lightweight)
- Win7-style layout: bottom panel, HIMAL/Start menu, task buttons, tray, clock
- Arc/Papirus theme + HIMAL wallpaper/branding

## App support
- Native Linux apps (.deb)
- Flatpak + AppImage
- Windows app compatibility layer: Wine (win32/win64) + winetricks (best-effort; app compatibility varies)

## Installer
- Calamares

## Boot
- UEFI + legacy BIOS (amd64)
