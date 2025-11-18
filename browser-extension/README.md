# Kemosabe TTS Lite - Browser Extension

Simple text-to-speech browser extension powered by Kemosabe TTS Lite service.

## Features

- **Context Menu Integration**: Right-click selected text and choose "Read Aloud (Kemosabe)"
- **Popup Interface**: Enter text directly in the extension popup
- **Speed Control**: Adjust speech speed from 0.5x to 2.0x
- **Service Status**: Real-time service health monitoring

## Installation

### Chrome/Edge

1. Open `chrome://extensions/` (or `edge://extensions/`)
2. Enable "Developer mode"
3. Click "Load unpacked"
4. Select the `browser-extension` folder

### Firefox

1. Open `about:debugging#/runtime/this-firefox`
2. Click "Load Temporary Add-on"
3. Select the `manifest.json` file in the `browser-extension` folder

## Prerequisites

The Kemosabe TTS Lite service must be running on `localhost:9877`. Install and start the service before using this extension.

## Usage

### Method 1: Context Menu

1. Select text on any webpage
2. Right-click and choose "🔊 Read Aloud (Kemosabe)"
3. The text will be spoken using the TTS service

### Method 2: Extension Popup

1. Click the extension icon in the toolbar
2. Enter text in the text area
3. Adjust speed if desired (0.5x - 2.0x)
4. Click "Speak"

## Configuration

Click the extension icon and select "Options" to configure:

- **Default Speed**: Set your preferred speech speed

## Support

This is the free **Lite** tier with a single neutral voice.

**Upgrade to SovereignMemory for:**
- **Standard**: 1 voice identity with philosophy toggle
- **Plus**: 2 voice identities
- **Pro**: 6 voice identities + full Council of Models

Learn more: https://sovereignmemory.ai

## Technical Details

- Communicates with local service at `http://localhost:9877`
- No external network requests
- No data collection or tracking
- Fully open source

## Troubleshooting

**"Service not available" error:**
- Ensure the Kemosabe TTS Lite service is running
- Check that it's listening on port 9877
- Run `ktts test` to verify the service

**Extension not working:**
- Reload the extension
- Check the browser console for errors
- Ensure you have the latest version

## License

MIT License - Powered by Kemosabe Technology
