# Drivers and Updates (Personal Use)

Windows 7 needs manual help for modern hardware. Add only packages you trust and are legally obtained.

## Recommended integrations

### Drivers (put in `WorkDir\drivers`)
- USB 3.x (Intel/AMD/Vendor)
- NVMe storage driver
- LAN/Wi-Fi driver for your target PC
- Chipset/graphics driver (optional in image; often better post-install)

Integrate with:
```powershell
.\Integrate-Drivers.ps1 -MountDir "D:\HIMAL-Work\mount" -DriversDir "D:\HIMAL-Work\drivers"
```

### Updates (put in `WorkDir\updates`)
- Windows 7 SP1 (must already be in base ISO)
- Servicing Stack Update
- Convenience Rollup / security rollups you have
- .NET updates

Integrate with:
```powershell
.\Integrate-Updates.ps1 -MountDir "D:\HIMAL-Work\mount" -UpdatesDir "D:\HIMAL-Work\updates"
```

## Runtimes (post-install recommended)
- VC++ Redistributables (2005-2022 as needed)
- .NET Framework 4.8 (Win7-compatible)
- DirectX End-User Runtime

## Browser / modern apps
Windows 7 support depends on app vendor. For personal use, prefer browsers/apps that still offer Win7-compatible builds or ESR/fork options you trust. Install after first boot.
