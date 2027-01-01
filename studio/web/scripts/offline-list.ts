// The list of the files that the browser keeps for offline play (src/offline.ts), written as
// dist/offline.json at the end of `npm run build`: {"files": {"<path>": "<hash>"}}, the hash being
// the start of the file's SHA-256. Left out: the service worker, which the browser keeps itself;
// the list; the arena games, which are many and grow.
//
// They are downloaded in the list's order: what every game needs, then the bots.

import { createHash } from 'node:crypto';
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, relative, sep } from 'node:path';

export const LIST_FILE = 'offline.json';
/** As HASH_LENGTH of src/offline.ts. */
const HASH_LENGTH = 16;
const LEFT_OUT = [LIST_FILE, 'coi-sw.js', 'arena-games/'];

const isBot = (path: string): boolean => /^wasm\/.+\/.+\.wasm$/.test(path);

/** The list of the built site in `folder`. */
export function offlineList(folder: string): { files: Record<string, string> } {
  const paths = readdirSync(folder, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => relative(folder, join(entry.parentPath, entry.name)).split(sep).join('/'))
    .filter(
      (path) =>
        !LEFT_OUT.some((out) => path === out || (out.endsWith('/') && path.startsWith(out))),
    )
    .sort((a, b) => Number(isBot(a)) - Number(isBot(b)) || (a < b ? -1 : 1));
  const hashOf = (path: string): string =>
    createHash('sha256')
      .update(readFileSync(join(folder, path)))
      .digest('hex')
      .slice(0, HASH_LENGTH);
  return { files: Object.fromEntries(paths.map((path) => [path, hashOf(path)])) };
}

/** Writes the list into the built site. */
export function writeOfflineList(folder: string): void {
  writeFileSync(join(folder, LIST_FILE), JSON.stringify(offlineList(folder)));
}
