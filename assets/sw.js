/* DoShop service worker — офлайн обвивка и кеш на статичните активи. */
const CACHE = 'doshop-v1';
const SHELL = ['/', '/assets/main.css', '/assets/manifest.webmanifest', '/assets/icon-192.png', '/assets/icon-512.png'];

self.addEventListener('install', (e) => {
  e.waitUntil(
    caches.open(CACHE).then((c) => Promise.all(SHELL.map((u) => c.add(u).catch(() => {}))))
  );
  self.skipWaiting();
});

self.addEventListener('activate', (e) => {
  e.waitUntil(
    caches.keys().then((keys) => Promise.all(keys.filter((k) => k !== CACHE).map((k) => caches.delete(k)))),
    self.clients.claim()
  );
});

self.addEventListener('fetch', (e) => {
  const url = new URL(e.request.url);
  if (e.request.method !== 'GET') return;
  if (url.pathname.startsWith('/api/')) return; // API и server functions — само мрежа
  if (url.pathname.startsWith('/webhook/')) return;
  if (e.request.mode === 'navigate') {
    // Страници: мрежа първа, при провал — кеша (офлайн обвивка).
    e.respondWith(
      fetch(e.request)
        .then((r) => { const cp = r.clone(); caches.open(CACHE).then((c) => c.put(e.request, cp)); return r; })
        .catch(() => caches.match(e.request).then((m) => m || caches.match('/')))
    );
    return;
  }
  // Статика: кеш първи, после мрежа.
  e.respondWith(
    caches.match(e.request).then(
      (m) =>
        m ||
        fetch(e.request).then((r) => {
          const cp = r.clone();
          caches.open(CACHE).then((c) => c.put(e.request, cp));
          return r;
        })
    )
  );
});

/* Web push известия (ROADMAP Фаза 3). Платформата носи заглавната лента,
   а ние добавяме и тост в отворения таб, за да виждаме събитието на живо. */
self.addEventListener('push', (e) => {
  let data = {};
  try {
    data = e.data ? e.data.json() : {};
  } catch (_) {
    data = { title: 'DoShop', body: e.data ? e.data.text() : '' };
  }
  const title = data.title || 'DoShop';
  const url = data.url || '/';
  const options = {
    body: data.body || '',
    icon: '/assets/icon-192.png',
    badge: '/assets/icon-192.png',
    tag: 'doshop',
    data: { url: url },
  };
  e.waitUntil(
    self.registration.showNotification(title, options).then(() =>
      self.clients.matchAll({ type: 'window', includeUncontrolled: true }).then((clients) => {
        clients.forEach((c) => c.postMessage({ type: 'doshop-push', title: title, body: options.body, url: url }));
      })
    )
  );
});

self.addEventListener('notificationclick', (e) => {
  e.notification.close();
  const url = (e.notification.data && e.notification.data.url) || '/';
  e.waitUntil(
    self.clients.matchAll({ type: 'window', includeUncontrolled: true }).then((clients) => {
      const existing = clients.find((c) => c.url && c.url.indexOf(self.location.origin) === 0);
      if (existing) {
        existing.focus();
        existing.postMessage({ type: 'doshop-push-open', url: url });
      } else {
        self.clients.openWindow(url);
      }
    })
  );
});
