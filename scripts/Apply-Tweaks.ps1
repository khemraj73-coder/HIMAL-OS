param(
  [Parameter(Mandatory=$true)][string]$MountDir,
  [Parameter(Mandatory=$true)][string]$ConfigDir
)

$ErrorActionPreference = "Stop"
Write-Host "Applying HIMAL OS tweaks..." -ForegroundColor Cyan

# Load offline registry hives (SOFTWARE, SYSTEM, DEFAULT)
$hives = @(
  @{ Name="HKLM\HIMAL_SOFTWARE"; File=Join-Path $MountDir "Windows\System32\config\SOFTWARE" },
  @{ Name="HKLM\HIMAL_SYSTEM";   File=Join-Path $MountDir "Windows\System32\config\SYSTEM" },
  @{ Name="HKLM\HIMAL_DEFAULT";  File=Join-Path $MountDir "Windows\System32\config\DEFAULT" }
)

foreach ($h in $hives) {
  if (Test-Path $h.File) {
    reg load $h.Name $h.File | Out-Null
  }
}

try {
  # Performance: visual effects lighter (default user)
  reg add "HKLM\HIMAL_DEFAULT\Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects" /v VisualFXSetting /t REG_DWORD /d 2 /f | Out-Null
  reg add "HKLM\HIMAL_DEFAULT\Control Panel\Desktop" /v MenuShowDelay /t REG_SZ /d 100 /f | Out-Null
  reg add "HKLM\HIMAL_DEFAULT\Control Panel\Desktop\WindowMetrics" /v MinAnimate /t REG_SZ /d 0 /f | Out-Null

  # Disable Remote Registry service (can be enabled by user later)
  reg add "HKLM\HIMAL_SYSTEM\ControlSet001\Services\RemoteRegistry" /v Start /t REG_DWORD /d 4 /f | Out-Null

  # HIMAL branding
  reg add "HKLM\HIMAL_SOFTWARE\Microsoft\Windows\CurrentVersion\OEMInformation" /v Manufacturer /t REG_SZ /d "HIMAL OS (Personal Build)" /f | Out-Null
  reg add "HKLM\HIMAL_SOFTWARE\Microsoft\Windows\CurrentVersion\OEMInformation" /v Model /t REG_SZ /d "HIMAL OS Windows 7 Light" /f | Out-Null

  Write-Host "Registry tweaks applied." -ForegroundColor Green
}
finally {
  foreach ($h in $hives) {
    reg unload $h.Name 2>$null | Out-Null
  }
}

# Apply optional .reg file (informational copy; offline apply handled above)
$regFile = Join-Path $ConfigDir "tweaks.reg"
if (Test-Path $regFile) {
  Write-Host "Tweaks config found: $regFile"
}

Write-Host "Tweaks step finished." -ForegroundColor Green
