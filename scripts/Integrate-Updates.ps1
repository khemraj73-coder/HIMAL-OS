param(
  [Parameter(Mandatory=$true)][string]$MountDir,
  [Parameter(Mandatory=$true)][string]$UpdatesDir
)

$ErrorActionPreference = "Stop"
if (-not (Test-Path $UpdatesDir)) { Write-Host "No updates dir: $UpdatesDir (skip)"; exit 0 }
$pkgs = Get-ChildItem -Path $UpdatesDir -Include *.msu,*.cab -File -ErrorAction SilentlyContinue
if (-not $pkgs) { Write-Host "No .msu/.cab updates found in $UpdatesDir (skip)"; exit 0 }

Write-Host "Integrating updates from $UpdatesDir ..." -ForegroundColor Cyan
foreach ($pkg in $pkgs | Sort-Object Name) {
  Write-Host " - $($pkg.Name)"
  try {
    Add-WindowsPackage -Path $MountDir -PackagePath $pkg.FullName -ErrorAction Stop | Out-Null
  } catch {
    Write-Warning "Failed: $($pkg.Name) - $($_.Exception.Message)"
  }
}
Write-Host "Updates integration step finished." -ForegroundColor Green
