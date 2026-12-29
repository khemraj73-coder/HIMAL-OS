// HIMAL-OS Auto-Update Service Worker
// दैनिक स्वचालित अपडेट - ब्राउजर बन्द भए पनि पृष्ठभूमिमा काम गर्छ
// प्लेटफर्म: Web, Windows, Mac, Linux, Android, iOS (PWA)

const CACHE_NAME = 'himal-os-v0.3.1-alpha';
const UPDATE_CHECK_INTERVAL = 60 * 60 * 1000; // हरेक १ घण्टामा जाँच

self.addEventListener('install', (event) => {
  self.skipWaiting();
  event.waitUntil(
    caches.open(CACHE_NAME).then((cache) => {
      return cache.addAll([
        './',
        './index.html',
        './manifest.json',
        './logo.svg'
      ]);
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
  event.respondWith(
    caches.match(event.request).then((response) => {
      if (response) return response;
      return fetch(event.request);
    })
  );
});

// पृष्ठभूमिमा दैनिक अपडेट जाँच
setInterval(async () => {
  try {
    const response = await fetch('https://api.github.com/repos/khemraj73-coder/HIMAL-OS/releases/latest');
    const data = await response.json();
    const remoteVersion = data.tag_name.replace('v', '');
    
    // ग्राहकहरूलाई अपडेट सूचित गर्नुहोस्
    self.clients.matchAll().then((clients) => {
      clients.forEach((client) => {
        client.postMessage({
          type: 'UPDATE_AVAILABLE',
          version: remoteVersion,
          url: data.html_url
        });
      });
    });
  } catch (err) {
    console.error('Auto-update check failed:', err);
  }
}, UPDATE_CHECK_INTERVAL);

// पुश नोटिफिकेशन मार्फत अपडेट सूचना
self.addEventListener('push', (event) => {
  if (event.data) {
    const data = event.data.json();
    event.waitUntil(
      self.registration.showNotification('HIMAL-OS अपडेट उपलब्ध छ!', {
        body: data.body || 'नयाँ संस्करण डाउनलोड गर्नुहोस्',
        icon: './logo.svg',
        badge: './logo.svg'
      })
    );
  }
});
