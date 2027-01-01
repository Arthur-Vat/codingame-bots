/* The built site on a server of the test's own, which can go silent or stop: the service
   worker must find no network either. `npm run preview` serves every other test. */

import { readFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import type { AddressInfo } from 'node:net';
import { extname, join } from 'node:path';

const DIST = join(import.meta.dirname, '..', 'dist');
/** Under a subpath, as on GitHub Pages. */
const FOLDER = '/studio/';

const TYPES: Record<string, string> = {
  '.css': 'text/css',
  '.html': 'text/html',
  '.js': 'text/javascript',
  '.json': 'application/json',
  '.png': 'image/png',
  '.svg': 'image/svg+xml',
  '.wasm': 'application/wasm',
  '.webmanifest': 'application/manifest+json',
  '.webp': 'image/webp',
};

export interface Site {
  url: string;
  /** Changes what a file of the site holds. */
  edit: (path: string, change: (text: string) => string) => Promise<void>;
  /** From now on requests are taken and never answered: a network that is there in name only. */
  silence: () => void;
  /** From now on each answer begins that many milliseconds later. */
  slow: (ms: number) => void;
  /** From now on nothing listens: no network. */
  stop: () => Promise<void>;
}

/** Serves `dist/`. */
export async function serveSite(): Promise<Site> {
  const edited = new Map<string, string>();
  let silent = false;
  let delay = 0;
  const server = createServer((request, response) => {
    if (silent) return;
    const { pathname } = new URL(request.url ?? '/', 'http://localhost');
    const path = pathname.startsWith(FOLDER) ? pathname.slice(FOLDER.length) || 'index.html' : null;
    void (async () => {
      try {
        if (path === null || path.includes('..')) throw new Error('not of the site');
        const body = edited.get(path) ?? (await readFile(join(DIST, path)));
        if (delay > 0) await new Promise((later) => setTimeout(later, delay));
        response.writeHead(200, {
          'content-type': TYPES[extname(path)] ?? 'application/octet-stream',
        });
        response.end(body);
      } catch {
        response.writeHead(404);
        response.end();
      }
    })();
  });
  await new Promise<void>((listening) => server.listen(0, '127.0.0.1', listening));
  return {
    url: `http://127.0.0.1:${(server.address() as AddressInfo).port}${FOLDER}`,
    edit: async (path, change) => {
      edited.set(path, change(edited.get(path) ?? (await readFile(join(DIST, path), 'utf8'))));
    },
    silence: () => {
      silent = true;
    },
    slow: (ms) => {
      delay = ms;
    },
    stop: async () => {
      const closed = new Promise<void>((done) => server.close(() => done()));
      server.closeAllConnections();
      await closed;
    },
  };
}
