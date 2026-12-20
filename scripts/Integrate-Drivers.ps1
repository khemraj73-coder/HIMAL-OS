param(
  [Parameter(Mandatory=$true)][string]$MountDir,
  [Parameter(Mandatory=$true)][string]$DriversDir
)

$ErrorActionPreference = "Stop"
if (-not (Test-Path $DriversDir)) { Write-Host "No drivers dir: $DriversDir (skip)"; exit 0 }
$infs = Get-ChildItem -Path $DriversDir -Recurse -Filter *.inf -ErrorAction SilentlyContinue
if (-not $infs) { Write-Host "No .inf drivers found in $DriversDir (skip)"; exit 0 }

Write-Host "Integrating drivers from $DriversDir ..." -ForegroundColor Cyan
Add-WindowsDriver -Path $MountDir -Driver $DriversDir -Recurse -ErrorAction Continue
Write-Host "Drivers integration step finished." -ForegroundColor Green
