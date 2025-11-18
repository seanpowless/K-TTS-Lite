# Changelog

All notable changes to Kemosabe TTS Lite will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0] - 2024-11-18

### Added
- Initial release of Kemosabe TTS Lite
- Windows service implementation with auto-start
- HTTP API server on localhost:9877
- Single neutral voice powered by MeloTTS
- CLI tool (`ktts`) for command-line TTS operations
- Browser extension with context menu integration
- NSIS installer for easy Windows installation
- Configuration file support
- Comprehensive logging
- Audio playback and file export
- Speed control (0.5x - 2.0x)
- Status and health check endpoints
- Service information endpoint with upgrade options

### API Endpoints
- `POST /speak` - Synthesize and play speech
- `POST /speak_file` - Synthesize and save to file
- `GET /status` - Get service status
- `GET /health` - Health check
- `GET /info` - Service information

### CLI Commands
- `ktts speak <text>` - Speak text
- `ktts file <text> --output <path>` - Save to file
- `ktts status` - Check service status
- `ktts health` - Health check
- `ktts info` - Show service info
- `ktts test` - Test connectivity

### Features
- Text length limit: 5000 characters
- Concurrent request limit: 4
- Sample rate: 16kHz
- CPU-optimized inference
- Localhost-only access (no external exposure)
- No authentication required
- Zero data collection

### Documentation
- Comprehensive README
- API documentation
- Browser extension guide
- Configuration reference
- Troubleshooting guide
- Contributing guidelines

---

## [Unreleased]

### Planned
- Voice model download automation
- System tray icon and controls
- Hotkey support for browser extension
- Batch processing API
- SSML support (basic)
- Additional output formats (MP3, OGG)
- Performance optimizations
- GPU acceleration option

---

**Powered by Kemosabe Technology**
