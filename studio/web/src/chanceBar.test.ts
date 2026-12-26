import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import { ChanceBar, percentages } from './ChanceBar';
import { chances } from './games/registry';
import { sample } from './games/ice-and-fire/sample';

const bar = (chance: number | null, bottom = 0) =>
  renderToStaticMarkup(createElement(ChanceBar, { chance, bottom, names: ['Red', 'Blue'] }));

describe('percentages', () => {
  it('are whole and make 100, whatever the chance', () => {
    expect(percentages(0.5)).toEqual([50, 50]);
    expect(percentages(0.336)).toEqual([34, 66]);
    // Certain only once the game is won.
    expect(percentages(0.999)).toEqual([99, 1]);
    expect(percentages(0.001)).toEqual([1, 99]);
    expect(percentages(1)).toEqual([100, 0]);
    expect(percentages(0)).toEqual([0, 100]);
    expect(percentages(-1)).toEqual([0, 100]);
    expect(percentages(2)).toEqual([100, 0]);
  });
});

describe('ChanceBar', () => {
  it('gives the share of the side at the foot of the board, and says both chances', () => {
    expect(bar(0.72)).toContain('--share:72.0%');
    expect(bar(0.72)).toContain('foot-0');
    expect(bar(0.72, 1)).toContain('--share:28.0%');
    expect(bar(0.72, 1)).toContain('foot-1');
    for (const bottom of [0, 1]) {
      expect(bar(0.72, bottom)).toMatch(/aria-label="Chances of winning: .*72%, .*28%"/);
    }
  });

  it('keeps its room and says nothing without a chance', () => {
    expect(bar(null)).toBe('<div class="chance off" aria-hidden="true"></div>');
  });
});

describe('chances', () => {
  it('are read from the frames of a game that has them, and of no other', () => {
    const of = chances['ice-and-fire']!;
    expect(of({ ...sample(), chance: 0.25 })).toBe(0.25);
    expect(of(sample())).toBeNull();
    expect(of('nonsense')).toBeNull();
    expect(chances['uttt']).toBeUndefined();
  });

  it('refuse a frame whose chance is not one', () => {
    for (const chance of [-0.1, 1.1, '0.5', NaN]) {
      expect(chances['ice-and-fire']!({ ...sample(), chance }), String(chance)).toBeNull();
    }
  });
});
