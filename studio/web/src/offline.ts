/* The copy of the site that the browser keeps so that it opens and plays without a network: the
   page, its scripts and drawings, the rules and every bot, as `offline.json` lists them
   (scripts/offline-list.ts). The page fills it; the service worker (public/coi-sw.js) answers from
   it when the network does not. A file is kept under its path and hash, so a new version of the site
   downloads only what changed, and takes the place of the old one once it is whole. */

import { sha256Hex } from './engine/wasm';

/** The names the service worker knows too. */
export const OFFLINE_CACHE = 'studio-offline';
export const OFFLINE_LIST = 'offline.json';

/** How many characters of a file's SHA-256 the list has. */
export const HASH_LENGTH = 16;
/** How many files are downloaded at once. */
const AT_ONCE = 4;

/** `none`: no whole copy. `saving`: one is being made, and there is none yet. */
export type OfflineState = 'none' | 'saving' | 'ready';

interface Site {
  /** The site's folder, a URL ending with `/`. */
  base: string;
  caches: Pick<CacheStorage, 'open'>;
  fetcher: typeof fetch;
}

/** The files of a list, hash by path; throws when it is not one. */
export function parseList(text: string): Map<string, string> {
  const files = (JSON.parse(text) as { files?: unknown } | null)?.files;
  if (typeof files !== 'object' || files === null) throw new Error('offline.json has no files');
  return new Map(
    Object.entries(files).map(([path, hash]) => {
      if (typeof hash !== 'string') throw new Error(`offline.json has no hash for ${path}`);
      return [path, hash];
    }),
  );
}

/**
 * Makes the kept copy the site's current version, and says whether there is a whole copy: the new
 * one, or the one from before when the new one could not be had. `onSaving` is called before a
 * first copy is downloaded.
 */
export async function keepSite(site: Site, onSaving: () => void): Promise<boolean> {
  const { base, fetcher } = site;
  const cache = await site.caches.open(OFFLINE_CACHE);
  const listUrl = new URL(OFFLINE_LIST, base).href;
  const before = await (await cache.match(listUrl))?.text();
  // Asked of the server again: an answer of the browser's own cache may be an old one.
  const download = async (path: string): Promise<Response> => {
    const response = await fetcher(new URL(path, base), { cache: 'no-cache' });
    if (!response.ok) throw new Error(`cannot load ${path} (HTTP ${response.status})`);
    return response;
  };
  try {
    const now = await (await download(OFFLINE_LIST)).text();
    if (now === before) return true;
    const keysOf = (list: Map<string, string>) =>
      new Map([...list].map(([path, hash]) => [new URL(`${path}?${hash}`, base).href, path]));
    const wanted = keysOf(parseList(now));
    const kept = new Set((await cache.keys()).map((request) => request.url));
    const missing = [...wanted].filter(([key]) => !kept.has(key));
    if (before === undefined) onSaving();

    const saveNext = async (): Promise<void> => {
      for (let next = missing.shift(); next !== undefined; next = missing.shift()) {
        const [key, path] = next;
        const response = await download(path);
        const bytes = await response.arrayBuffer();
        const hash = (await sha256Hex(bytes))?.slice(0, HASH_LENGTH);
        // Another version was published meanwhile: the next visit begins again.
        if (!key.endsWith(`?${hash}`)) throw new Error(`${path} is not the file of the list`);
        await cache.put(key, new Response(bytes, { headers: response.headers }));
      }
    };
    await Promise.all(Array.from({ length: AT_ONCE }, saveNext));

    await cache.put(listUrl, new Response(now));
    // The files of the version before stay until the next one: a page open on it may ask for them.
    const spared = before === undefined ? new Map<string, string>() : keysOf(parseList(before));
    for (const key of kept) {
      if (key !== listUrl && !wanted.has(key) && !spared.has(key)) await cache.delete(key);
    }
    return true;
  } catch {
    // No network, no room, or a version that changed: what was kept stays.
    return before !== undefined;
  }
}

let state: OfflineState = 'none';
const listeners = new Set<() => void>();

export const offlineState = (): OfflineState => state;

export const onOfflineState = (listener: () => void) => {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
};

function setState(next: OfflineState): void {
  state = next;
  for (const listener of listeners) listener();
}

/** How long after its start the page begins the copy: what the visitor asked for comes first. */
const START_MS = 2000;

/**
 * Keeps the site for offline play, in the background, on a page that the service worker answers
 * for (not in development, nor with the local server). A copy that could not be made is tried
 * again when the network is back, and at the next visit.
 */
export function startOffline(): void {
  if (!('caches' in globalThis) || !navigator.serviceWorker?.controller) return;
  let running = false;
  const keep = async () => {
    if (running || state === 'ready') return;
    running = true;
    const site = { base: document.baseURI, caches, fetcher: fetch };
    const whole = await keepSite(site, () => setState('saving')).catch(() => false);
    setState(whole ? 'ready' : 'none');
    running = false;
  };
  setTimeout(() => void keep(), START_MS);
  addEventListener('online', () => void keep());
}
