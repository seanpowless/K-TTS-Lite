# Kemosabe TTS Lite - Deployment Guide

Complete guide for building, testing, and deploying Kemosabe TTS Lite.

## Table of Contents

1. [Prerequisites](#prerequisites)
2. [Building from Source](#building-from-source)
3. [Testing](#testing)
4. [Creating the Installer](#creating-the-installer)
5. [Installation](#installation)
6. [Service Management](#service-management)
7. [Troubleshooting](#troubleshooting)

---

## Prerequisites

### Development Machine

**Required Software:**
- Windows 10 or later (64-bit)
- Rust 1.70+ (https://rustup.rs/)
- Python 3.9+ (https://www.python.org/)
- Visual Studio Build Tools (https://visualstudio.microsoft.com/downloads/)
- Git (https://git-scm.com/)
- NSIS 3.0+ (https://nsis.sourceforge.io/) - for installer only

**Recommended:**
- Visual Studio Code with Rust Analyzer
- PowerShell 7+

### System Requirements

**Target Machines:**
- Windows 10 or later (64-bit)
- 512 MB RAM minimum, 1 GB recommended
- 500 MB disk space
- Python 3.9+ (can be bundled with installer)

---

## Building from Source

### 1. Clone the Repository

```bash
git clone https://github.com/your-org/K-TTS-Lite.git
cd K-TTS-Lite
```

### 2. Build Debug Version

For development and testing:

```powershell
.\build.ps1
```

This will:
- Build Rust components in debug mode
- Setup Python virtual environment
- Copy binaries to `output\debug\`

### 3. Build Release Version

For production deployment:

```powershell
.\build.ps1 -Release
```

This will:
- Build optimized Rust binaries
- Setup Python environment
- Copy binaries to `output\release\`

**Build times:**
- Debug: 2-5 minutes
- Release: 5-10 minutes (with optimizations)

### 4. Build with Tests

Run all tests during build:

```powershell
.\build.ps1 -Release -Test
```

---

## Testing

### Unit Tests

Test Rust components:

```powershell
cargo test --workspace
```

Test specific module:

```powershell
cargo test --package kemosabe-tts-lite-service
cargo test --package kemosabe-tts-lite-cli
```

### Integration Tests

Test Python bridge:

```powershell
cd python
.\venv\Scripts\python.exe melo_lite.py --test
```

### Manual Testing

#### 1. Test Console Mode

Run service in console mode (no installation required):

```powershell
.\output\release\kemosabe-tts-lite.exe run
```

In another terminal:

```powershell
# Test health endpoint
curl http://localhost:9877/health

# Test TTS
.\output\release\ktts.exe test
.\output\release\ktts.exe speak "Testing Kemosabe TTS Lite"
```

#### 2. Test Service Installation

Install as Windows service:

```powershell
# Run as administrator
.\output\release\kemosabe-tts-lite.exe install
sc start KemosabeTTSLite
```

Test the service:

```powershell
.\output\release\ktts.exe status
.\output\release\ktts.exe speak "Hello from the service"
```

Uninstall:

```powershell
sc stop KemosabeTTSLite
.\output\release\kemosabe-tts-lite.exe uninstall
```

#### 3. Test Browser Extension

1. Build release version
2. Open Chrome/Edge: `chrome://extensions/`
3. Enable "Developer mode"
4. Load unpacked: `browser-extension/` folder
5. Test:
   - Click extension icon
   - Enter text and click "Speak"
   - Select text on webpage, right-click, "Read Aloud"

---

## Creating the Installer

### 1. Build Release Binaries

```powershell
.\build.ps1 -Release
```

### 2. Build Installer

```powershell
.\build.ps1 -Release -Installer
```

Or manually:

```powershell
cd installer
.\build.ps1 -Release
```

This creates: `installer\KemosabeTTSLite-Setup-1.0.0.exe`

### 3. Test Installer

On a clean Windows VM or test machine:

1. Run installer as administrator
2. Verify installation:
   ```powershell
   # Check service
   sc query KemosabeTTSLite

   # Test CLI
   ktts test
   ktts speak "Testing installer"

   # Check files
   dir "C:\Program Files\KemosabeTTSLite"
   dir "C:\ProgramData\KemosabeTTSLite"
   ```

3. Test uninstaller:
   - Start Menu → Kemosabe TTS Lite → Uninstall
   - Verify all files removed

---

## Installation

### End User Installation

1. **Download** installer: `KemosabeTTSLite-Setup-1.0.0.exe`
2. **Right-click** → "Run as administrator"
3. **Follow** installation wizard
4. **Wait** for service to start (automatic)
5. **Test**: Open Command Prompt, run `ktts test`

### Silent Installation

For automated deployments:

```powershell
KemosabeTTSLite-Setup-1.0.0.exe /S
```

### Installation Locations

| Component | Location |
|-----------|----------|
| Binaries | `C:\Program Files\KemosabeTTSLite\` |
| Python env | `C:\Program Files\KemosabeTTSLite\python\` |
| Config | `C:\ProgramData\KemosabeTTSLite\config.json` |
| Models | `C:\ProgramData\KemosabeTTSLite\models\` |
| Logs | `C:\ProgramData\KemosabeTTSLite\logs\` |

---

## Service Management

### Start/Stop Service

```powershell
# Start
sc start KemosabeTTSLite

# Stop
sc stop KemosabeTTSLite

# Restart
sc stop KemosabeTTSLite
sc start KemosabeTTSLite

# Check status
sc query KemosabeTTSLite
```

### Service Configuration

Edit config: `C:\ProgramData\KemosabeTTSLite\config.json`

After editing, restart service:

```powershell
sc stop KemosabeTTSLite
sc start KemosabeTTSLite
```

### View Logs

```powershell
# Real-time log viewing
Get-Content "C:\ProgramData\KemosabeTTSLite\logs\tts-lite.log" -Wait

# View recent logs
Get-Content "C:\ProgramData\KemosabeTTSLite\logs\tts-lite.log" -Tail 50
```

### Automatic Startup

Service is configured to start automatically on boot.

To disable:

```powershell
sc config KemosabeTTSLite start= demand
```

To re-enable:

```powershell
sc config KemosabeTTSLite start= auto
```

---

## Troubleshooting

### Build Errors

**Error: "cargo: command not found"**
- Install Rust from https://rustup.rs/
- Restart terminal

**Error: "linker 'link.exe' not found"**
- Install Visual Studio Build Tools
- Restart terminal

**Error: "Python not found"**
- Install Python 3.9+ from https://www.python.org/
- Add Python to PATH

### Installation Errors

**Error: "Service failed to start"**
- Check logs: `C:\ProgramData\KemosabeTTSLite\logs\tts-lite.log`
- Verify Python installed: `python --version`
- Reinstall service:
  ```powershell
  kemosabe-tts-lite.exe uninstall
  kemosabe-tts-lite.exe install
  sc start KemosabeTTSLite
  ```

**Error: "Port 9877 already in use"**
- Check what's using the port:
  ```powershell
  netstat -ano | findstr :9877
  ```
- Kill the process or change port in config

### Runtime Errors

**Error: "Python script failed"**
- Check Python environment:
  ```powershell
  cd "C:\Program Files\KemosabeTTSLite\python"
  .\venv\Scripts\python.exe --version
  ```
- Reinstall Python packages:
  ```powershell
  .\venv\Scripts\python.exe setup.py
  ```

**Error: "Voice model not found"**
- Verify model directory exists:
  ```powershell
  dir "C:\ProgramData\KemosabeTTSLite\models"
  ```
- Re-download models (see model setup docs)

---

## Performance Optimization

### Release Build Optimizations

Already enabled in `Cargo.toml`:

```toml
[profile.release]
opt-level = 3
lto = true
codegen-units = 1
```

### Python Optimizations

CPU thread count configured in `melo_lite.py`:

```python
torch.set_num_threads(4)  # Adjust for your CPU
```

### Service Tuning

Edit `config.json`:

```json
{
  "limits": {
    "max_concurrent_requests": 4  // Adjust based on CPU
  }
}
```

---

## Distribution

### Checklist Before Release

- [ ] Build release version
- [ ] Run all tests
- [ ] Test installer on clean VM
- [ ] Verify service auto-start
- [ ] Test all CLI commands
- [ ] Test browser extension
- [ ] Check logs for errors
- [ ] Verify uninstaller works
- [ ] Update version numbers
- [ ] Update CHANGELOG.md
- [ ] Create release notes

### Version Bumping

Update version in:
- `Cargo.toml` (workspace)
- `service/Cargo.toml`
- `cli/Cargo.toml`
- `installer/setup.nsi`
- `browser-extension/manifest.json`

### Release Process

1. Create git tag:
   ```bash
   git tag -a v1.0.0 -m "Release v1.0.0"
   git push origin v1.0.0
   ```

2. Build release:
   ```powershell
   .\build.ps1 -Release -Test -Installer
   ```

3. Create GitHub release:
   - Attach installer: `KemosabeTTSLite-Setup-1.0.0.exe`
   - Include release notes from CHANGELOG.md
   - Add checksums (SHA256)

4. Update documentation if needed

---

## Support

For deployment issues:
- Check logs first
- Review this guide
- Search existing GitHub issues
- Create new issue with:
  - Windows version
  - Installation method
  - Error logs
  - Steps to reproduce

---

**Powered by Kemosabe Technology**
