@echo off
setlocal
for /f %%i in ('powershell -NoProfile -Command "Get-Date -Format yyyyMMdd-HHmmss"') do set "STAMP=%%i"
for %%i in ("%~dp0..") do set "BM_NEWCOMER=%%~fi\src-tauri\target\newcomer\%STAMP%"
echo Empty launcher folder: %BM_NEWCOMER%
call "%~dp0tauri-dev.cmd"
