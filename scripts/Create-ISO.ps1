param(
  [Parameter(Mandatory=$true)][string]$SourceDir,
  [Parameter(Mandatory=$true)][string]$OutputIso
)

$ErrorActionPreference = "Stop"

$oscdimg = $null
$candidates = @(
  "$env:ProgramFiles(x86)\Windows Kits\10\Assessment and Deployment Kit\Deployment Tools\amd64\Oscdimg\oscdimg.exe",
  "$env:ProgramFiles\Windows Kits\10\Assessment and Deployment Kit\Deployment Tools\amd64\Oscdimg\oscdimg.exe"
)
foreach ($c in $candidates) { if (Test-Path $c) { $oscdimg = $c; break } }
if (-not $oscdimg) {
  $cmd = Get-Command oscdimg.exe -ErrorAction SilentlyContinue
  if ($cmd) { $oscdimg = $cmd.Source }
}

if (-not $oscdimg) {
  Write-Warning "oscdimg.exe not found. ISO not created. Install Windows ADK (Deployment Tools) or create ISO manually."
  Write-Host "Source ready at: $SourceDir"
  exit 0
}

$bootEtfs = Join-Path $SourceDir "boot\etfsboot.com"
$efiBoot = Join-Path $SourceDir "efi\microsoft\boot\efisys.bin"
if (-not (Test-Path $bootEtfs)) { throw "Missing boot file: $bootEtfs" }

$outDir = Split-Path $OutputIso -Parent
if (-not (Test-Path $outDir)) { New-Item -ItemType Directory -Force -Path $outDir | Out-Null }
if (Test-Path $OutputIso) { Remove-Item $OutputIso -Force }

Write-Host "Building ISO with oscdimg..." -ForegroundColor Cyan
if (Test-Path $efiBoot) {
  & $oscdimg -m -o -u2 -udfver102 -bootdata:2#p0,e,b"$bootEtfs"#pEF,e,b"$efiBoot" $SourceDir $OutputIso
} else {
  & $oscdimg -m -o -u2 -udfver102 -b"$bootEtfs" $SourceDir $OutputIso
}

if ($LASTEXITCODE -ne 0) { throw "oscdimg failed with exit code $LASTEXITCODE" }
Write-Host "ISO created: $OutputIso" -ForegroundColor Green
