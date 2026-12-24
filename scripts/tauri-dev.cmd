@echo off
setlocal EnableExtensions

set "ROOT=%~dp0.."
cd /d "%ROOT%" || exit /b 1

set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
if not exist "%VSWHERE%" (
  echo [blau] vswhere not found. Install "Build Tools for Visual Studio" with workload "Desktop development with C++".
  exit /b 1
)

for /f "usebackq tokens=*" %%i in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VSINSTALLPATH=%%i"

if not defined VSINSTALLPATH (
  for /f "usebackq tokens=*" %%i in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Workload.VCTools -property installationPath`) do set "VSINSTALLPATH=%%i"
)

if not defined VSINSTALLPATH (
  echo [blau] MSVC toolset not found. Open Visual Studio Installer -^> Modify -^> enable "Desktop development with C++" or "MSVC v143" + Windows SDK.
  exit /b 1
)

set "VCVARS=%VSINSTALLPATH%\VC\Auxiliary\Build\vcvars64.bat"
if not exist "%VCVARS%" (
  echo [blau] Missing vcvars64.bat at "%VCVARS%"
  exit /b 1
)

call "%VCVARS%" || exit /b 1

where link.exe >nul 2>nul
if errorlevel 1 (
  echo [blau] vcvars ran but link.exe still not on PATH.
  exit /b 1
)

set "CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER=rust-lld.exe"

npm run tauri:dev
