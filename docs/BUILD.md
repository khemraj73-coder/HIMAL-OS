# Build Guide (Personal Use)

## 1. Prepare

- Windows host (Admin PowerShell)
- Legal Windows 7 SP1 x64 ISO (source)
- `oscdimg.exe` (Windows ADK Deployment Tools) for ISO creation
- Enough space (10+ GB)

## 2. Put inputs

Recommended layout:

```text
D:\HIMAL-Work\
  source\        # extracted Windows 7 ISO contents
  mount\         # DISM mount point
  drivers\       # USB3/NVMe/LAN/Wi-Fi drivers (.inf)
  updates\       # .msu/.cab updates (optional)
  output\        # final ISO
```

## 3. Run build

```powershell
Set-ExecutionPolicy Bypass -Scope Process -Force
cd path\to\HIMAL-OS\scripts
.\Build-HimalOS.ps1 -SourceIso "D:\ISOs\Win7SP1x64.iso" -WorkDir "D:\HIMAL-Work" -Edition "Windows 7 Ultimate"
```

The script will:
- copy source files to work dir
- mount `install.wim` (selected edition index)
- integrate drivers/updates (if present)
- apply registry tweaks
- copy post-install files
- commit WIM
- build `HIMAL-OS-Win7-x64.iso` (if `oscdimg` found)

## 4. Install

- Create bootable USB with Rufus/Ventoy (personal use).
- Install normally using your own legal key/license.
- Run `post-install\Setup-HimalOS.ps1` as admin after first login.

## Notes

- Test in a VM first.
- Keep a backup of your original ISO.
- If DISM commit fails, discard mount: `DISM /Unmount-Wim /MountDir:D:\HIMAL-Work\mount /Discard`.
