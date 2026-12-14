import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import { SeatStats, turnCounter } from './Stats';
import { sample } from './sample';

describe('the seat stats', () => {
  it('shows gold, income and power with their names for screen readers', () => {
    const frame = sample();
    frame.gold = [12, 7];
    frame.income = [5, -2];
    frame.military = [1, 3];
    const red = renderToStaticMarkup(
      createElement(SeatStats, { frame, seat: 0, interactive: false }),
    );
    expect(red).toContain('aria-label="12 gold, income +5"');
    expect(red).toContain('aria-label="military power 1"');
    const blue = renderToStaticMarkup(
      createElement(SeatStats, { frame, seat: 1, interactive: false }),
    );
    expect(blue).toContain('aria-label="7 gold, income -2"');
    expect(blue).toContain('aria-label="military power 3"');
  });

  it('draws nothing for a frame it cannot read', () => {
    expect(
      renderToStaticMarkup(createElement(SeatStats, { frame: {}, seat: 0, interactive: false })),
    ).toBe('');
  });

  it('counts the turn out of 100', () => {
    const frame = sample();
    frame.turn = 4;
    expect(turnCounter(frame)).toBe('4/100');
    expect(turnCounter(null)).toBeNull();
  });
});
