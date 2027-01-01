// The page's service worker. It does two things (studio/guides/pages.md):
//
// - Isolation: it makes the page cross-origin isolated on a host that cannot set headers (GitHub
//   Pages), by answering each same-origin request with the two headers that isolation needs. The
//   browser engine needs it for SharedArrayBuffer, which lets a bot wait for its input (ADR 0030).
// - Offline play: when the network does not answer, it answers from the copy of the site that the
//   page has kept (src/offline.ts). The network comes first, so a page online is the site's current
//   version; on a slow network it may be the one before, until the next visit.
//
// Nothing leaves the page.

/** The cache the page fills, and the list of the copy's files in it: `{files: {path: hash}}`. */
const CACHE = 'studio-offline';
const LIST = 'offline.json';
/** How long the network may take to begin its answer before the kept copy is used. */
const PATIENCE_MS = 3000;
/** After the network failed, how long the kept copy answers at once. */
const GIVE_UP_MS = 30000;

let keptFirstUntil = 0;

self.addEventListener('install', () => self.skipWaiting());
self.addEventListener('activate', (event) => event.waitUntil(self.clients.claim()));

self.addEventListener('fetch', (event) => {
  const request = event.request;
  // Chrome fails a request that is only-if-cached and not same-origin; leave it alone.
  if (request.cache === 'only-if-cached' && request.mode !== 'same-origin') return;
  // Only same-origin requests get the headers: the page loads nothing from elsewhere.
  if (new URL(request.url).origin !== self.location.origin) return;
  event.respondWith(answer(request).then(isolated));
});

/** The response with the two headers of isolation. */
function isolated(response) {
  if (response.status === 0) return response;
  const headers = new Headers(response.headers);
  headers.set('Cross-Origin-Opener-Policy', 'same-origin');
  headers.set('Cross-Origin-Embedder-Policy', 'require-corp');
  return new Response(response.body, {
    status: response.status,
    statusText: response.statusText,
    headers,
  });
}

/**
 * The path of one of the site's files, relative to the site; null for a request that only the
 * network may answer: another address, or a file asked for with its hash (`path?hash`), which is
 * how the page downloads the files of its copy.
 */
function pathOf(request) {
  const { scope } = self.registration;
  const { origin, pathname, search } = new URL(request.url);
  const address = origin + pathname;
  if (request.method !== 'GET' || !address.startsWith(scope)) return null;
  if (search !== '' && request.mode !== 'navigate') return null;
  return address.slice(scope.length) || 'index.html';
}

/** The kept copy of a file, or undefined. Any trouble with the cache is no copy. */
async function keptCopy(path) {
  try {
    if (!(await caches.has(CACHE))) return undefined;
    const cache = await caches.open(CACHE);
    const { scope } = self.registration;
    // A file of assets/ has its hash in its name: the same name is the same file.
    if (path.startsWith('assets/')) {
      return await cache.match(new URL(path, scope), { ignoreSearch: true });
    }
    const list = await cache.match(new URL(LIST, scope));
    const hash = (await list?.json())?.files[path];
    return hash === undefined ? undefined : await cache.match(new URL(`${path}?${hash}`, scope));
  } catch {
    return undefined;
  }
}

async function answer(request) {
  const path = pathOf(request);
  if (path === null) return fetch(request);
  if (path.startsWith('assets/') || Date.now() < keptFirstUntil) {
    const copy = await keptCopy(path);
    if (copy !== undefined) return copy;
  }
  const network = fetch(request);
  const late = new Promise((resolve) => setTimeout(resolve, PATIENCE_MS, null));
  const response = await Promise.race([network, late]).catch(() => null);
  if (response?.ok) return response;
  const copy = await keptCopy(path);
  if (copy === undefined) return network;
  if (response === null) keptFirstUntil = Date.now() + GIVE_UP_MS;
  return copy;
}
