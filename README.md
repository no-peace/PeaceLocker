# PeaceVault

PeaceVault is an experimental Windows desktop application written in Rust. It currently provides a PIN-gated encrypted configuration store, rule management, and optional read-only process, File Explorer, and browser observation.

> [!CAUTION]
> **This is not a production security product.** The Rust rewrite has not been verified by a successful build/test run in the current development environment, has not completed Windows runtime testing or independent security review, and does not enforce blocking. Do not rely on it to protect files, stop applications, block websites, or secure sensitive data. The `Block` rule action is currently a policy label only.

The Rust application is on `main`. The original C/C++ implementation and legacy executable are retained under `og_files/` for reference only; they are not built into the Rust application.

## Contents

- [What currently works](#what-currently-works)
- [What is not implemented](#what-is-not-implemented)
- [Requirements](#requirements)
- [Install the development tools](#install-the-development-tools)
- [Download the source](#download-the-source)
- [Build and launch](#build-and-launch)
- [First launch and setup](#first-launch-and-setup)
- [Using PeaceVault](#using-peacevault)
- [Where data is stored](#where-data-is-stored)
- [Validation commands](#validation-commands)
- [Troubleshooting](#troubleshooting)
- [Security and privacy notes](#security-and-privacy-notes)
- [Project structure](#project-structure)
- [Project documentation](#project-documentation)

## What currently works

| Component | Current behavior |
|---|---|
| Desktop application | Native egui application with Overview, Protection, Monitoring, Rules, Activity, Security, Notifications, and Settings sections |
| First-run security setup | Create a 6–128 UTF-8-byte PIN/passphrase and initialize the encrypted store on Windows |
| Unlock and lock | Unlock with the configured passphrase; explicitly lock and clear in-memory rules |
| Recovery codes | Generate and display eight one-time 128-bit recovery codes during setup |
| PIN authentication | Argon2id verifier, persisted failed-attempt state, and a three-failure/six-hour lockout |
| Encrypted configuration | AES-256-GCM payload encryption, a fresh data-encryption key (DEK) per save, and current-user Windows DPAPI protection of the DEK |
| Rule management | Create, edit, enable/disable, and delete process-name, executable-path, folder-path, and browser-host rules; persist them in the encrypted Windows configuration |
| Process observation | Optional Windows process snapshot polling with process-creation-time identity and PID-reuse handling |
| File Explorer observation | Optional COM STA polling of filesystem-backed Explorer folder locations |
| Browser observation | Optional UI Automation observation of the foreground address bar for supported browsers; only normalized hostnames are retained |
| Activity panel | Current in-memory event counters, latest event, rule-match count, and dropped-event count |
| Legacy text parser | Read-only parser for supported legacy key/value settings; legacy credentials are not migrated |

The observers are opt-in and read-only. The first successful process snapshot is a baseline, so processes already running when monitoring starts are not reported as new starts. Explorer monitoring similarly establishes an initial baseline. Browser observation is limited to the foreground supported browser and known address-bar AutomationIds.

Supported browser process names currently include Chrome, Edge, Firefox, Brave, Vivaldi, and Opera. Browser UI Automation identifiers can vary by browser version; runtime compatibility has not yet been validated across versions.

## What is not implemented

These limitations are important:

- **No enforcement:** PeaceVault does not suspend or terminate processes, deny folder access, or block browser navigation. A matching `Block` rule does not block anything.
- **No recovery or PIN management UI:** Recovery-code consumption and PIN-change operations exist in the Windows security-session API and have source-level tests, but the desktop UI does not expose those workflows yet.
- **No recovery UI after losing the passphrase:** Do not assume the displayed recovery codes can currently unlock the app through the interface.
- No durable event history; activity is in-memory and is lost when the app exits.
- No notification delivery or webhook requests.
- Settings such as automatic startup and shell integration are not connected to editable UI controls.
- No automatic startup, system-tray integration, watchdog, or Explorer context-menu integration.
- No migration preview/confirmation workflow. The legacy parser is not a complete migration tool.
- No explicit verification/hardening of the configuration directory ACLs, reparse-point handling, or cross-process single-instance locking.
- No TPM-backed key protection.
- No installer, signed release package, or completed Windows runtime test suite.

See [docs/IMPLEMENTATION_STATUS.md](docs/IMPLEMENTATION_STATUS.md) and [docs/PEACELOCKER_V2_ROADMAP.md](docs/PEACELOCKER_V2_ROADMAP.md) for implementation status and remaining work.

## Requirements

The primary development target is **64-bit Windows 10 or Windows 11**.

You need:

1. **Git for Windows** — to clone and update the source.
2. **Rust stable** — installed using rustup.
3. **rustfmt and Clippy** — Rust formatting and lint components.
4. **Visual Studio 2022 Build Tools** or Visual Studio 2022 with the **Desktop development with C++** workload and a Windows SDK. This provides the MSVC linker and Windows native build tools used by dependencies.
5. A PowerShell terminal.

The workspace uses Rust edition 2024 and declares Rust 1.85 as its minimum version. Install the current stable toolchain rather than pinning to an older compiler.

No API key, external encryption service, or cloud account is required. Windows DPAPI is provided by Windows itself.

## Install the development tools

### 1. Install Git

Download and install Git for Windows from:

https://git-scm.com/download/win

Keep the installer defaults unless you have an established Git configuration. Open a new PowerShell window after installation and check:

```powershell
git --version
```

### 2. Install Rust with rustup

Download and run the Windows installer from:

https://rustup.rs/

Choose the standard installation when prompted. Close and reopen PowerShell, then run:

```powershell
rustup update stable
rustup default stable
rustup component add rustfmt clippy
rustc --version
cargo --version
rustup component list --installed
```

The installed Rust version must be at least 1.85. The recommended choice is the current stable version.

If PowerShell says `cargo` or `rustc` is not recognized, confirm that this directory is on your user PATH:

```text
%USERPROFILE%\.cargo\bin
```

Then restart PowerShell.

### 3. Install the Windows C++ build tools

Download Visual Studio 2022 Build Tools:

https://visualstudio.microsoft.com/visual-cpp-build-tools/

In Visual Studio Installer:

1. Select **Build Tools for Visual Studio 2022** and choose **Modify** or **Install**.
2. Select the **Desktop development with C++** workload.
3. Ensure an MSVC x64/x86 build toolset and a Windows 10 or Windows 11 SDK are selected.
4. Complete the installation.
5. Open a new PowerShell terminal.

A full Visual Studio IDE installation with the same workload is also suitable.

## Download the source

Open PowerShell and run:

```powershell
git clone https://github.com/no-peace/PeaceLocker.git
Set-Location PeaceLocker
git switch main
git pull --ff-only origin main
```

Confirm that the repository root is the current directory:

```powershell
git branch --show-current
Get-ChildItem Cargo.toml
```

The branch command should print `main`, and the second command should show the workspace `Cargo.toml`.

If you already cloned the repository, update it instead:

```powershell
Set-Location path\to\PeaceLocker
git switch main
git pull --ff-only origin main
```

## Build and launch

Run all Cargo commands from the repository root — the folder containing the top-level `Cargo.toml`.

### 1. Check that the workspace resolves and compiles

```powershell
cargo check --workspace
```

The first Cargo command may download dependencies and take several minutes.

### 2. Build the desktop application

For a debug build:

```powershell
cargo build -p peacelocker-app
```

For an optimized release build:

```powershell
cargo build --release -p peacelocker-app
```

Expected executable paths after a successful build:

| Build | Executable |
|---|---|
| Debug | `target\debug\peacelocker-app.exe` |
| Release | `target\release\peacelocker-app.exe` |

### 3. Launch the application

Recommended development command:

```powershell
cargo run -p peacelocker-app
```

Or launch the debug executable directly:

```powershell
.\target\debug\peacelocker-app.exe
```

After a successful release build, launch:

```powershell
.\target\release\peacelocker-app.exe
```

To enable informational diagnostic logging for the current PowerShell session:

```powershell
$env:RUST_LOG = "info"
cargo run -p peacelocker-app
```

To remove that environment variable:

```powershell
Remove-Item Env:RUST_LOG
```

There is currently no installer. Building the project creates a development executable; it does not install a Windows service or configure automatic startup.

### One-command validation and release build

From the repository root, run:

```powershell
.\build.ps1
```

The script applies Rust formatting, checks the workspace, runs Clippy and tests, builds the optimized Windows app, and copies the executable to `dist\PeaceVault.exe`. It does not invoke GitHub Actions.

Optional switches:

```powershell
.\build.ps1 -SkipTests
.\build.ps1 -SkipClippy
```

## First launch and setup

1. Launch PeaceVault with `cargo run -p peacelocker-app`.
2. On first launch, the startup gate displays **FIRST-TIME SETUP** automatically.
3. Enter a passphrase between **6 and 128 UTF-8 bytes** in the first field, then enter it again in the confirmation field. A longer, unique passphrase is preferable to a short numeric PIN.
4. Select **[ CREATE SECURE VAULT ]**.
5. PeaceVault creates the encrypted configuration under your Windows user profile and displays eight recovery codes.
6. Copy or write the recovery codes to a secure offline location. Each code is single-use. Do not put them in source control, screenshots, chat messages, or an unencrypted text file.
7. Select **[ I SAVED MY RECOVERY CODES ]** to clear the displayed codes from the application.
8. The session is now unlocked and you can open the Rules panel.

**Important:** The app currently has no recovery-code entry screen. The recovery codes are generated and stored as verifiers, and the backend recovery operation exists, but the user-facing recovery workflow is not connected. Keep your passphrase safe; do not treat the recovery codes as a currently usable substitute.

On later launches, the startup gate displays **WELCOME BACK**. Enter the passphrase and select **[ UNLOCK PEACEVAULT ]**.

After three consecutive incorrect attempts, the persisted lockout policy blocks further attempts for six hours.

The lockout is persisted in the encrypted configuration. Changing the system clock backwards is treated as a fail-closed condition by the authentication logic; it is not a supported way to bypass the lockout.

## Using PeaceVault

### Navigation

The Overview screen follows the original two-column dashboard layout: protected items on the left and quick actions on the right. Other sections are available from the section navigation shown when a section is open:

| Section | Purpose |
|---|---|
| **[01] OVERVIEW** | Application status, rule count, match count, monitor states, and latest event |
| **[02] PROTECTION** | Current authenticated session status and explicit lock |
| **[03] MONITORING** | Start/stop controls for process, Explorer, and browser observers |
| **[04] RULES** | Create, edit, enable/disable, and delete rules |
| **[05] ACTIVITY** | Current in-memory event and match counters |
| **[06] SECURITY** | Summary of the current security design |
| **[07] NOTIFICATIONS** | Shows that notification delivery is not implemented |
| **[08] SETTINGS** | Shows current settings and which integrations are not connected |

### Create a rule

On Windows:

1. Unlock PeaceVault from **Protection**.
2. Open **Rules**.
3. Enter a descriptive name in **NAME**.
4. Choose a target type:
   - **Process name** — for example, `game.exe`.
   - **Executable path** — for example, `C:\Games\Example\game.exe`.
   - **Folder path** — for example, `C:\Private`. A folder rule matches that path and descendant paths at the policy-matching layer.
   - **Browser hostname** — for example, `example.com`, without a URL scheme or path.
5. Enter the target value.
6. Choose **Block (not enforced)** or **Notify**.
7. Select **[ ADD RULE ]**.

Use **[EDIT]** to load an existing rule into the editor and **[ SAVE CHANGES ]** to update it. Use the checkbox to enable or disable a rule. Use **[DEL]** to delete a rule.

Rule changes are persisted in the encrypted configuration on Windows. If the configuration cannot be saved, the app displays an error and does not intentionally apply the change to the in-memory rule list.

On non-Windows systems, the rules panel may be available for in-memory experimentation, but Windows DPAPI setup and persistent rule storage are unavailable.

### Start monitoring

Open **Monitoring** and start each observer separately:

- **Process monitor — [ START ]:** polls Windows process snapshots approximately every two seconds. It reports newly observed process starts and exits after the initial baseline. Some protected or elevated processes cannot be queried and are counted as inaccessible.
- **Explorer monitor — [ START ]:** observes filesystem-backed File Explorer folder locations. The first snapshot is a baseline; subsequent folder navigation is reported. Virtual shell locations are ignored.
- **Browser host monitor — [ START ]:** checks the foreground window and reads a known address-bar control for supported browsers. It reports hostnames only; URL paths, query strings, and fragments are discarded before the observation enters the core.

Select **[ STOP ]** to stop an observer. These workers are manual and opt-in; they are not automatically started when the application opens.

The Activity panel displays the latest event and aggregate counters while the application is running. It is not an event log and is not retained after exit.

### Lock the application

Open **Protection** and select **[ LOCK PEACEVAULT ]**. The app drops the authenticated session, clears in-memory rules and clears the PIN/recovery-code input buffers.

Locking the UI does not stop any monitor worker already started. Stop observers separately from the Monitoring panel before closing or locking if you do not want them to continue running.

## Where data is stored

On Windows, the current encrypted configuration file is:

```text
%LOCALAPPDATA%\PeaceVault\config.enc
```

For compatibility, the app opens an existing legacy store at `%LOCALAPPDATA%\PeaceLocker\config.enc` when the new PeaceVault store does not exist. It does not silently overwrite that legacy file. A previous-generation backup may be stored beside the selected configuration as `config.enc.bak`.

The backup is an encrypted copy of the previous authenticated configuration. Backup restore exists in the storage layer but is not currently exposed as a desktop UI workflow.

The PIN is an application authentication gate; it is **not** used to derive the encryption key. The configuration payload is encrypted with AES-256-GCM using a fresh data key for each save. Windows DPAPI protects that data key for the current Windows user.

The file is not a portable password vault. Copying it to another Windows user account or machine is not expected to work because the wrapped key is protected by the original Windows user context. Do not manually edit the encrypted file.

The current implementation uses the profile's `LOCALAPPDATA` location and inherited Windows permissions. Explicit ACL verification, reparse-point hardening, and cross-process locking remain unfinished.

## Validation commands

Run these commands from the repository root when validating a change:

```powershell
# Check every workspace crate
cargo check --workspace

# Verify formatting without changing files
cargo fmt --all -- --check

# Run Clippy across all targets; fail on warnings
cargo clippy --workspace --all-targets -- -D warnings

# Run all workspace tests
cargo test --workspace

# Build the Windows desktop application in release mode
cargo build --release -p peacelocker-app
```

To apply formatting instead of checking it:

```powershell
cargo fmt --all
```

To see test output:

```powershell
cargo test --workspace -- --nocapture
```

A successful `cargo check` is not a substitute for running tests, Clippy, formatting checks, a Windows desktop launch, and Windows integration tests. No successful validation result should be inferred from the presence of a CI workflow or from source review alone.

## Troubleshooting

### `cargo` or `rustc` is not recognized

1. Re-run the rustup installer from https://rustup.rs/.
2. Confirm `%USERPROFILE%\.cargo\bin` is on PATH.
3. Close and reopen PowerShell.
4. Run:

```powershell
rustup show
rustc --version
cargo --version
```

### Linker errors or missing Windows SDK

Open Visual Studio Installer, modify Visual Studio 2022 Build Tools, and add **Desktop development with C++** plus a Windows 10/11 SDK. Reopen PowerShell and retry the build.

### rustfmt or Clippy is missing

```powershell
rustup component add rustfmt clippy
```

### Cargo dependency download fails

Check internet connectivity and retry:

```powershell
cargo fetch
cargo check --workspace
```

### The app says LOCALAPPDATA is unavailable

The Windows setup flow requires the `LOCALAPPDATA` environment variable to point to an absolute path. Launch the application from a normal signed-in Windows desktop session rather than a restricted service environment.

### Some processes are inaccessible

This is expected for protected, elevated, system, or short-lived processes. The observer uses limited query permissions and does not elevate itself. Inaccessible processes are skipped and counted.

### A feature described in the roadmap is missing

The roadmap includes planned and partially implemented work. Treat the **What currently works** and **What is not implemented** sections in this README as the user-facing feature boundary.

## Security and privacy notes

- Do not use this experimental build as the only protection for important files, accounts, or devices.
- Do not commit passphrases, recovery codes, encrypted user data, credentials, or real webhook URLs.
- The application does not currently send webhook requests or perform notification networking.
- Browser observation reads the foreground browser address bar only when a known UI Automation control is available and not focused for editing. It does not inspect page contents or background tabs.
- Process and Explorer monitoring are read-only observation, not access control.
- Windows DPAPI current-user protection is not a defense against malware or a local administrator operating in the same user context.
- Do not add plaintext fallbacks for credentials or encryption keys.
- Keep unsafe Windows FFI isolated in `peacelocker-windows`.
- Security-sensitive changes require tests and Windows runtime validation; code review alone is insufficient.

## Project structure

```text
PeaceLocker/
├── Cargo.toml
├── README.md
├── README_RUST_V2.md
├── crates/
│   ├── peacelocker-app/           # egui desktop application
│   ├── peacelocker-core/          # state, commands, rules, events
│   ├── peacelocker-security/      # PIN, recovery, and encryption primitives
│   ├── peacelocker-monitor/       # process, Explorer, browser tracking and workers
│   ├── peacelocker-storage/       # encrypted configuration and legacy text parser
│   ├── peacelocker-notifications/ # notification boundary
│   └── peacelocker-windows/       # DPAPI and Windows monitoring adapters
├── og_files/                    # archived original C/C++ implementation and assets
└── docs/
    ├── IMPLEMENTATION_STATUS.md
    ├── PEACELOCKER_V2_ARCHITECTURE.md
    ├── PEACELOCKER_V2_ROADMAP.md
    └── PEACELOCKER_V2_SECURITY.md
```

## Project documentation

- [Architecture](docs/PEACELOCKER_V2_ARCHITECTURE.md)
- [Security design](docs/PEACELOCKER_V2_SECURITY.md)
- [Implementation roadmap](docs/PEACELOCKER_V2_ROADMAP.md)
- [Implementation status and validation record](docs/IMPLEMENTATION_STATUS.md)
- [Rust rewrite overview](README_RUST_V2.md)

