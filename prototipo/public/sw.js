// Service Worker de Castor móvil: precarga solo el shell estático.
// Nunca guarda en caché llamadas a Supabase ni respuestas autenticadas.
const CACHE = 'castor-movil-v2';
const PRECARGA = [
  './movil.html',
  './manifest.webmanifest',
  './iconos/castor-192.png',
  './iconos/castor-512.png',
  './iconos/apple-touch-icon.png',
];

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches
      .open(CACHE)
      .then((cache) => cache.addAll(PRECARGA))
      .then(() => self.skipWaiting())
  );
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((claves) =>
        Promise.all(claves.filter((c) => c !== CACHE).map((c) => caches.delete(c)))
      )
      .then(() => self.clients.claim())
  );
});

self.addEventListener('fetch', (event) => {
  const { request } = event;
  if (request.method !== 'GET') return;

  const url = new URL(request.url);
  // Nunca cachear otro origen (incluido *.supabase.co) ni peticiones con Authorization.
  if (url.origin !== self.location.origin) return;
  if (request.headers.has('authorization')) return;

  if (request.mode === 'navigate') {
    event.respondWith(
      fetch(request)
        .then((res) => {
          if (res.ok) {
            const copia = res.clone();
            caches.open(CACHE).then((c) => c.put(request, copia));
          }
          return res;
        })
        .catch(() => caches.match(request).then((m) => m || caches.match('./movil.html')))
    );
    return;
  }

  event.respondWith(
    caches.match(request).then((enCache) => {
      const enRed = fetch(request)
        .then((res) => {
          if (res.ok) {
            const copia = res.clone();
            caches.open(CACHE).then((c) => c.put(request, copia));
          }
          return res;
        })
        .catch(() => enCache);
      return enCache || enRed;
    })
  );
});
