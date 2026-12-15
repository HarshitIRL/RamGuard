# build.ps1 — build RamGuard in release mode
# Requires: Rust (https://rustup.rs). Run: powershell -ExecutionPolicy Bypass -File build.ps1
$ErrorActionPreference = "Continue"
$root = Join-Path $env:USERPROFILE "Tools\RamGuard"
$proj = Join-Path $root "project"
New-Item -ItemType Directory -Force -Path $proj | Out-Null
if (-not (Test-Path (Join-Path $proj "Cargo.toml"))) {
    Copy-Item "$PSScriptRoot\Cargo.toml" $proj -Force
    Copy-Item "$PSScriptRoot\src" $proj -Recurse -Force
}
Set-Location $proj
cargo build --release
$exe = Join-Path $proj "target\release\ramguard.exe"
if (Test-Path $exe) {
    Copy-Item $exe (Join-Path $root "ramguard.exe") -Force
    Write-Host "BUILD OK -> $root\ramguard.exe"
    Write-Host "Run it:  $root\ramguard.exe            (shows dashboard)"
    Write-Host "Tray:    $root\ramguard.exe --tray    (silent, tray only)"
} else {
    Write-Host "BUILD FAILED - see cargo output above"
}
