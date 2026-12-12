[CmdletBinding()]
param(
    [switch]$SkipTests,
    [switch]$SkipClippy
)

$ErrorActionPreference = "Stop"
Set-Location -LiteralPath $PSScriptRoot

function Invoke-CargoStep {
    param(
        [Parameter(Mandatory = $true)][string]$Name,
        [Parameter(Mandatory = $true)][string[]]$Arguments
    )

    Write-Host ""
    Write-Host "==> $Name" -ForegroundColor Cyan
    & cargo @Arguments
    if ($LASTEXITCODE -ne 0) {
        Write-Host "FAILED: $Name (exit code $LASTEXITCODE)" -ForegroundColor Red
        exit $LASTEXITCODE
    }
}

Write-Host "PeaceVault - local CI and release build" -ForegroundColor Yellow
Write-Host "Repository: $PSScriptRoot"

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Error "Cargo was not found. Install Rust using https://rustup.rs/ and reopen PowerShell."
    exit 1
}

# Normalize Rust formatting before running the validation checks.
Invoke-CargoStep "Apply formatting" @("fmt", "--all")
Invoke-CargoStep "Check formatting" @("fmt", "--all", "--", "--check")
Invoke-CargoStep "Check workspace" @("check", "--workspace")

if (-not $SkipClippy) {
    Invoke-CargoStep "Run Clippy" @("clippy", "--workspace", "--all-targets", "--", "-D", "warnings")
}

if (-not $SkipTests) {
    Invoke-CargoStep "Run tests" @("test", "--workspace")
}

Invoke-CargoStep "Build optimized Windows application" @("build", "--release", "-p", "peacelocker-app")

$builtExe = Join-Path $PSScriptRoot "target\release\peacelocker-app.exe"
$distDirectory = Join-Path $PSScriptRoot "dist"
$distExe = Join-Path $distDirectory "PeaceVault.exe"

if (-not (Test-Path -LiteralPath $builtExe -PathType Leaf)) {
    Write-Error "Cargo reported success, but the expected executable was not found: $builtExe"
    exit 1
}

New-Item -ItemType Directory -Path $distDirectory -Force | Out-Null
Copy-Item -LiteralPath $builtExe -Destination $distExe -Force

Write-Host ""
Write-Host "SUCCESS: all selected checks and the release build completed." -ForegroundColor Green
Write-Host "Cargo output: $builtExe"
Write-Host "PeaceVault executable: $distExe" -ForegroundColor Green
