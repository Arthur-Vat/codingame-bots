import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { describe, expect, it } from 'vitest';
import { LIST_FILE, offlineList, writeOfflineList } from './offline-list.ts';

describe('offlineList', () => {
  it('has every file of the site but the worker, itself and the arena games, the bots last', () => {
    const folder = mkdtempSync(join(tmpdir(), 'offline-list-'));
    try {
      for (const path of [
        'index.html',
        'coi-sw.js',
        'assets/a-1.js',
        'wasm/rules.wasm',
        'wasm/manifest.json',
        'wasm/uttt/uttt-v001.wasm',
        'arena-games/index.json',
        'arena-games/records/1.json',
        'zoom.png',
      ]) {
        mkdirSync(dirname(join(folder, path)), { recursive: true });
        writeFileSync(join(folder, path), path === 'index.html' ? 'abc' : path);
      }
      const { files } = offlineList(folder);
      expect(Object.keys(files)).toEqual([
        'assets/a-1.js',
        'index.html',
        'wasm/manifest.json',
        'wasm/rules.wasm',
        'zoom.png',
        'wasm/uttt/uttt-v001.wasm',
      ]);
      // The start of the SHA-256 of "abc".
      expect(files['index.html']).toBe('ba7816bf8f01cfea');

      // Written into the site, it does not list itself the next time.
      writeOfflineList(folder);
      expect(JSON.parse(readFileSync(join(folder, LIST_FILE), 'utf8'))).toEqual({ files });
      expect(offlineList(folder)).toEqual({ files });
    } finally {
      rmSync(folder, { recursive: true });
    }
  });
});
