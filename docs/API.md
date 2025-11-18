# Kemosabe TTS Lite - API Documentation

Complete reference for the HTTP API.

## Base URL

```
http://localhost:9877
```

**Note**: The service only listens on localhost and is not accessible from external networks.

---

## Authentication

None required. The service is open for local access.

---

## Endpoints

### POST /speak

Synthesize text and play through the default audio device.

**Request:**

```http
POST /speak HTTP/1.1
Content-Type: application/json

{
  "text": "Hello world, this is Kemosabe TTS Lite",
  "speed": 1.0,
  "output_file": null
}
```

**Parameters:**

| Name | Type | Required | Description |
|------|------|----------|-------------|
| `text` | string | Yes | Text to synthesize (max 5000 chars) |
| `speed` | float | No | Speech speed 0.5-2.0 (default: 1.0) |
| `output_file` | string | No | Optional path to save WAV file |

**Success Response (200 OK):**

```json
{
  "status": "success",
  "duration_ms": 1234,
  "audio_file": null,
  "voice": "neutral",
  "powered_by": "Kemosabe Technology"
}
```

**Error Response (400 Bad Request):**

```json
{
  "status": "error",
  "error": "Text too long (max 5000 characters)",
  "code": "TEXT_TOO_LONG"
}
```

**Error Codes:**
- `TEXT_TOO_LONG` - Text exceeds 5000 character limit
- `INVALID_SPEED` - Speed not in valid range (0.5-2.0)
- `SYNTHESIS_ERROR` - TTS synthesis failed
- `PLAYBACK_ERROR` - Audio playback failed

**Example:**

```bash
curl -X POST http://localhost:9877/speak \
  -H "Content-Type: application/json" \
  -d '{
    "text": "Testing Kemosabe TTS Lite",
    "speed": 1.2
  }'
```

---

### POST /speak_file

Synthesize text and save to a WAV file (without playing).

**Request:**

```http
POST /speak_file HTTP/1.1
Content-Type: application/json

{
  "text": "Save this to a file",
  "output_path": "C:\\Users\\User\\speech.wav",
  "speed": 1.0
}
```

**Parameters:**

| Name | Type | Required | Description |
|------|------|----------|-------------|
| `text` | string | Yes | Text to synthesize (max 5000 chars) |
| `output_path` | string | Yes | Full path for output WAV file |
| `speed` | float | No | Speech speed 0.5-2.0 (default: 1.0) |

**Success Response (200 OK):**

```json
{
  "status": "success",
  "duration_ms": 890,
  "audio_file": "C:\\Users\\User\\speech.wav",
  "voice": "neutral",
  "powered_by": "Kemosabe Technology"
}
```

**Error Response (500 Internal Server Error):**

```json
{
  "status": "error",
  "error": "Failed to save audio file: Access denied",
  "code": "FILE_SAVE_ERROR"
}
```

**Example:**

```bash
curl -X POST http://localhost:9877/speak_file \
  -H "Content-Type: application/json" \
  -d '{
    "text": "This will be saved to a file",
    "output_path": "C:\\Users\\User\\Documents\\speech.wav",
    "speed": 1.0
  }'
```

---

### GET /status

Get detailed service status information.

**Request:**

```http
GET /status HTTP/1.1
```

**Success Response (200 OK):**

```json
{
  "status": "ready",
  "voice_loaded": true,
  "voice_name": "neutral",
  "version": "1.0.0",
  "uptime_seconds": 3600,
  "tier": "lite",
  "powered_by": "Kemosabe Technology"
}
```

**Fields:**

| Field | Type | Description |
|-------|------|-------------|
| `status` | string | Service status ("ready", "loading", "error") |
| `voice_loaded` | boolean | Whether TTS voice model is loaded |
| `voice_name` | string | Name of the loaded voice |
| `version` | string | Service version |
| `uptime_seconds` | integer | Service uptime in seconds |
| `tier` | string | Service tier ("lite") |
| `powered_by` | string | Technology attribution |

**Example:**

```bash
curl http://localhost:9877/status
```

---

### GET /health

Simple health check endpoint.

**Request:**

```http
GET /health HTTP/1.1
```

**Success Response (200 OK):**

```json
{
  "healthy": true
}
```

