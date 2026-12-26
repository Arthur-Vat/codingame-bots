import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { GLIDE_MS, changeBetween } from './glide';
import { sample } from './sample';
import type { IceAndFireFrame } from './view';

/** The sample after `change`, on a copy. */
function after(change: (frame: IceAndFireFrame) => void): IceAndFireFrame {
  const frame = structuredClone(sample());
  change(frame);
  return frame;
}

describe('changeBetween', () => {
  it('has nothing to move for the same position, or an equal one', () => {
    const frame = sample();
    for (const next of [frame, sample()]) {
      const change = changeBetween(frame, next);
      expect(change.still).toBe(false);
      expect([change.ground, change.gone, change.razed]).toEqual([[], [], []]);
      expect(change.fresh.size + change.built.size).toBe(0);
    }
  });

  it('says what came, what went and which cells changed', () => {
    const [mover, other] = sample().units;
    const next = after((frame) => {
      frame.units = frame.units.filter((unit) => unit.id !== other!.id);
      frame.units.find((unit) => unit.id === mover!.id)!.x += 1;
      frame.units.push({ id: 99, owner: 0, level: 1, x: 4, y: 4 });
      frame.owner[4]![4] = 0;
      frame.active[4]![4] = true;
      frame.buildings.push({ owner: 0, kind: 'tower', x: 5, y: 5 });
    });
    const change = changeBetween(sample(), next);
    expect(change.still).toBe(false);
    expect([...change.fresh]).toEqual([99]);
    expect(change.gone.map((unit) => unit.id)).toEqual([other!.id]);
    expect(change.ground).toEqual([[4, 4]]);
    expect([...change.built]).toEqual(['5,5']);
    // And back: what came goes.
    const back = changeBetween(next, sample());
    expect(back.gone.map((unit) => unit.id)).toEqual([99]);
    expect([...back.fresh]).toEqual([other!.id]);
    expect(back.razed).toHaveLength(1);
    expect(back.built.size).toBe(0);
  });

  it('counts a cell cut off from its HQ, or joined again, among those that change', () => {
    const next = after((frame) => {
      const y = frame.owner.findIndex((row) => row.includes(0));
      const x = frame.owner[y]!.indexOf(0);
      frame.active[y]![x] = !frame.active[y]![x];
    });
    expect(changeBetween(sample(), next).ground).toHaveLength(1);
  });

  it('is still from one moment of the game to a far one, and to another map', () => {
    expect(
      changeBetween(
        sample(),
        after((frame) => (frame.turn += 2)),
      ).still,
    ).toBe(true);
    expect(
      changeBetween(
        sample(),
        after((frame) => (frame.turn += 1)),
      ).still,
    ).toBe(false);
    expect(
      changeBetween(
        sample(),
        after((frame) => (frame.units[0]!.x += 3)),
      ).still,
    ).toBe(true);
    expect(
      changeBetween(
        sample(),
        after((frame) => (frame.void[6]![6] = true)),
      ).still,
    ).toBe(true);
  });
});

describe('GLIDE_MS', () => {
  it('is the time of the style sheet', () => {
    const css = readFileSync(new URL('./board.css', import.meta.url), 'utf8');
    expect(css).toContain(`--glide: ${GLIDE_MS}ms;`);
  });
});
