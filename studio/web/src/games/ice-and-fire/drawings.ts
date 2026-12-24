/* The drawings of a theme, loaded before they are needed. Each is a file of its own, fetched when it
   is first drawn: a unit of a new level would then appear some time after the ground it takes,
   whose drawing is there already. So a board loads its themes' drawings at once, and changes only
   when they are there (`Board.tsx`). It waits for all of them rather than for those a position
   needs: there are few, and they come together. */

import { useCallback, useEffect, useSyncExternalStore } from 'react';

/** A board never waits longer than this for a drawing, in milliseconds. */
export const DRAWING_LIMIT_MS = 1000;

/** Loads one drawing; settles when it can be drawn, or cannot be. */
export type LoadDrawing = (url: string) => Promise<unknown>;

/** The drawings asked for, those a board need not wait for (loaded, failed, or too slow), and
    those that could not be loaded, which are asked for again. */
export class Drawings {
  private readonly asked = new Set<string>();
  private readonly settled = new Set<string>();
  private readonly failed = new Set<string>();
  private readonly listeners = new Set<() => void>();
  private readonly load: LoadDrawing;
  private readonly limit: number;

  constructor(load: LoadDrawing, limit = DRAWING_LIMIT_MS) {
    this.load = load;
    this.limit = limit;
  }

  /** Asks for the drawings not asked for yet, and again for those that could not be loaded. */
  request(urls: readonly string[]): void {
    for (const url of urls) {
      if (this.asked.has(url)) continue;
      this.asked.add(url);
      let timer: ReturnType<typeof setTimeout> | undefined;
      const tell = () => {
        for (const listener of [...this.listeners]) listener();
      };
      const settle = () => {
        clearTimeout(timer);
        if (this.settled.has(url)) return false;
        this.settled.add(url);
        return true;
      };
      if (!this.settled.has(url)) {
        timer = setTimeout(() => {
          if (settle()) tell();
        }, this.limit);
      }
      this.load(url).then(
        () => {
          const mended = this.failed.delete(url);
          if (settle() || mended) tell();
        },
        () => {
          // Forgotten, so that the next request tries it again.
          this.asked.delete(url);
          const broken = !this.failed.has(url);
          this.failed.add(url);
          if (settle() || broken) tell();
        },
      );
    }
  }

  /** Whether one of these drawings could not be loaded. */
  broken(urls: readonly string[]): boolean {
    return urls.some((url) => this.failed.has(url));
  }

  /** Whether a board that uses these drawings may change. */
  ready(urls: readonly string[]): boolean {
    return urls.every((url) => this.settled.has(url));
  }

  /** Hears of every drawing that settles. */
  subscribe(listener: () => void): () => void {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  }
}

/* The images are kept, so that the browser keeps their drawings for the page's life. */
const images = new Map<string, HTMLImageElement>();

async function loadImage(url: string): Promise<void> {
  const image = new Image();
  images.set(url, image);
  await new Promise((resolve, reject) => {
    image.onload = resolve;
    image.onerror = reject;
    image.src = url;
  });
  await image.decode();
}

const drawings = new Drawings(loadImage);
const subscribe = (listener: () => void) => drawings.subscribe(listener);

/** Whether drawings are still coming, are there, or could not all be loaded. */
export type DrawingsState = 'loading' | 'ready' | 'broken';

/** How often drawings that could not be loaded are asked for again. */
const RETRY_MS = 5000;

/** Loads these drawings, and tells where they are. */
export function useDrawings(urls: readonly string[]): DrawingsState {
  // The list is a new one at each call; its text is the same for the same themes.
  const key = urls.join('\n');
  useEffect(() => drawings.request(key.split('\n')), [key]);
  const state = useCallback((): DrawingsState => {
    const list = key.split('\n');
    if (drawings.broken(list)) return 'broken';
    return drawings.ready(list) ? 'ready' : 'loading';
  }, [key]);
  const current = useSyncExternalStore(subscribe, state, () => 'ready' as const);
  const broken = current === 'broken';
  useEffect(() => {
    if (!broken) return;
    const again = () => drawings.request(key.split('\n'));
    const timer = setInterval(again, RETRY_MS);
    window.addEventListener('online', again);
    return () => {
      clearInterval(timer);
      window.removeEventListener('online', again);
    };
  }, [broken, key]);
  return current;
}