**Example:**

```bash
curl http://localhost:9877/health
```

**Use Case**: Monitoring scripts, service availability checks

---

### GET /info

Get service information including upgrade options.

**Request:**

```http
GET /info HTTP/1.1
```

**Success Response (200 OK):**

```json
{
  "service": "Kemosabe TTS Lite",
  "version": "1.0.0",
  "voice": "neutral",
  "tier": "free",
  "description": "Simple, fast, reliable text-to-speech powered by Kemosabe technology",
  "learn_more": "https://sovereignmemory.ai",
  "upgrade_info": {
    "standard": "1 voice identity, philosophy toggle",
    "plus": "2 voice identities",
    "pro": "6 voice identities, full Council of Models"
  }
}
```

**Example:**

```bash
curl http://localhost:9877/info
```

---

## Rate Limiting

- **Max concurrent requests**: 4
- **No request rate limit** (local service)
- **Text length limit**: 5000 characters per request

Requests exceeding the concurrent limit will receive:

```json
{
  "status": "error",
  "error": "Too many concurrent requests",
  "code": "RATE_LIMIT_EXCEEDED"
}
```

---

## Audio Format

All audio output uses the following format:

- **Sample Rate**: 16000 Hz (16 kHz)
- **Channels**: 1 (Mono)
- **Bit Depth**: 16-bit
- **Format**: WAV (PCM)
- **Encoding**: Linear PCM

---

## Error Handling

All error responses follow this format:

```json
{
  "status": "error",
  "error": "Human-readable error message",
  "code": "ERROR_CODE"
}
```

**Common Error Codes:**

| Code | HTTP Status | Description |
|------|-------------|-------------|
| `TEXT_TOO_LONG` | 400 | Text exceeds 5000 characters |
| `INVALID_SPEED` | 400 | Speed not in range 0.5-2.0 |
| `SYNTHESIS_ERROR` | 500 | TTS synthesis failed |
| `PLAYBACK_ERROR` | 500 | Audio playback failed |
| `FILE_SAVE_ERROR` | 500 | Failed to save audio file |
| `RATE_LIMIT_EXCEEDED` | 429 | Too many concurrent requests |

---

## Examples

### Python

```python
import requests

# Speak text
response = requests.post('http://localhost:9877/speak', json={
    'text': 'Hello from Python',
    'speed': 1.0
})
print(response.json())

# Save to file
response = requests.post('http://localhost:9877/speak_file', json={
    'text': 'Saving to file',
    'output_path': 'C:\\Users\\User\\output.wav',
    'speed': 1.2
})
print(response.json())

# Check status
response = requests.get('http://localhost:9877/status')
print(response.json())
```

### JavaScript (Node.js)

```javascript
const fetch = require('node-fetch');

async function speak(text, speed = 1.0) {
  const response = await fetch('http://localhost:9877/speak', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ text, speed })
  });

  const result = await response.json();
  console.log(result);
}

speak('Hello from JavaScript', 1.0);
```

### PowerShell

```powershell
# Speak text
$body = @{
    text = "Hello from PowerShell"
    speed = 1.0
} | ConvertTo-Json

Invoke-RestMethod -Uri "http://localhost:9877/speak" `
    -Method Post `
    -ContentType "application/json" `
    -Body $body

# Check status
Invoke-RestMethod -Uri "http://localhost:9877/status"
```

### C#

```csharp
using System.Net.Http;
using System.Text;
using System.Text.Json;

var client = new HttpClient();
var request = new {
    text = "Hello from C#",
    speed = 1.0
};

var json = JsonSerializer.Serialize(request);
var content = new StringContent(json, Encoding.UTF8, "application/json");

var response = await client.PostAsync(
    "http://localhost:9877/speak",
    content
);

var result = await response.Content.ReadAsStringAsync();
Console.WriteLine(result);
```

---

## CORS

CORS is enabled for all origins on localhost. This allows web applications running locally to access the API.

---

## Versioning

The API uses semantic versioning. Breaking changes will result in a major version bump.

Current version: **v1.0.0**

---

## Support

For API questions or issues:
- Check this documentation
- Review the main README
- Open a GitHub issue
- Visit https://sovereignmemory.ai

---

**Powered by Kemosabe Technology**
