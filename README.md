# 🔊 Kemosabe TTS Lite

**Simple, fast, reliable text-to-speech for Windows**

Kemosabe TTS Lite is a Windows system service providing high-quality text-to-speech with a single neutral voice. It's the **free tier** of Kemosabe technology—no ceremony, no complexity, just clean TTS.

---

## Features

✨ **Single Voice, Well Done** - One professional neutral voice, high quality
🚀 **Fast & Lightweight** - Minimal resource usage, quick startup
🔧 **No Ceremony** - Open local access, no authentication required
🌐 **HTTP API** - Simple REST endpoints for easy integration
💻 **CLI Tool** - Command-line interface for quick TTS operations
🔌 **Browser Extension** - Read aloud any selected text
⚙️ **Windows Service** - Auto-starts on boot, runs in background

---

## Quick Start

### Installation

1. **Download** the installer: `KemosabeTTSLite-Setup-1.0.0.exe`
2. **Run** the installer with administrator privileges
3. **Wait** for the service to start (auto-starts after installation)
4. **Test** using the CLI:
   ```bash
   ktts test
   ktts speak "Hello world"
   ```

### System Requirements

- **OS**: Windows 10 or later (64-bit)
- **RAM**: 512 MB minimum, 1 GB recommended
- **Disk**: 500 MB for application and models
- **Python**: 3.9+ (bundled with installer)

---

## Usage

### CLI Tool

The `ktts` command-line tool provides quick access to TTS functionality:

```bash
# Speak text
ktts speak "Hello, this is Kemosabe TTS Lite"

# Adjust speech speed
ktts speak "Fast speech" --speed 1.5
ktts speak "Slow speech" --speed 0.7

# Save to file
ktts speak "Save this" --output speech.wav

# Check service status
ktts status

# Test connection
ktts test

# Get service info
ktts info
```

### HTTP API

The service runs on `http://localhost:9877` and provides the following endpoints:

#### POST /speak

Synthesize and play speech:

```bash
curl -X POST http://localhost:9877/speak \
  -H "Content-Type: application/json" \
  -d '{
    "text": "Hello world",
    "speed": 1.0
  }'
```

Response:
```json
{
  "status": "success",
  "duration_ms": 1234,
  "voice": "neutral",
  "powered_by": "Kemosabe Technology"
}
```

#### POST /speak_file

Synthesize and save to file:

```bash
curl -X POST http://localhost:9877/speak_file \
  -H "Content-Type: application/json" \
  -d '{
    "text": "Save this to file",
    "output_path": "C:\\Users\\User\\speech.wav",
    "speed": 1.0
  }'
```

#### GET /status

Get service status:

```bash
curl http://localhost:9877/status
```

Response:
```json
{
  "status": "ready",
  "voice_loaded": true,
  "voice_name": "neutral",
  "version": "1.0.0",
  "uptime_seconds": 3600,
  "tier": "lite"
}
```

#### GET /health

Health check:

```bash
curl http://localhost:9877/health
```

#### GET /info

Service information and upgrade options:

```bash
curl http://localhost:9877/info
```

### Browser Extension

The browser extension provides convenient text-to-speech from any webpage:

1. **Install**: Load the extension from `browser-extension/` folder
2. **Use**: Select text → Right-click → "🔊 Read Aloud (Kemosabe)"
3. **Configure**: Click extension icon to adjust speed and preferences

Supports:
- Chrome/Edge (Manifest V3)
- Firefox
- Context menu integration
- Custom speed control

---

## Configuration

Configuration file: `C:\ProgramData\KemosabeTTSLite\config.json`

```json
{
  "service": {
    "host": "127.0.0.1",
    "port": 9877,
    "auto_start": true
  },
  "voice": {
    "model": "C:\\ProgramData\\KemosabeTTSLite\\models\\melo-en-us-neutral",
    "name": "neutral",
    "speed_default": 1.0,
    "speed_min": 0.5,
    "speed_max": 2.0
  },
  "limits": {
    "max_text_length": 5000,
    "max_concurrent_requests": 4
  },
  "audio": {
    "sample_rate": 16000,
    "output_device": "default"
  },
  "logging": {
    "level": "info",
    "log_file": "C:\\ProgramData\\KemosabeTTSLite\\logs\\tts-lite.log"
  }
}
```

After editing configuration, restart the service:

```bash
sc stop KemosabeTTSLite
sc start KemosabeTTSLite
```

---

## Architecture

```
┌─────────────────────────────────────┐
│  Windows System                     │
│                                     │
│  ┌───────────────────────────────┐ │
│  │ KemosabeTTSLite Service       │ │
│  │ (Rust + Python)               │ │
│  │                               │ │
│  │  HTTP Server (localhost:9877) │ │
│  │     ↓                         │ │
│  │  MeloTTS Engine               │ │
│  │     ↓                         │ │
│  │  Audio Output                 │ │
│  └───────────────────────────────┘ │
│           ↑                         │
│           │                         │
│  ┌────────┴─────────┬──────────┐   │
│  │                  │          │   │
│  CLI Tool    Browser Ext   Apps    │
└─────────────────────────────────────┘
```

**Components:**

1. **Windows Service** (Rust)
   - HTTP server using Axum
   - Windows service wrapper
   - Request handling and validation

