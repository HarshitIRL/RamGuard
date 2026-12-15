# admin_setup.ps1 — OPTIONAL: silent auto-start at every boot (run as Administrator)
# Creates a scheduled task that starts RamGuard hidden in the tray with highest rights.
$ErrorActionPreference = "Continue"
$root = Join-Path $env:USERPROFILE "Tools\RamGuard"
$exe  = Join-Path $root "ramguard.exe"
if (-not (Test-Path $exe)) { Write-Host "Build first (build.ps1)"; exit }
Get-Process ramguard -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
schtasks /end /tn RamGuard 2>$null | Out-Null
schtasks /create /tn RamGuard /sc onlogon /rl HIGHEST /f /tr "`"$exe`" --tray"
schtasks /run /tn RamGuard
Write-Host "RamGuard task installed. It will auto-start in the tray at every sign-in."
