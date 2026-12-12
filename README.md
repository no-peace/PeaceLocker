# PeaceVault

PeaceVault is a native Windows desktop application written in C++17. The active application source is in src/. The Rust rewrite has been removed.

## Requirements
- Windows 10 or Windows 11, 64-bit
- Visual Studio 2022 or Visual Studio Build Tools with the Desktop development with C++ workload
- MSVC x64 toolset and a Windows 10/11 SDK
- Git, if cloning or updating the repository

No Rust toolchain, Cargo, API key, or external encryption service is required to build this C++ project.

## Build
Open PowerShell in the repository root and run:

    .\build.bat

The script locates Visual Studio using vswhere, initializes the x64 MSVC environment, and compiles the C++17 files in src/. On success it creates PeaceVault.exe in the repository root.

## Manual build
From an x64 Native Tools Command Prompt for Visual Studio:

    cl.exe /nologo /W3 /O2 /std:c++17 /EHsc /DUNICODE /D_UNICODE /DWIN32 /D_WIN32_WINNT=0x0A00 /Isrc src\config.cpp src\monitor.cpp src\gui.cpp src\tray.cpp src\main.cpp src\capture.cpp src\controller.cpp src\security.cpp src\splash.cpp /Fe:PeaceVault.exe /link /SUBSYSTEM:WINDOWS bcrypt.lib shell32.lib comdlg32.lib ole32.lib oleaut32.lib user32.lib gdi32.lib advapi32.lib shlwapi.lib comctl32.lib ntdll.lib msimg32.lib mfplat.lib mfreadwrite.lib mfuuid.lib windowscodecs.lib winhttp.lib wininet.lib gdiplus.lib version.lib Wtsapi32.lib dwmapi.lib uiautomationcore.lib

## Project layout
- src/ — active C++ application source and headers
- build.bat — Windows/MSVC build script
- og_files/ — retained legacy reference material and the previously built executable; not used by the build
- logo.png — retained project image asset

## Notes
This repository has returned to the original C++ codebase. The Rust workspace, Cargo lockfile, Rust-specific CI workflow, Rust rewrite documentation, and Rust build script are no longer part of the active project.

Review the source and test the application on your own Windows system before relying on security-sensitive behavior. This README describes the build setup; it is not an independent security certification.
