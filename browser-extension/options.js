/**
 * Kemosabe TTS Lite Browser Extension - Options Page
 */

const defaultSpeedInput = document.getElementById('defaultSpeed');
const saveButton = document.getElementById('saveButton');
const resetButton = document.getElementById('resetButton');
const statusMessage = document.getElementById('statusMessage');

// Load saved settings
chrome.storage.sync.get(['defaultSpeed'], (result) => {
  if (result.defaultSpeed) {
    defaultSpeedInput.value = result.defaultSpeed;
  }
});

// Save settings
saveButton.addEventListener('click', () => {
  const speed = parseFloat(defaultSpeedInput.value);

  if (speed < 0.5 || speed > 2.0) {
    showStatus('Speed must be between 0.5 and 2.0', false);
    return;
  }

  chrome.storage.sync.set({
    defaultSpeed: speed
  }, () => {
    showStatus('Settings saved successfully!', true);
  });
});

// Reset to defaults
resetButton.addEventListener('click', () => {
  defaultSpeedInput.value = 1.0;

  chrome.storage.sync.set({
    defaultSpeed: 1.0
  }, () => {
    showStatus('Settings reset to defaults', true);
  });
});

function showStatus(message, isSuccess) {
  statusMessage.textContent = message;
  statusMessage.className = `status-message ${isSuccess ? 'success' : 'error'}`;
  statusMessage.style.display = 'block';

  setTimeout(() => {
    statusMessage.style.display = 'none';
  }, 3000);
}
