/**
 * Kemosabe TTS Lite Browser Extension - Background Service Worker
 */

const SERVICE_URL = 'http://localhost:9877';

// Create context menu on installation
chrome.runtime.onInstalled.addListener(() => {
  chrome.contextMenus.create({
    id: 'kemosabe-read-aloud',
    title: '🔊 Read Aloud (Kemosabe)',
    contexts: ['selection']
  });

  chrome.contextMenus.create({
    id: 'kemosabe-read-page',
    title: '🔊 Read Page (Kemosabe)',
    contexts: ['page']
  });
});

// Handle context menu clicks
chrome.contextMenus.onClicked.addListener((info, tab) => {
  if (info.menuItemId === 'kemosabe-read-aloud' && info.selectionText) {
    speakText(info.selectionText);
  } else if (info.menuItemId === 'kemosabe-read-page') {
    // Get page text from content script
    chrome.tabs.sendMessage(tab.id, { action: 'getPageText' }, (response) => {
      if (response && response.text) {
        speakText(response.text);
      }
    });
  }
});

// Handle messages from popup or content script
chrome.runtime.onMessage.addListener((request, sender, sendResponse) => {
  if (request.action === 'speak') {
    speakText(request.text, request.speed || 1.0)
      .then(result => sendResponse({ success: true, result }))
      .catch(error => sendResponse({ success: false, error: error.message }));
    return true; // Keep channel open for async response
  } else if (request.action === 'checkService') {
    checkServiceHealth()
      .then(healthy => sendResponse({ healthy }))
      .catch(() => sendResponse({ healthy: false }));
    return true;
  } else if (request.action === 'getStatus') {
    getServiceStatus()
      .then(status => sendResponse({ success: true, status }))
      .catch(error => sendResponse({ success: false, error: error.message }));
    return true;
  }
});

/**
 * Speak text using the TTS service
 */
async function speakText(text, speed = 1.0) {
  if (!text || text.trim().length === 0) {
    throw new Error('No text to speak');
  }

  // Truncate if too long
  const maxLength = 5000;
  if (text.length > maxLength) {
    text = text.substring(0, maxLength);
    console.warn(`Text truncated to ${maxLength} characters`);
  }

  try {
    const response = await fetch(`${SERVICE_URL}/speak`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
      },
      body: JSON.stringify({
        text: text,
        speed: speed
      })
    });

    if (!response.ok) {
      throw new Error(`Service returned ${response.status}`);
    }

    const result = await response.json();

    if (result.status !== 'success') {
      throw new Error(result.error || 'Unknown error');
    }

    return result;
  } catch (error) {
    console.error('TTS Error:', error);

    // Show user-friendly notification
    chrome.notifications.create({
      type: 'basic',
      iconUrl: 'icons/icon48.png',
      title: 'Kemosabe TTS Lite',
      message: `Failed to speak: ${error.message}\n\nMake sure the service is running.`
    });

    throw error;
  }
}

/**
 * Check if the service is healthy
 */
async function checkServiceHealth() {
  try {
    const response = await fetch(`${SERVICE_URL}/health`, {
      method: 'GET',
    });

    if (!response.ok) {
      return false;
    }

    const result = await response.json();
    return result.healthy === true;
  } catch (error) {
    return false;
  }
}

/**
 * Get service status information
 */
async function getServiceStatus() {
  const response = await fetch(`${SERVICE_URL}/status`, {
    method: 'GET',
  });

  if (!response.ok) {
    throw new Error(`Service returned ${response.status}`);
  }

  return await response.json();
}
