/**
 * Kemosabe TTS Lite Browser Extension - Popup UI
 */

const statusDiv = document.getElementById('status');
const textInput = document.getElementById('textInput');
const speedControl = document.getElementById('speedControl');
const speedValue = document.getElementById('speedValue');
const speakButton = document.getElementById('speakButton');
const serviceInfo = document.getElementById('serviceInfo');

// Update speed display
speedControl.addEventListener('input', () => {
  speedValue.textContent = `${speedControl.value}x`;
});

// Check service status on load
checkService();

// Speak button handler
speakButton.addEventListener('click', async () => {
  const text = textInput.value.trim();

  if (!text) {
    alert('Please enter some text to speak');
    return;
  }

  speakButton.disabled = true;
  speakButton.textContent = 'Speaking...';

  try {
    const response = await chrome.runtime.sendMessage({
      action: 'speak',
      text: text,
      speed: parseFloat(speedControl.value)
    });

    if (response.success) {
      speakButton.textContent = '✓ Spoken';
      setTimeout(() => {
        speakButton.textContent = 'Speak';
        speakButton.disabled = false;
      }, 2000);
    } else {
      throw new Error(response.error);
    }
  } catch (error) {
    alert(`Error: ${error.message}`);
    speakButton.textContent = 'Speak';
    speakButton.disabled = false;
  }
});

/**
 * Check if service is available and get status
 */
async function checkService() {
  try {
    const healthResponse = await chrome.runtime.sendMessage({
      action: 'checkService'
    });

    if (healthResponse.healthy) {
      // Get detailed status
      const statusResponse = await chrome.runtime.sendMessage({
        action: 'getStatus'
      });

      if (statusResponse.success) {
        const status = statusResponse.status;

        statusDiv.className = 'status healthy';
        statusDiv.textContent = `✓ Service running - Voice: ${status.voice_name}`;

        serviceInfo.innerHTML = `
          Version: ${status.version} |
          Uptime: ${formatUptime(status.uptime_seconds)} |
          Tier: ${status.tier}
        `;
      } else {
        statusDiv.className = 'status healthy';
        statusDiv.textContent = '✓ Service is running';
      }
    } else {
      showServiceUnavailable();
    }
  } catch (error) {
    showServiceUnavailable();
  }
}

function showServiceUnavailable() {
  statusDiv.className = 'status unhealthy';
  statusDiv.textContent = '✗ Service not available';
  serviceInfo.innerHTML = 'Make sure Kemosabe TTS Lite service is running';
  speakButton.disabled = true;
}

function formatUptime(seconds) {
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);

  if (hours > 0) {
    return `${hours}h ${minutes}m`;
  } else if (minutes > 0) {
    return `${minutes}m`;
  } else {
    return `${seconds}s`;
  }
}
