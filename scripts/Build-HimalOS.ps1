param(
  [Parameter(Mandatory=$true)][string]$SourceIso,
  [Parameter(Mandatory=$true)][string]$WorkDir,
  [string]$Edition = "Windows 7 Ultimate",
  [switch]$SkipDrivers,
  [switch]$SkipUpdates
)

$ErrorActionPreference = "Stop"

function Assert-Admin {
  $id = [Security.Principal.WindowsIdentity]::GetCurrent()
  $p = New-Object Security.Principal.WindowsPrincipal($id)
  if (-not $p.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw "Run this script in an elevated (Admin) PowerShell."
  }
}

function Ensure-Dir([string]$Path) {
  if (-not (Test-Path $Path)) { New-Item -ItemType Directory -Force -Path $Path | Out-Null }
}

Assert-Admin

$SourceIso = (Resolve-Path $SourceIso).Path
$WorkDir = (Resolve-Path (New-Item -ItemType Directory -Force -Path $WorkDir)).Path
$src = Join-Path $WorkDir "source"
$mount = Join-Path $WorkDir "mount"
$drivers = Join-Path $WorkDir "drivers"
$updates = Join-Path $WorkDir "updates"
$out = Join-Path $WorkDir "output"
Ensure-Dir $src; Ensure-Dir $mount; Ensure-Dir $drivers; Ensure-Dir $updates; Ensure-Dir $out

Write-Host "== HIMAL OS Build ==" -ForegroundColor Cyan
Write-Host "Source ISO: $SourceIso"
Write-Host "Work dir:   $WorkDir"

# Extract ISO
Write-Host "Extracting ISO..." -ForegroundColor Cyan
$mounted = Mount-DiskImage -ImagePath $SourceIso -PassThru
try {
  $drive = ($mounted | Get-Volume).DriveLetter + ":"
  if (-not (Test-Path $drive)) { throw "Could not read mounted ISO drive." }
  robocopy $drive $src /E /NFL /NDL /NJH /NJS /NP | Out-Null
} finally {
  Dismount-DiskImage -ImagePath $SourceIso | Out-Null
}

$wim = Join-Path $src "sources\install.wim"
if (-not (Test-Path $wim)) { throw "install.wim not found. Provide a Windows 7 SP1 ISO (WIM-based)." }

# Find edition index
$images = Get-WindowsImage -ImagePath $wim
$match = $images | Where-Object { $_.ImageName -eq $Edition } | Select-Object -First 1
if (-not $match) {
  Write-Host "Available editions:" -ForegroundColor Yellow
  $images | Format-Table ImageIndex,ImageName
  throw "Edition '$Edition' not found. Re-run with -Edition <exact name>."
}
$index = $match.ImageIndex
Write-Host "Using edition: $Edition (Index $index)" -ForegroundColor Green

# Mount
Write-Host "Mounting image..." -ForegroundColor Cyan
Mount-WindowsImage -ImagePath $wim -Index $index -Path $mount | Out-Null

try {
  if (-not $SkipDrivers) {
    & "$PSScriptRoot\Integrate-Drivers.ps1" -MountDir $mount -DriversDir $drivers
  }
  if (-not $SkipUpdates) {
    & "$PSScriptRoot\Integrate-Updates.ps1" -MountDir $mount -UpdatesDir $updates
  }

  & "$PSScriptRoot\Apply-Tweaks.ps1" -MountDir $mount -ConfigDir (Join-Path $PSScriptRoot "..\config")

  # Copy post-install payload
  $dest = Join-Path $mount "HIMAL-OS"
  Ensure-Dir $dest
  Copy-Item (Join-Path $PSScriptRoot "..\post-install\*") $dest -Recurse -Force

  Write-Host "Committing image..." -ForegroundColor Cyan
  Dismount-WindowsImage -Path $mount -Save | Out-Null
}
catch {
  Write-Warning "Build failed: $($_.Exception.Message)"
  Write-Warning "Discarding mounted image..."
  Dismount-WindowsImage -Path $mount -Discard | Out-Null
  throw
}

# Copy unattend to ISO root
$unattend = Join-Path $PSScriptRoot "..\config\autounattend.xml"
if (Test-Path $unattend) {
  Copy-Item $unattend (Join-Path $src "autounattend.xml") -Force
}

# Build ISO
$outIso = Join-Path $out "HIMAL-OS-Win7-x64.iso"
& "$PSScriptRoot\Create-ISO.ps1" -SourceDir $src -OutputIso $outIso

Write-Host "Done." -ForegroundColor Green
Write-Host "Output: $outIso"
