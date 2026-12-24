import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { Drawings, DRAWING_LIMIT_MS } from './drawings';
import { drawingsOf, groundUrl, pieceUrl } from './themes';

describe('Drawings', () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  /** A loader whose drawings come, or fail, when the test says so. */
  function byHand() {
    const waiting = new Map<string, { come: () => void; fail: () => void }>();
    const load = vi.fn(
      (url: string) =>
        new Promise<void>((resolve, reject) => {
          waiting.set(url, { come: resolve, fail: () => reject(new Error('gone')) });
        }),
    );
    return { load, waiting };
  }

  it('is ready once every drawing is loaded, and asks for each once', async () => {
    const { load, waiting } = byHand();
    const drawings = new Drawings(load);
    const heard = vi.fn();
    const leave = drawings.subscribe(heard);
    expect(drawings.ready(['a'])).toBe(false);
    drawings.request(['a', 'b']);
    drawings.request(['b', 'a']);
    expect(load).toHaveBeenCalledTimes(2);
    waiting.get('a')!.come();
    await vi.advanceTimersByTimeAsync(0);
    expect(drawings.ready(['a'])).toBe(true);
    expect(drawings.ready(['a', 'b'])).toBe(false);
    waiting.get('b')!.come();
    await vi.advanceTimersByTimeAsync(0);
    expect(drawings.ready(['a', 'b'])).toBe(true);
    expect(heard).toHaveBeenCalledTimes(2);
    // The time limit says nothing more of a drawing that came.
    await vi.advanceTimersByTimeAsync(5 * DRAWING_LIMIT_MS);
    expect(heard).toHaveBeenCalledTimes(2);
    leave();
  });

  it('does not wait for a drawing that fails, nor longer than the limit', async () => {
    const { load, waiting } = byHand();
    const drawings = new Drawings(load);
    const heard = vi.fn();
    const leave = drawings.subscribe(heard);
    drawings.request(['gone', 'slow']);
    waiting.get('gone')!.fail();
    await vi.advanceTimersByTimeAsync(DRAWING_LIMIT_MS - 1);
    expect(drawings.ready(['gone'])).toBe(true);
    expect(drawings.ready(['slow'])).toBe(false);
    await vi.advanceTimersByTimeAsync(1);
    expect(drawings.ready(['slow'])).toBe(true);
    leave();
    waiting.get('slow')!.come();
    await vi.advanceTimersByTimeAsync(0);
    expect(heard).toHaveBeenCalledTimes(2);
  });
});

describe('drawingsOf', () => {
  it('lists every drawing of the two themes and no other', () => {
    const urls = drawingsOf('lava', 'deco');
    // Three units, an HQ, a mine and a tower for each side; seven grounds.
    expect(urls).toHaveLength(12 + 7);
    expect(urls).toContain(pieceUrl('lava', 'unit-ice-3'));
    expect(urls).toContain(groundUrl('deco', 'ground-fire-cut-off'));
    expect(urls).not.toContain(groundUrl('lava', 'ground-fire'));
  });
});

describe('Drawings that fail', () => {
  it('are marked broken, asked for again, and mended once they come', async () => {
    let online = false;
    const load = vi.fn(async () => {
      if (!online) throw new Error('offline');
    });
    const drawings = new Drawings(load);
    const heard = vi.fn();
    drawings.subscribe(heard);
    drawings.request(['a']);
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(drawings.broken(['a'])).toBe(true);
    drawings.request(['a']);
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(load).toHaveBeenCalledTimes(2);
    online = true;
    drawings.request(['a']);
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(drawings.broken(['a'])).toBe(false);
    expect(drawings.ready(['a'])).toBe(true);
    expect(heard).toHaveBeenCalledTimes(2);
  });
});
