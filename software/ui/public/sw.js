/* noqa: 29 */
const CACHE_NAME = 'our-ui-shell-v1';
const SHELL_ASSETS = ['/', '/index.html', '/icon.png', '/manifest.webmanifest'];

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches.open(CACHE_NAME).then((cache) => cache.addAll(SHELL_ASSETS).catch(() => null)),
  );
  self.skipWaiting();
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches.keys().then((keys) =>
      Promise.all(keys.filter((key) => key !== CACHE_NAME).map((key) => caches.delete(key))),
    ),
  );
  self.clients.claim();
});

async function networkFirstShell(request) {
  const reqUrl = new URL(request.url);
  try {
    const response = await fetch(request);
    if (response.ok && reqUrl.origin === self.location.origin) {
      const cache = await caches.open(CACHE_NAME);
      await cache.put(request, response.clone());
    }
    return response;
  } catch (err) {
    const cached = await caches.match(request);
    if (cached) {
      return cached;
    }
    const shell = await caches.match('/index.html');
    if (shell) {
      return shell;
    }
    return Response.error();
  }
}

self.addEventListener('fetch', (event) => {
  const reqUrl = new URL(event.request.url);
  if (
    event.request.method !== 'GET' ||
    reqUrl.pathname.startsWith('/api/') ||
    reqUrl.pathname.startsWith('/ws/')
  ) {
    return;
  }
  event.respondWith(networkFirstShell(event.request));
});
