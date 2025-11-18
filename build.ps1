# Build script for Kemosabe TTS Lite
# Run this on Windows to build all components

param(
    [switch]$Release = $false,
    [switch]$Test = $false,
    [switch]$Installer = $false
)

$ErrorActionPreference = "Stop"

Write-Host "=====================================" -ForegroundColor Cyan
Write-Host "Kemosabe TTS Lite - Build Script" -ForegroundColor Cyan
Write-Host "=====================================" -ForegroundColor Cyan
Write-Host ""

# Determine build type
$buildType = if ($Release) { "release" } else { "debug" }
$buildFlag = if ($Release) { "--release" } else { "" }

Write-Host "Build type: $buildType" -ForegroundColor Yellow
Write-Host ""

# Step 1: Build Rust components
Write-Host "[1/5] Building Rust components..." -ForegroundColor Green
cargo build $buildFlag --workspace

if ($LASTEXITCODE -ne 0) {
    Write-Host "Build failed!" -ForegroundColor Red
    exit 1
}

Write-Host "✓ Rust build complete" -ForegroundColor Green
Write-Host ""

# Step 2: Run tests if requested
if ($Test) {
    Write-Host "[2/5] Running tests..." -ForegroundColor Green
    cargo test --workspace

    if ($LASTEXITCODE -ne 0) {
        Write-Host "Tests failed!" -ForegroundColor Red
        exit 1
    }

    Write-Host "✓ All tests passed" -ForegroundColor Green
    Write-Host ""
} else {
    Write-Host "[2/5] Skipping tests (use -Test to run)" -ForegroundColor Yellow
    Write-Host ""
}

# Step 3: Setup Python environment
Write-Host "[3/5] Setting up Python environment..." -ForegroundColor Green

if (Test-Path "python\venv") {
    Write-Host "Python venv already exists" -ForegroundColor Yellow
} else {
    Push-Location python
    python setup.py
    Pop-Location

    if ($LASTEXITCODE -ne 0) {
        Write-Host "Python setup failed!" -ForegroundColor Red
        exit 1
    }
}

Write-Host "✓ Python environment ready" -ForegroundColor Green
Write-Host ""

# Step 4: Copy binaries to output directory
Write-Host "[4/5] Organizing output..." -ForegroundColor Green

$outputDir = "output\$buildType"
if (Test-Path $outputDir) {
    Remove-Item -Recurse -Force $outputDir
}
New-Item -ItemType Directory -Path $outputDir -Force | Out-Null

$targetDir = "target\$buildType"
Copy-Item "$targetDir\kemosabe-tts-lite.exe" "$outputDir\"
Copy-Item "$targetDir\ktts.exe" "$outputDir\"

Write-Host "✓ Binaries copied to $outputDir" -ForegroundColor Green
Write-Host ""

# Step 5: Build installer if requested
if ($Installer) {
    Write-Host "[5/5] Building installer..." -ForegroundColor Green

    if (-not $Release) {
        Write-Host "Warning: Building installer from debug build" -ForegroundColor Yellow
        Write-Host "Recommended: Use -Release flag for installer builds" -ForegroundColor Yellow
    }

    Push-Location installer
    .\build.ps1 -Release:$Release
    Pop-Location

    if ($LASTEXITCODE -ne 0) {
        Write-Host "Installer build failed!" -ForegroundColor Red
        exit 1
    }

    Write-Host "✓ Installer built successfully" -ForegroundColor Green
    Write-Host ""
} else {
    Write-Host "[5/5] Skipping installer (use -Installer to build)" -ForegroundColor Yellow
    Write-Host ""
}

# Summary
Write-Host "=====================================" -ForegroundColor Green
Write-Host "Build completed successfully!" -ForegroundColor Green
Write-Host "=====================================" -ForegroundColor Green
Write-Host ""
Write-Host "Binaries location: $outputDir" -ForegroundColor Cyan
Write-Host ""
Write-Host "Next steps:" -ForegroundColor Yellow
Write-Host "  1. Test the service: .\$outputDir\kemosabe-tts-lite.exe run" -ForegroundColor White
Write-Host "  2. Test the CLI: .\$outputDir\ktts.exe test" -ForegroundColor White
Write-Host "  3. Build installer: .\build.ps1 -Release -Installer" -ForegroundColor White
Write-Host ""
