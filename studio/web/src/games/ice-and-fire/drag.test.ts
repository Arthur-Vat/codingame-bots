import { describe, expect, it } from 'vitest';
import { cellOf, isSame, pointAt, takesDrop } from './drag';
import { sample } from './sample';

describe('pointAt', () => {
  it('goes from the pixels to the cells, the coordinates aside', () => {
    const box = { left: 100, top: 50, width: 1290, height: 1290 };
    // 12.9 cells of 100 pixels: the first cell starts 0.9 cells in.
    expect(pointAt(190, 140, box, 0.9)).toEqual([0, 0]);
    const [x, y] = pointAt(100 + 90 + 350, 50 + 90 + 1150, box, 0.9);
    expect(x).toBeCloseTo(3.5);
    expect(y).toBeCloseTo(11.5);
  });

  it('finds the map in the middle of a box that is not square', () => {
    const [x, y] = pointAt(400, 120, { left: 0, top: 0, width: 800, height: 240 }, 0);
    expect([x, y]).toEqual([6, 6]);
    expect(cellOf(pointAt(10, 120, { left: 0, top: 0, width: 800, height: 240 }, 0))).toBeNull();
  });

  it('is off the map while it has no size', () => {
    expect(cellOf(pointAt(5, 5, { left: 0, top: 0, width: 0, height: 0 }, 0.9))).toBeNull();
  });
});

describe('cellOf', () => {
  it('is the cell around the point, and none outside the map', () => {
    expect(cellOf([0, 0])).toEqual([0, 0]);
    expect(cellOf([11.99, 3.2])).toEqual([11, 3]);
    for (const point of [
      [-0.01, 4],
      [4, 12],
      [Number.NaN, 4],
    ] as [number, number][]) {
      expect(cellOf(point)).toBeNull();
    }
  });
});

describe('isSame', () => {
  it('compares two cells, and nothing is the same as no cell', () => {
    expect(isSame([1, 2], [1, 2])).toBe(true);
    expect(isSame([1, 2], [2, 1])).toBe(false);
    expect(isSame(null, null)).toBe(false);
  });
});

describe('takesDrop', () => {
  const isVoid = sample().void;

  it('is one of the cells the unit can move to, when they are known', () => {
    expect(takesDrop([2, 1], [1, 1], [[2, 1]], isVoid)).toBe(true);
    expect(takesDrop([1, 2], [1, 1], [[2, 1]], isVoid)).toBe(false);
    expect(takesDrop([2, 1], [1, 1], [], isVoid)).toBe(false);
  });

  it('is any land next to the unit while they are not', () => {
    const hole = isVoid.map((row) => [...row]);
    hole[1]![2] = true;
    expect(takesDrop([1, 2], [1, 1], undefined, hole)).toBe(true);
    expect(takesDrop([2, 1], [1, 1], undefined, hole)).toBe(false);
    expect(takesDrop([1, 1], [1, 1], undefined, hole)).toBe(false);
    expect(takesDrop([3, 1], [1, 1], undefined, hole)).toBe(false);
    expect(takesDrop([2, 2], [1, 1], undefined, hole)).toBe(false);
  });
});
