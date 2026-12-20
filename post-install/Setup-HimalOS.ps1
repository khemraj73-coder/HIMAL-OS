# HIMAL OS post-install setup (personal use)
# Run as Administrator after first login.

$ErrorActionPreference = "SilentlyContinue"

Write-Host "== HIMAL OS Post-Install ==" -ForegroundColor Cyan

# Power plan: High performance
try {
  powercfg -setactive SCHEME_MIN
  Write-Host "Power plan set to High performance."
} catch {}

# Disable hibernation to save disk (optional)
try {
  powercfg -h off
  Write-Host "Hibernation disabled."
} catch {}

# Show file extensions
reg add "HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced" /v HideFileExt /t REG_DWORD /d 0 /f | Out-Null

# Small performance tweaks
reg add "HKCU\Control Panel\Desktop" /v MenuShowDelay /t REG_SZ /d 100 /f | Out-Null
reg add "HKCU\Control Panel\Desktop\WindowMetrics" /v MinAnimate /t REG_SZ /d 0 /f | Out-Null

# Disable selected services from config (only if present)
$config = Join-Path $PSScriptRoot "..\config\services-disable.txt"
if (Test-Path $config) {
  Get-Content $config | ForEach-Object {
    $name = $_.Trim()
    if (-not $name -or $name.StartsWith('#')) { return }
    $svc = Get-Service -Name $name -ErrorAction SilentlyContinue
    if ($svc) {
      Set-Service -Name $name -StartupType Disabled -ErrorAction SilentlyContinue
      Stop-Service -Name $name -Force -ErrorAction SilentlyContinue
      Write-Host "Disabled service: $name"
    }
  }
}

Write-Host ""
Write-Host "Recommended next steps (manual, trusted sources):" -ForegroundColor Yellow
Write-Host " - Install chipset/storage/LAN/Wi-Fi/GPU drivers for your PC"
Write-Host " - Install VC++ runtimes, .NET 4.8, DirectX runtime"
Write-Host " - Install a Windows 7-compatible browser"
Write-Host " - Activate Windows with your own legal license/key"
Write-Host ""
Write-Host "Done. Restart recommended." -ForegroundColor Green
