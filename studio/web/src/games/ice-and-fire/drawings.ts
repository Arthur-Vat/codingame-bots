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

/** The drawings asked for, and those a board need not wait for: loaded, failed, or too slow. */
export class Drawings {
  private readonly asked = new Set<string>();
  private readonly settled = new Set<string>();
  private readonly listeners = new Set<() => void>();
  private readonly load: LoadDrawing;
  private readonly limit: number;

  constructor(load: LoadDrawing, limit = DRAWING_LIMIT_MS) {
    this.load = load;
    this.limit = limit;
  }

  /** Asks for the drawings not asked for yet. */
  request(urls: readonly string[]): void {
    for (const url of urls) {
      if (this.asked.has(url)) continue;
      this.asked.add(url);
      const settle = () => {
        clearTimeout(timer);
        if (this.settled.has(url)) return;
        this.settled.add(url);
        for (const listener of [...this.listeners]) listener();
      };
      const timer = setTimeout(settle, this.limit);
      this.load(url).then(settle, settle);
    }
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

/** Loads these drawings, and tells whether a board that uses them may change. */
export function useDrawings(urls: readonly string[]): boolean {
  // The list is a new one at each call; its text is the same for the same themes.
  const key = urls.join('\n');
  useEffect(() => drawings.request(key.split('\n')), [key]);
  const ready = useCallback(() => drawings.ready(key.split('\n')), [key]);
  return useSyncExternalStore(subscribe, ready, () => true);
}
