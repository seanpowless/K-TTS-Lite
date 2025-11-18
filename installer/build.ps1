# Build script for Kemosabe TTS Lite installer
# Run this on Windows to build the installer

param(
    [switch]$Release = $false
)

$ErrorActionPreference = "Stop"

Write-Host "=====================================" -ForegroundColor Cyan
Write-Host "Kemosabe TTS Lite - Build Installer" -ForegroundColor Cyan
Write-Host "=====================================" -ForegroundColor Cyan
Write-Host ""

# Check for NSIS
$nsisPath = "C:\Program Files (x86)\NSIS\makensis.exe"
if (-not (Test-Path $nsisPath)) {
    Write-Host "Error: NSIS not found at $nsisPath" -ForegroundColor Red
    Write-Host "Please install NSIS from https://nsis.sourceforge.io/" -ForegroundColor Yellow
    exit 1
}

# Build Rust binaries
Write-Host "Building Rust binaries..." -ForegroundColor Yellow

$buildType = if ($Release) { "release" } else { "debug" }
$buildFlag = if ($Release) { "--release" } else { "" }

Push-Location ..
cargo build $buildFlag --workspace
Pop-Location

# Create dist directory
$distDir = "dist"
if (Test-Path $distDir) {
    Remove-Item -Recurse -Force $distDir
}
New-Item -ItemType Directory -Path $distDir | Out-Null

# Copy binaries
$targetDir = if ($Release) { "..\target\release" } else { "..\target\debug" }
Copy-Item "$targetDir\kemosabe-tts-lite.exe" "$distDir\"
Copy-Item "$targetDir\ktts.exe" "$distDir\"

Write-Host "Binaries copied to $distDir" -ForegroundColor Green

# Copy Python files
Write-Host "Copying Python files..." -ForegroundColor Yellow
Copy-Item -Recurse "..\python" "python"

# Generate config
Write-Host "Copying configuration..." -ForegroundColor Yellow
if (-not (Test-Path "config")) {
    New-Item -ItemType Directory -Path "config" | Out-Null
}
Copy-Item "..\config\config.json" "config\"

# Build installer
Write-Host "Building installer with NSIS..." -ForegroundColor Yellow
& $nsisPath setup.nsi

if ($LASTEXITCODE -eq 0) {
    Write-Host ""
    Write-Host "=====================================" -ForegroundColor Green
    Write-Host "Installer built successfully!" -ForegroundColor Green
    Write-Host "=====================================" -ForegroundColor Green
    Write-Host ""
    Write-Host "Output: KemosabeTTSLite-Setup-1.0.0.exe" -ForegroundColor Cyan
} else {
    Write-Host ""
    Write-Host "Installer build failed!" -ForegroundColor Red
    exit 1
}
