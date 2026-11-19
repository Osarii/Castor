/* ============================================================
   Castor · Service Worker (caché del shell, estrategia versionada)
   ============================================================ */
const VERSION = 'castor-empresario-v1';

const SHELL = [
  './',
  './index.html',
  './empresario.css',
  './manifest.webmanifest',
  './js/app.js',
  './js/almacen.js',
  './js/grabacion.js',
  './js/api.js',
  './js/instalar.js',
  './iconos/icon-192.png',
  './iconos/icon-512.png',
  './iconos/icon-maskable-512.png',
  './iconos/apple-touch-icon.png',
];

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches
      .open(VERSION)
      .then((cache) => cache.addAll(SHELL))
      .then(() => self.skipWaiting())
  );
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((claves) =>
        Promise.all(
          claves
            .filter((clave) => clave !== VERSION)
            .map((clave) => caches.delete(clave))
        )
      )
      .then(() => self.clients.claim())
  );
});

self.addEventListener('fetch', (event) => {
  const { request } = event;
  if (request.method !== 'GET') return;

  const url = new URL(request.url);
  if (url.origin !== self.location.origin) return;

  if (request.mode === 'navigate') {
    event.respondWith(
      caches.match('./index.html').then((enCache) => {
        const red = fetch(request)
          .then((resp) => {
            if (resp && resp.ok) {
              const copia = resp.clone();
              caches.open(VERSION).then((c) => c.put('./index.html', copia));
            }
            return resp;
          })
          .catch(() => enCache);
        return enCache || red;
      })
    );
    return;
  }

  event.respondWith(
    caches.match(request).then((enCache) => {
      if (enCache) return enCache;
      return fetch(request)
        .then((resp) => {
          if (resp && resp.ok && resp.type === 'basic') {
            const copia = resp.clone();
            caches.open(VERSION).then((c) => c.put(request, copia));
          }
          return resp;
        })
        .catch(() => caches.match('./index.html'));
    })
  );
});
