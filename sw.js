// FlowgoCraft PWA Service Worker
// - Network-first (with offline cache fallback) for HTML navigations and manifest
// - Cache-first (with background network fallback) for static .wasm, .js, .png assets

const CACHE_PREFIX = 'flowgocraft-pwa-';
const CACHE_NAME = `${CACHE_PREFIX}v1`;
const APP_SHELL_URLS = ['./', './index.html', './manifest.webmanifest', './icon.png'];
const STATIC_ASSET_RE = /\.(?:wasm|js|png|ico|svg|css)$/i;

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches
      .open(CACHE_NAME)
      .then((cache) => cache.addAll(APP_SHELL_URLS))
      .catch(() => {})
      .then(() => self.skipWaiting())
  );
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((keys) =>
        Promise.all(
          keys
            .filter((key) => key.startsWith(CACHE_PREFIX) && key !== CACHE_NAME)
            .map((key) => caches.delete(key))
        )
      )
      .then(() => self.clients.claim())
  );
});

async function networkFirst(request, isNavigation) {
  const cache = await caches.open(CACHE_NAME);
  try {
    const response = await fetch(request);
    if (response && response.ok && response.type === 'basic') {
      cache.put(request, response.clone()).catch(() => {});
      if (isNavigation) {
        cache.put('./index.html', response.clone()).catch(() => {});
      }
    }
    return response;
  } catch (_err) {
    const cached = await cache.match(request);
    if (cached) {
      return cached;
    }
    if (isNavigation) {
      const shell = (await cache.match('./index.html')) || (await cache.match('./'));
      if (shell) {
        return shell;
      }
    }
    return new Response('FlowgoCraft is offline and this resource is not cached yet.', {
      status: 503,
      headers: { 'Content-Type': 'text/plain; charset=utf-8' },
    });
  }
}

async function cacheFirst(request) {
  const cache = await caches.open(CACHE_NAME);
  const cached = await cache.match(request);
  if (cached) {
    return cached;
  }
  try {
    const response = await fetch(request);
    if (response && response.ok && response.type === 'basic') {
      cache.put(request, response.clone()).catch(() => {});
    }
    return response;
  } catch (_err) {
    return new Response('Offline', {
      status: 503,
      headers: { 'Content-Type': 'text/plain; charset=utf-8' },
    });
  }
}

self.addEventListener('fetch', (event) => {
  const { request } = event;
  if (request.method !== 'GET') {
    return;
  }

  const url = new URL(request.url);
  if (url.origin !== self.location.origin) {
    return;
  }

  // Always let the browser fetch the service worker script directly for update checks.
  if (url.pathname.endsWith('/sw.js')) {
    return;
  }

  const isNavigation =
    request.mode === 'navigate' ||
    request.destination === 'document' ||
    url.pathname.endsWith('/') ||
    url.pathname.endsWith('.html');

  if (isNavigation || url.pathname.endsWith('.webmanifest')) {
    event.respondWith(networkFirst(request, isNavigation));
    return;
  }

  if (STATIC_ASSET_RE.test(url.pathname)) {
    event.respondWith(cacheFirst(request));
  }
});
