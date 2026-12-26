/* Dragging a unit over the map: from the pointer to the cells, without the page (useDrag.ts has
   the events). */

import { SIZE, type Point } from './view';

/** How far the pointer goes, in pixels, before a press becomes a drag: a finger is less steady. */
export const SLOP = { mouse: 5, touch: 9 };

export interface Box {
  left: number;
  top: number;
  width: number;
  height: number;
}

/**
 * The point of the map under the pointer, in cells: (0, 0) is the first cell's corner. The map is
 * drawn as large as its box allows, in its middle, with `gutter` cells for the coordinates.
 */
export function pointAt(clientX: number, clientY: number, box: Box, gutter: number): Point {
  const scale = Math.min(box.width, box.height) / (SIZE + gutter);
  if (!(scale > 0)) return [-1, -1];
  const left = box.left + (box.width - scale * (SIZE + gutter)) / 2;
  const top = box.top + (box.height - scale * (SIZE + gutter)) / 2;
  return [(clientX - left) / scale - gutter, (clientY - top) / scale - gutter];
}

/** The cell a point is in, or null outside the map. */
export function cellOf([x, y]: Point): Point | null {
  const cell: Point = [Math.floor(x), Math.floor(y)];
  return cell.every((at) => at >= 0 && at < SIZE) ? cell : null;
}

export const isSame = (a: Point | null, b: Point | null): boolean =>
  a !== null && b !== null && a[0] === b[0] && a[1] === b[1];

/**
 * Whether a unit can be dropped on a cell: one of its `targets`, or, while these are not known, any
 * land next to it, for the referee to judge.
 */
export function takesDrop(
  cell: Point,
  home: Point,
  targets: readonly Point[] | undefined,
  isVoid: boolean[][],
): boolean {
  if (targets !== undefined) return targets.some((target) => isSame(target, cell));
  const away = Math.abs(cell[0] - home[0]) + Math.abs(cell[1] - home[1]);
  return away === 1 && isVoid[cell[1]]?.[cell[0]] === false;
}
