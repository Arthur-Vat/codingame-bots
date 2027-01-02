/* A turn of A Code of Ice and Fire, action by action: the positions between two frames, rebuilt
   from the frame's `steps` (games/ice-and-fire/studio). No rules here: a step says what changed. */

import { labelOf } from './turn';
import {
  asIceAndFireFrame,
  type Building,
  type IceAndFireFrame,
  type Marks,
  type Now,
  type Step,
  type Unit,
} from './view';

/** A position of a turn, with the words for the action that led to it ('' when they are not known). */
export interface Position {
  frame: IceAndFireFrame;
  label: string;
}

/** The label of what follows the last command: the next seat's start of turn. */
export const END_OF_TURN = 'End of turn';
/** The label of a turn that changed nothing. */
export const NO_ACTION = 'No action';

const sameUnit = (a: Unit, b: Unit): boolean =>
  a.id === b.id && a.owner === b.owner && a.level === b.level && a.x === b.x && a.y === b.y;
const sameBuilding = (a: Building, b: Building): boolean =>
  a.owner === b.owner && a.kind === b.kind && a.x === b.x && a.y === b.y;

/** Whether two lists have the same items, in the same order. */
function sameList<T>(a: readonly T[], b: readonly T[], same: (x: T, y: T) => boolean): boolean {
  return a.length === b.length && a.every((item, i) => same(item, b[i]!));
}

const sameGrid = <T>(a: readonly T[][], b: readonly T[][]): boolean =>
  sameList(a, b, (row, other) => row === other || sameList(row, other, Object.is));

/** Whether two positions show the same board: gold and income may differ. */
export function sameBoard(a: IceAndFireFrame, b: IceAndFireFrame): boolean {
  return (
    sameGrid(a.owner, b.owner) &&
    sameGrid(a.active, b.active) &&
    sameList(a.units, b.units, sameUnit) &&
    sameList(a.buildings, b.buildings, sameBuilding)
  );
}

/** What changed from one position to another, as the adapter writes it in a frame's `last`. */
export function changes(before: IceAndFireFrame, after: IceAndFireFrame): Marks {
  const old = new Map(before.units.map((unit) => [unit.id, unit]));
  const kept = new Set(after.units.map((unit) => unit.id));
  const marks: Marks = { moved: [], trained: [], built: [], removed: [] };
  for (const { id, level, x, y } of after.units) {
    const was = old.get(id);
    if (was === undefined) marks.trained.push({ id, level, x, y });
    else if (was.x !== x || was.y !== y) {
      marks.moved.push({ id, from: [was.x, was.y], to: [x, y] });
    }
  }
  marks.removed = before.units.filter((unit) => !kept.has(unit.id));
  for (const building of after.buildings) {
    const { kind, x, y } = building;
    if (kind !== 'hq' && !before.buildings.some((b) => sameBuilding(b, building))) {
      marks.built.push({ kind, x, y });
    }
  }
  return marks;
}

/** The grid with some cells changed: only the rows that change are copied. */
function patched<T>(grid: T[][], cells: readonly { x: number; y: number; value: T }[]): T[][] {
  const next = [...grid];
  for (const { x, y, value } of cells) {
    const row = next[y];
    if (row === undefined || Object.is(row[x], value)) continue;
    const copy = row === grid[y] ? [...row] : row;
    copy[x] = value;
    next[y] = copy;
  }
  return next;
}

/**
 * The position after a step; `last`, `turn` and the rest are the ones of the position before it. So
 * is the chance of winning: half a turn is not a position to judge, and the bar moves once a turn.
 */
function applied(before: IceAndFireFrame, step: Step): IceAndFireFrame {
  const dropped = new Set([...step.gone, ...step.units.map((unit) => unit.id)]);
  const razed = new Set(step.razed.map(([x, y]) => `${x},${y}`));
  return {
    ...before,
    owner: patched(
      before.owner,
      step.cells.map(([x, y, value]) => ({ x, y, value })),
    ),
    active: patched(
      before.active,
      step.cells.map(([x, y, , value]) => ({ x, y, value })),
    ),
    units: [...before.units.filter((unit) => !dropped.has(unit.id)), ...step.units].sort(
      (a, b) => a.id - b.id,
    ),
    buildings: [
      ...before.buildings.filter(({ x, y }) => !razed.has(`${x},${y}`)),
      ...step.built,
    ].sort((a, b) => a.y - b.y || a.x - b.x),
    gold: step.gold,
    income: step.income,
    military: step.military,
  };
}

/**
 * The positions of the turn from `previous` to `frame`: one after each command, then the frame.
 * When the turn's end changes nothing on the board, the last command's position and the frame are
 * one. A frame without steps is the turn's only position.
 */
export function turnPositions(previous: IceAndFireFrame, frame: IceAndFireFrame): Position[] {
  const { steps, last } = frame;
  if (steps === undefined || last === null) return [{ frame, label: '' }];
  if (steps.length === 0) {
    return [{ frame, label: sameBoard(previous, frame) ? NO_ACTION : END_OF_TURN }];
  }
  const positions: Position[] = [];
  const add = (before: IceAndFireFrame, after: IceAndFireFrame, label: string): void => {
    const now: Now = { label, ...changes(before, after) };
    positions.push({ frame: { ...after, now }, label });
  };
  // The turn being played, on the board it started from.
  let before: IceAndFireFrame = { ...previous, to_move: last.seat, result: null };
  delete before.steps;
  delete before.now;
  for (const [index, step] of steps.entries()) {
    const label = labelOf(step.text, before);
    const after = applied(before, step);
    if (index === steps.length - 1 && sameBoard(after, frame)) {
      add(before, frame, label);
      return positions;
    }
    after.last = { seat: last.seat, answer: last.answer, ...changes(previous, after) };
    add(before, after, label);
    before = after;
  }
  add(before, frame, END_OF_TURN);
  return positions;
}

/** `turnPositions` for frames nobody has checked: one of another shape is its turn's only position. */
export function uncheckedTurnPositions(
  previous: unknown,
  frame: unknown,
): { frame: unknown; label: string }[] {
  const before = asIceAndFireFrame(previous);
  const after = asIceAndFireFrame(frame);
  if (before === null || after === null) return [{ frame, label: '' }];
  return turnPositions(before, after);
}

/**
 * The marks of a position in two parts: this action's, and those left by the turn's earlier ones.
 * Without `now` every mark is this one's.
 */
export function splitMarks(frame: IceAndFireFrame): { now: Marks; earlier: Marks } {
  const none: Marks = { moved: [], trained: [], built: [], removed: [] };
  const { last, now } = frame;
  if (last === null) return { now: now ?? none, earlier: none };
  if (now === undefined) return { now: last, earlier: none };
  const other =
    (shown: readonly { id: number }[]) =>
    ({ id }: { id: number }): boolean =>
      !shown.some((mark) => mark.id === id);
  return {
    now,
    earlier: {
      moved: last.moved.filter(other(now.moved)),
      trained: last.trained.filter(other(now.trained)),
      removed: last.removed.filter(other(now.removed)),
      built: last.built.filter(({ x, y }) => !now.built.some((b) => b.x === x && b.y === y)),
    },
  };
}
