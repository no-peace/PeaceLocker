@echo off
setlocal EnableExtensions EnableDelayedExpansion
title PeaceVault Build

echo.
echo  PeaceVault - C++17 Windows Build
echo  =================================
echo.

set "MISSING="
for %%f in (main.cpp config.cpp monitor.cpp gui.cpp tray.cpp capture.cpp controller.cpp security.cpp splash.cpp) do (
    if not exist "src\%%f" set "MISSING=!MISSING! src\%%f"
)
if not "!MISSING!"=="" (
    echo [ERROR] Missing source files:!MISSING!
    exit /b 1
)

set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
if not exist "%VSWHERE%" set "VSWHERE=%ProgramFiles%\Microsoft Visual Studio\Installer\vswhere.exe"
if not exist "%VSWHERE%" (
    echo [ERROR] Visual Studio Installer vswhere.exe was not found.
    echo Install Visual Studio 2022 Build Tools with Desktop development with C++.
    exit /b 1
)

set "VSDIR="
for /f "usebackq delims=" %%i in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2^>nul`) do set "VSDIR=%%i"
if not defined VSDIR (
    echo [ERROR] MSVC x64 tools were not found.
    echo Install the Desktop development with C++ workload.
    exit /b 1
)

set "VCVARS=%VSDIR%\VC\Auxiliary\Build\vcvars64.bat"
if not exist "%VCVARS%" (
    echo [ERROR] MSVC environment script not found: "%VCVARS%"
    exit /b 1
)

call "%VCVARS%" >nul
if errorlevel 1 (
    echo [ERROR] Failed to initialize the MSVC x64 environment.
    exit /b 1
)

where cl.exe >nul 2>&1
if errorlevel 1 (
    echo [ERROR] cl.exe is unavailable after initializing MSVC.
    exit /b 1
)

echo [OK] MSVC x64 environment ready.
echo [BUILD] Compiling PeaceVault...
echo.

cl.exe /nologo /W3 /O2 /std:c++17 /EHsc ^
    /DUNICODE /D_UNICODE /DWIN32 /D_WIN32_WINNT=0x0A00 /Isrc ^
    src\config.cpp src\monitor.cpp src\gui.cpp src\tray.cpp ^
    src\main.cpp src\capture.cpp src\controller.cpp src\security.cpp src\splash.cpp ^
    /Fe:PeaceVault.exe ^
    /link /SUBSYSTEM:WINDOWS ^
    bcrypt.lib shell32.lib comdlg32.lib ole32.lib oleaut32.lib ^
    user32.lib gdi32.lib advapi32.lib shlwapi.lib comctl32.lib ^
    ntdll.lib msimg32.lib mfplat.lib mfreadwrite.lib mfuuid.lib ^
    windowscodecs.lib winhttp.lib wininet.lib gdiplus.lib version.lib ^
    Wtsapi32.lib dwmapi.lib uiautomationcore.lib

if errorlevel 1 (
    echo.
    echo [FAILED] Build failed. Review the compiler output above.
    exit /b 1
)

del /q *.obj 2>nul
echo.
echo [SUCCESS] Built PeaceVault.exe
echo.
endlocal
