import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import { countOf, SeatCard } from './Card';
import { sample } from './sample';
import { BOARD_THEMES, groundUrl, trailColours } from './themes';
import { upkeepOf } from './turn';

/** The relative luminance of a `#rrggbb` colour (WCAG 2). */
function luminance(colour: string): number {
  const part = (at: number) => {
    const v = parseInt(colour.slice(at, at + 2), 16) / 255;
    return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * part(1) + 0.7152 * part(3) + 0.0722 * part(5);
}

function contrast(a: string, b: string): number {
  const [low, high] = [luminance(a), luminance(b)].sort((x, y) => x - y) as [number, number];
  return (high + 0.05) / (low + 0.05);
}

/** `part` of `a` in `b`, as `color-mix(in srgb, a part, b)`. */
const mix = (a: string, b: string, part: number): string =>
  '#' +
  [1, 3, 5]
    .map((at) => {
      const [x, y] = [a, b].map((c) => parseInt(c.slice(at, at + 2), 16)) as [number, number];
      return Math.round(x * part + y * (1 - part))
        .toString(16)
        .padStart(2, '0');
    })
    .join('');

const card = (seat: number, frame: unknown) =>
  renderToStaticMarkup(
    createElement(SeatCard, {
      seat,
      frame,
      interactive: false,
      className: 'player',
      children: 'the name',
    }),
  );

describe("a player's card", () => {
  it('counts the upkeep of the units on active cells only', () => {
    const frame = sample();
    // Blue's level 3 unit is on a cell that is not active: it costs nothing.
    expect([upkeepOf(frame, 0), upkeepOf(frame, 1)]).toEqual([1, 0]);
    frame.active[10]![11] = true;
    frame.units.push({ id: 5, owner: 1, level: 2, x: 11, y: 11 });
    expect([upkeepOf(frame, 0), upkeepOf(frame, 1)]).toEqual([1, 24]);
  });

  it('counts the units by level, the towers and the mines of its seat', () => {
    const frame = sample();
    frame.units.push({ id: 6, owner: 0, level: 1, x: 0, y: 1 });
    frame.buildings.push(
      { owner: 0, kind: 'mine', x: 3, y: 3 },
      { owner: 1, kind: 'tower', x: 9, y: 9 },
      { owner: 1, kind: 'tower', x: 9, y: 8 },
    );
    const pieces = ['unit-1', 'unit-2', 'unit-3', 'tower', 'mine'] as const;
    expect(pieces.map((piece) => countOf(frame, 0, piece))).toEqual([2, 0, 0, 0, 1]);
    expect(pieces.map((piece) => countOf(frame, 1, piece))).toEqual([0, 0, 1, 2, 0]);
  });

  it('names its figures, and keeps the parts of the strip', () => {
    const red = card(0, sample());
    expect(red).toContain('the name');
    for (const [name, value] of [
      ['Gold', '12'],
      ['Income', '+5'],
      ['Upkeep', '1'],
      ['Power', '1'],
    ]) {
      expect(red).toContain(`<dt>${name}</dt><dd>${value}</dd>`);
    }
    expect(card(1, sample())).toContain('<dt>Income</dt><dd>-2</dd>');
  });

  it('keeps its banner without a position, and draws no figures', () => {
    const empty = card(1, undefined);
    expect(empty).toContain('hq-ice');
    expect(empty).not.toContain('<dl');
  });

  it('has the ground of every board, and a text that reads well on it', () => {
    for (const { id, card: colours } of BOARD_THEMES) {
      for (const side of ['fire', 'ice'] as const) {
        expect(groundUrl(id, `ground-${side}`), `${id} ${side}`).not.toBe('');
        const { ground, ink, away } = colours[side];
        // The name on the ground, and the figures' names (app.css: --soft) on their part of the card.
        expect(contrast(ink, ground), `${id} ${side}`).toBeGreaterThanOrEqual(4.5);
        for (const share of [0.8, 0.65]) {
          const part = mix(ground, away, share);
          expect(contrast(mix(ink, ground, 0.8), part), `${id} ${side}`).toBeGreaterThanOrEqual(
            4.5,
          );
        }
      }
    }
  });
});

describe('the streaks of the units that moved', () => {
  it('are seen on the cells of every board', () => {
    for (const theme of BOARD_THEMES) {
      const { r, b } = trailColours(theme);
      // As the streak is painted at the unit: 85% of its colour (Trails.tsx).
      const seen = (colour: string, ground: string) => contrast(mix(colour, ground, 0.85), ground);
      expect(seen(r, theme.card.fire.ground), theme.id).toBeGreaterThanOrEqual(2.5);
      expect(seen(b, theme.card.ice.ground), theme.id).toBeGreaterThanOrEqual(2.5);
    }
  });
});
