// HIMAL-OS Auto-Update Service Worker
// दैनिक स्वचालित अपडेट - ब्राउजर बन्द भए पनि पृष्ठभूमिमा काम गर्छ
// प्लेटफर्म: Web, Windows, Mac, Linux, Android, iOS (PWA)

const CACHE_NAME = 'himal-os-v0.5.0-alpha';
const UPDATE_CHECK_INTERVAL = 60 * 60 * 1000; // हरेक १ घण्टामा जाँच
const CACHE_FILES = ['./', './index.html', './manifest.json', './logo.svg'];

self.addEventListener('install', (event) => {
  self.skipWaiting();
  event.waitUntil(
    caches.open(CACHE_NAME).then((cache) => {
      // Cache files one by one so one missing file does not break install.
      return Promise.all(
        CACHE_FILES.map((file) =>
          cache.add(file).catch(() => {
            console.warn('HIMAL cache skip:', file);
          })
        )
      );
    })
  );
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches.keys().then((keyList) => {
      return Promise.all(keyList.map((key) => {
        if (key !== CACHE_NAME) {
          return caches.delete(key);
        }
      }));
    }).then(() => self.clients.claim())
  );
});

self.addEventListener('fetch', (event) => {
  if (event.request.method !== 'GET') return;
  event.respondWith(
    fetch(event.request)
      .then((response) => {
        const copy = response.clone();
        caches.open(CACHE_NAME).then((cache) => cache.put(event.request, copy)).catch(() => {});
        return response;
      })
      .catch(() => caches.match(event.request).then((r) => r || caches.match('./index.html')))
  );
});

// पृष्ठभूमिमा दैनिक अपडेट जाँच
setInterval(async () => {
  try {
    const response = await fetch('https://api.github.com/repos/khemraj73-coder/HIMAL-OS/releases/latest');
    if (!response.ok) return;
    const data = await response.json();
    if (!data || !data.tag_name) return;
    const remoteVersion = String(data.tag_name).replace(/^v/, '');
    const clients = await self.clients.matchAll();
    clients.forEach((client) => {
      client.postMessage({
        type: 'UPDATE_AVAILABLE',
        version: remoteVersion,
        url: data.html_url
      });
    });
  } catch (err) {
    console.error('Auto-update check failed:', err);
  }
}, UPDATE_CHECK_INTERVAL);

// पुश नोटिफिकेशन मार्फत अपडेट सूचना
self.addEventListener('push', (event) => {
  if (!event.data) return;
  let data = {};
  try {
    data = event.data.json();
  } catch (err) {
    data = { body: event.data.text() };
  }
  event.waitUntil(
    self.registration.showNotification('HIMAL-OS अपडेट उपलब्ध छ!', {
      body: data.body || 'नयाँ संस्करण डाउनलोड गर्नुहोस्',
      icon: './logo.svg',
      badge: './logo.svg'
    })
  );
});
