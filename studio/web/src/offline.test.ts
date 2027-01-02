import { createHash } from 'node:crypto';
import { describe, expect, it, vi } from 'vitest';
import { HASH_LENGTH, keepSite, OFFLINE_CACHE, OFFLINE_LIST, parseList } from './offline';

const BASE = 'https://host.example/site/';
const hashOf = (text: string) =>
  createHash('sha256').update(text).digest('hex').slice(0, HASH_LENGTH);

/** The browser's caches, in memory: what `keepSite` asks of them. */
function memoryCaches() {
  const entries = new Map<string, string>();
  const cache = {
    match: async (url: string) => {
      const text = entries.get(url);
      return text === undefined ? undefined : new Response(text);
    },
    put: async (url: string, response: Response) => void entries.set(url, await response.text()),
    delete: async (url: string) => entries.delete(url),
    keys: async () => [...entries.keys()].map((url) => ({ url })),
  };
  return {
    entries,
    caches: {
      open: async (name: string) => {
        expect(name).toBe(OFFLINE_CACHE);
        return cache as unknown as Cache;
      },
    },
  };
}

/** A site whose files can change; `asked` has the paths requested since the last reset. */
function site(files: Record<string, string>) {
  const state = { files, asked: [] as string[], down: false };
  const fetcher = (async (url: string) => {
    const [path = '', hash] = url.slice(BASE.length).split('?');
    if (state.down) throw new TypeError('Failed to fetch');
    state.asked.push(path);
    // A file is asked for with its hash: the service worker leaves that to the network.
    expect(hash !== undefined).toBe(path !== OFFLINE_LIST);
    if (path === OFFLINE_LIST) {
      const list = Object.entries(state.files).map(([name, text]) => [name, hashOf(text)]);
      return new Response(JSON.stringify({ files: Object.fromEntries(list) }));
    }
    const text = state.files[path];
    return new Response(text ?? 'no such file', { status: text === undefined ? 404 : 200 });
  }) as typeof fetch;
  return { state, fetcher };
}

const CURRENT = { whole: true, current: true };
const OLD = { whole: true, current: false };
const NONE = { whole: false, current: false };

const key = (path: string, text: string) => `${BASE}${path}?${hashOf(text)}`;

function setUp(files: Record<string, string>) {
  const { entries, caches } = memoryCaches();
  const { state, fetcher } = site(files);
  const saving = vi.fn();
  const keep = () => keepSite({ base: BASE, caches, fetcher }, saving);
  const kept = () => [...entries.keys()].filter((url) => url !== BASE + OFFLINE_LIST).sort();
  return { entries, state, saving, keep, kept };
}

describe('keepSite', () => {
  it('keeps every file of the list under its hash, then the list', async () => {
    const { entries, state, saving, keep, kept } = setUp({ 'index.html': 'page', 'a/b.js': 'b' });
    expect(await keep()).toEqual(CURRENT);
    expect(saving).toHaveBeenCalledOnce();
    expect(kept()).toEqual([key('a/b.js', 'b'), key('index.html', 'page')]);
    expect(entries.get(key('index.html', 'page'))).toBe('page');
    expect([...entries.keys()].at(-1)).toBe(BASE + OFFLINE_LIST);

    // The same version asks for the list alone.
    state.asked = [];
    expect(await keep()).toEqual(CURRENT);
    expect(state.asked).toEqual([OFFLINE_LIST]);
    expect(saving).toHaveBeenCalledOnce();
  });

  it('downloads only what changed, and drops a version once two newer ones came', async () => {
    const { state, keep, kept } = setUp({ 'index.html': 'one', 'bot.wasm': 'bot' });
    await keep();
    state.asked = [];
    state.files = { 'index.html': 'two', 'bot.wasm': 'bot' };
    expect(await keep()).toEqual(CURRENT);
    expect(state.asked).toEqual([OFFLINE_LIST, 'index.html']);
    const bot = key('bot.wasm', 'bot');
    expect(kept()).toEqual([bot, key('index.html', 'one'), key('index.html', 'two')].sort());
    state.files = { 'index.html': 'three', 'bot.wasm': 'bot' };
    await keep();
    expect(kept()).toEqual([bot, key('index.html', 'two'), key('index.html', 'three')].sort());
  });

  it('keeps the old copy, whole, when the new one cannot be had', async () => {
    const { entries, state, keep } = setUp({ 'index.html': 'one' });
    await keep();
    const list = entries.get(BASE + OFFLINE_LIST);
    state.down = true;
    expect(await keep()).toEqual(OLD);
    state.down = false;
    state.files = { 'index.html': 'two', 'new.js': 'new' };
    const answer = state.files;
    // A file of the list that the site does not have.
    Object.defineProperty(answer, 'new.js', { get: () => undefined, enumerable: true });
    expect(await keep()).toEqual(OLD);
    expect(entries.get(BASE + OFFLINE_LIST)).toBe(list);
    expect(entries.get(key('index.html', 'one'))).toBe('one');
  });

  it('has no copy when the first one fails, and goes on from there the next time', async () => {
    const { entries, state, keep } = setUp({ 'index.html': 'one', 'z.js': 'z' });
    state.down = true;
    expect(await keep()).toEqual(NONE);
    state.down = false;
    expect(await keep()).toEqual(CURRENT);
    expect(entries.size).toBe(3);
  });

  it('mends a copy that lost a file', async () => {
    const { entries, state, keep } = setUp({ 'index.html': 'one', 'z.js': 'z' });
    await keep();
    entries.delete(key('z.js', 'z'));
    state.asked = [];
    expect(await keep()).toEqual(CURRENT);
    expect(state.asked).toEqual([OFFLINE_LIST, 'z.js']);
    expect(entries.get(key('z.js', 'z'))).toBe('z');
  });

  it('refuses a file that is not the one of the list', async () => {
    const { caches } = memoryCaches();
    const fetcher = (async (url: string) =>
      new Response(
        url.endsWith(OFFLINE_LIST)
          ? JSON.stringify({ files: { 'index.html': hashOf('one') } })
          : 'another',
      )) as typeof fetch;
    expect(await keepSite({ base: BASE, caches, fetcher }, () => {})).toEqual(NONE);
  });
});

describe('parseList', () => {
  it('reads the files and their hashes, and refuses anything else', () => {
    expect([...parseList('{"files":{"a":"1"}}')]).toEqual([['a', '1']]);
    for (const text of ['', 'null', '[]', '{}', '{"files":null}', '{"files":{"a":1}}']) {
      expect(() => parseList(text), text).toThrow();
    }
  });
});