2. **TTS Engine** (Python)
   - MeloTTS for synthesis
   - Single neutral voice model
   - CPU-optimized inference

3. **Audio Output** (Rust/Windows)
   - WAV file generation
   - Windows audio playback

4. **CLI Tool** (Rust)
   - Command-line interface
   - HTTP client to service

5. **Browser Extension** (JavaScript)
   - Context menu integration
   - Popup interface

---

## Development

### Building from Source

#### Prerequisites

- **Rust** 1.70+ (install from https://rustup.rs/)
- **Python** 3.9+
- **Visual Studio Build Tools** (for Windows compilation)

#### Build Steps

1. Clone the repository:
   ```bash
   git clone https://github.com/your-org/K-TTS-Lite.git
   cd K-TTS-Lite
   ```

2. Build Rust components:
   ```bash
   cargo build --release --workspace
   ```

3. Setup Python environment:
   ```bash
   cd python
   python setup.py
   ```

4. Run in console mode (for testing):
   ```bash
   .\target\release\kemosabe-tts-lite.exe run
   ```

5. Install as service:
   ```bash
   .\target\release\kemosabe-tts-lite.exe install
   sc start KemosabeTTSLite
   ```

### Project Structure

```
K-TTS-Lite/
├── Cargo.toml                 # Workspace manifest
├── service/                   # Windows service
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs           # Entry point
│       ├── service.rs        # Windows service wrapper
│       ├── server.rs         # HTTP API server
│       ├── tts.rs            # TTS engine bridge
│       ├── audio.rs          # Audio output
│       └── config.rs         # Configuration
├── cli/                      # CLI tool
│   ├── Cargo.toml
│   └── src/
│       └── main.rs           # CLI implementation
├── python/                   # Python TTS bridge
│   ├── melo_lite.py         # MeloTTS wrapper
│   ├── requirements.txt     # Python dependencies
│   └── setup.py             # Environment setup
├── browser-extension/        # Browser extension
│   ├── manifest.json
│   ├── background.js
│   ├── popup.html
│   └── popup.js
├── installer/                # NSIS installer
│   ├── setup.nsi
│   └── build.ps1
└── config/                   # Configuration
    └── config.json           # Default config
```

### Running Tests

```bash
# Rust tests
cargo test --workspace

# Python tests
cd python
python -m pytest

# Integration tests
cargo test --test integration
```

---

## Troubleshooting

### Service Not Starting

1. Check service status:
   ```bash
   sc query KemosabeTTSLite
   ```

2. View logs:
   ```
   C:\ProgramData\KemosabeTTSLite\logs\tts-lite.log
   ```

3. Restart service:
   ```bash
   sc stop KemosabeTTSLite
   sc start KemosabeTTSLite
   ```

### Port 9877 Already in Use

Check what's using the port:
```bash
netstat -ano | findstr :9877
```

Change the port in config.json and restart the service.

### Python Errors

Reinstall Python dependencies:
```bash
cd "C:\Program Files\KemosabeTTSLite\python"
python setup.py
```

### Audio Not Playing

- Check Windows audio settings
- Verify default playback device is set
- Check application volume in Volume Mixer

---

## Performance

**Typical Performance:**
- **Startup**: < 8 seconds (model loading)
- **Idle Memory**: < 200 MB
- **Active Memory**: < 350 MB
- **CPU (idle)**: < 1%
- **CPU (synthesis)**: 30-50%
- **Latency**: < 2 seconds for 100-word text

---

## Security & Limits

- **Localhost Only**: Never exposed to external network
- **No Authentication**: Simple open access (localhost only)
- **Rate Limiting**: 4 concurrent requests maximum
- **Text Limit**: 5000 characters per request
- **No Data Collection**: All processing is local

---

## Upgrade Options

This is the **free Lite tier** with a single neutral voice.

**Want more?** Upgrade to SovereignMemory:

| Tier | Features | Price |
|------|----------|-------|
| **Standard** | 1 voice identity + philosophy toggle | Contact |
| **Plus** | 2 voice identities | Contact |
| **Pro** | 6 voice identities + full Council of Models | Contact |

👉 **Learn more**: https://sovereignmemory.ai

---

## Uninstallation

1. Run the uninstaller from Start Menu:
   - Start → Kemosabe TTS Lite → Uninstall

2. Or use Windows Settings:
   - Settings → Apps → Kemosabe TTS Lite → Uninstall

3. Manual uninstallation:
   ```bash
   # Stop and remove service
   sc stop KemosabeTTSLite
   kemosabe-tts-lite.exe uninstall

   # Remove files
   rmdir /s "C:\Program Files\KemosabeTTSLite"
   rmdir /s "C:\ProgramData\KemosabeTTSLite"
   ```

---

## License

MIT License - See [LICENSE](LICENSE) for details

---

## Support

- **Documentation**: This README
- **Issues**: GitHub Issues
- **Website**: https://sovereignmemory.ai

---

## Powered by Kemosabe Technology

Kemosabe TTS Lite showcases the power of Kemosabe technology in a simple, accessible package. Experience high-quality text-to-speech with zero friction.

**Made with ❤️ by the Kemosabe Team**
