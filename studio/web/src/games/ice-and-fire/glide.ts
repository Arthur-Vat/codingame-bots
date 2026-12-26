/* What a change of position moves on the board: the units that glide from cell to cell, and the
   ground and the pieces that fade as they do (board.css has the times). */

import type { Building, IceAndFireFrame, Point, Unit } from './view';

/** How long a unit glides, in milliseconds: `--glide` in board.css. */
export const GLIDE_MS = 220;

export interface Change {
  /** The positions do not follow each other: nothing glides nor fades. */
  still: boolean;
  /** The cells whose ground is no longer the same. */
  ground: Point[];
  /** The units that were not there: they fade in. */
  fresh: ReadonlySet<number>;
  /** The units that are no longer there, and the buildings: they fade out. */
  gone: Unit[];
  razed: Building[];
  /** The buildings that were not there, by their cell `x,y`. */
  built: ReadonlySet<string>;
}

const NONE: Change = {
  still: false,
  ground: [],
  fresh: new Set(),
  gone: [],
  razed: [],
  built: new Set(),
};
const STILL: Change = { ...NONE, still: true };

const at = ({ x, y }: { x: number; y: number }): string => `${x},${y}`;
const isNear = (a: Unit, b: Unit): boolean => Math.abs(a.x - b.x) + Math.abs(a.y - b.y) <= 1;

/** Whether one position can follow the other: the same map, at most a turn apart. */
function follows(before: IceAndFireFrame, after: IceAndFireFrame): boolean {
  return (
    Math.abs(before.turn - after.turn) <= 1 &&
    before.void.every((row, y) => row.every((cell, x) => cell === after.void[y]?.[x]))
  );
}

/** What to glide and fade from one position to the next, forwards or back. */
export function changeBetween(before: IceAndFireFrame, after: IceAndFireFrame): Change {
  if (before === after) return NONE;
  if (!follows(before, after)) return STILL;
  const was = new Map(before.units.map((unit) => [unit.id, unit]));
  const is = new Map(after.units.map((unit) => [unit.id, unit]));
  // A unit moves one cell a turn: one that is farther belongs to another moment of the game.
  for (const [id, unit] of is) {
    const old = was.get(id);
    if (old !== undefined && (old.owner !== unit.owner || !isNear(old, unit))) return STILL;
  }
  const same = (a: Building[]) => new Set(a.map((b) => `${b.owner} ${b.kind} ${at(b)}`));
  const [had, has] = [same(before.buildings), same(after.buildings)];
  const missing = (list: Building[], from: ReadonlySet<string>) =>
    list.filter((b) => !from.has(`${b.owner} ${b.kind} ${at(b)}`));
  const ground: Point[] = [];
  after.owner.forEach((row, y) =>
    row.forEach((owner, x) => {
      const old = before.owner[y]?.[x] ?? null;
      const joined = before.active[y]?.[x] === after.active[y]?.[x];
      if (owner !== old || (owner !== null && !joined)) ground.push([x, y]);
    }),
  );
  return {
    still: false,
    ground,
    fresh: new Set(after.units.filter((unit) => !was.has(unit.id)).map((unit) => unit.id)),
    gone: before.units.filter((unit) => !is.has(unit.id)),
    razed: missing(before.buildings, has),
    built: new Set(missing(after.buildings, had).map(at)),
  };
}
