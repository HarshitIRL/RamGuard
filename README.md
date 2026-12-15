# RamGuard

A tiny, fast Windows RAM optimizer written in pure Rust — no external crates.
White + orange popup dashboard, live-percent tray icon, fully free.

## What it does
- Every few seconds it asks Windows to trim RAM: `NtSetSystemInformation` with
  `MemoryEmptyWorkingSets` and `MemoryPurgeStandbyList`, plus `EmptyWorkingSet`
  on all user processes (the standard "optimize" sweep other tools use).
- Live tray icon that shows your current RAM usage as a big percentage.
- Popup dashboard: big % readout, "freed" counter, sweep interval chips
  (1s / 3s / 10s / Off), and an OPTIMIZE NOW button for an instant sweep.
- Single-instance guard: launching it twice just re-opens the dashboard.

## Safety
- It never terminates any process. The sweep only asks Windows to drop
  cached/standby pages — running apps keep working exactly as before.
- No network access, no telemetry, no accounts, no external dependencies.

## Build
1. Install Rust: https://rustup.rs
2. `powershell -ExecutionPolicy Bypass -File build.ps1`
3. exe lands in `%USERPROFILE%\Tools\RamGuard\ramguard.exe`

## Run
- `ramguard.exe` — dashboard opens immediately.
- `ramguard.exe --tray` — silent, tray icon only.

## Optional: auto-start at boot (hidden tray)
Right-click `admin_setup.ps1` → *Run with PowerShell* as Administrator,
or from an elevated terminal: `powershell -ExecutionPolicy Bypass -File admin_setup.ps1`
This creates a `RamGuard` scheduled task (on logon, highest rights, `--tray`).

## Notes
- `MemoryPurgeStandbyList` needs elevated rights; the scheduled task provides them.
  Without elevation the working-set trim still works, standby purge is skipped.
- All window drawing is custom GDI in a single DIB — no UI framework, no bloat.
