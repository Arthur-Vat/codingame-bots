/* Pure helpers for A Code of Ice and Fire's board: the frame's shape check and the words and
   geometry the renderer draws. They hold no rules; the frame comes from the adapter
   (games/ice-and-fire/studio). Seat 0 is red (HQ at 0,0, plays first), seat 1 is blue. */

import {
  SIZE,
  allOf,
  isBool,
  isBuilding,
  isGrid,
  isInt,
  isLast,
  isNow,
  isObject,
  isOwner,
  isPair,
  isPoint,
  isSeat,
  isStep,
  isChance,
  isUnit,
} from './shape';

export { SIZE } from './shape';

export type Seat = 0 | 1;
export type Kind = 'hq' | 'mine' | 'tower';
export type Point = [number, number];
export type Level = 1 | 2 | 3;

/** A game lasts this many game turns. */
export const TURNS = 100;

export interface Building {
  owner: Seat;
  kind: Kind;
  x: number;
  y: number;
}

export interface Unit {
  id: number;
  owner: Seat;
  level: Level;
  x: number;
  y: number;
}

/** What changed between two positions, which the board marks. */
export interface Marks {
  moved: { id: number; from: Point; to: Point }[];
  trained: { id: number; level: Level; x: number; y: number }[];
  built: { kind: 'mine' | 'tower'; x: number; y: number }[];
  removed: { id: number; owner: Seat; level: Level; x: number; y: number }[];
}

/** What a turn changed so far, and the answer it comes from. */
export interface Last extends Marks {
  seat: Seat;
  answer: string;
}

/** What one action of a turn changed, and the words for it (steps.ts). */
export interface Now extends Marks {
  label: string;
}

/** What one command of a turn changed from the position before it, as the adapter writes it. */
export interface Step {
  text: string;
  cells: [x: number, y: number, owner: Seat | null, active: boolean][];
  gone: number[];
  units: Unit[];
  razed: Point[];
  built: Building[];
  gold: [number, number];
  income: [number, number];
  military: [number, number];
  /** Red's chance of winning if the turn ended here, from 0 to 1. */
  chance?: number | null;
}

/** The JSON frame of games/ice-and-fire/studio. Grids are 12 rows (y) of 12 entries (x). */
export interface IceAndFireFrame {
  void: boolean[][];
  owner: (Seat | null)[][];
  active: boolean[][];
  mine_spots: Point[];
  buildings: Building[];
  units: Unit[];
  gold: [number, number];
  income: [number, number];
  military: [number, number];
  turn: number;
  to_move: Seat | null;
  last: Last | null;
  result: null | { winner: Seat | null; end: 'hq' | 'turns' };
  /** Red's chance of winning, from 0 to 1, by the plan bot's networks; null in the turn editor. */
  chance?: number | null;
  /** The turn's commands that changed the position; absent, the turn has one position. */
  steps?: Step[];
  /** Set by steps.ts on a position seen action by action: what the last action alone changed. */
  now?: Now;
}

function isResult(v: unknown): boolean {
  return isObject(v) && isOwner(v['winner']) && (v['end'] === 'hq' || v['end'] === 'turns');
}

/** Reads `value` as a frame, or gives null when it does not have a frame's exact shape. */
export function asIceAndFireFrame(value: unknown): IceAndFireFrame | null {
  if (!isObject(value)) return null;
  const v = value;
  const turn = v['turn'];
  const ok =
    isGrid(v['void'], isBool) &&
    isGrid(v['owner'], isOwner) &&
    isGrid(v['active'], isBool) &&
    allOf(v['mine_spots'], isPoint) &&
    allOf(v['buildings'], isBuilding) &&
    allOf(v['units'], isUnit) &&
    isPair(v['gold']) &&
    isPair(v['income']) &&
    isPair(v['military']) &&
    isInt(turn) &&
    turn >= 1 &&
    turn <= TURNS &&
    isOwner(v['to_move']) &&
    (v['last'] === null || isLast(v['last'])) &&
    (v['result'] === null || isResult(v['result'])) &&
    isChance(v['chance']) &&
    (v['steps'] === undefined || allOf(v['steps'], isStep)) &&
    (v['now'] === undefined || isNow(v['now']));
  return ok ? (v as unknown as IceAndFireFrame) : null;
}

/** The board before anything is played and nothing can be: bare cells, nothing on them. */
export function emptyFrame(): IceAndFireFrame {
  const grid = <T>(fill: T): T[][] => Array.from({ length: SIZE }, () => Array<T>(SIZE).fill(fill));
  return {
    void: grid(false),
    owner: grid<Seat | null>(null),
    active: grid(false),
    mine_spots: [],
    buildings: [],
    units: [],
    gold: [0, 0],
    income: [0, 0],
    military: [0, 0],
    turn: 1,
    to_move: null,
    last: null,
    result: null,
  };
}

export const seatName = (seat: Seat): string => (seat === 0 ? 'Red' : 'Blue');

const KIND_NAMES: Record<Kind, string> = { hq: 'HQ', mine: 'mine', tower: 'tower' };
export const kindName = (kind: Kind): string => KIND_NAMES[kind];

/** A number with its sign: +5, +0, -3. */
export const signed = (n: number): string => (n < 0 ? `-${-n}` : `+${n}`);

/** The turn counter: `turn 12 / 100`. */
export const turnText = (frame: IceAndFireFrame): string => `turn ${frame.turn} / ${TURNS}`;

/** Whose move it is, or that the game is over; empty when there is no game. */
export function toMoveText(frame: IceAndFireFrame): string {
  if (frame.to_move !== null) return `${seatName(frame.to_move)} to move`;
  return frame.result === null ? '' : 'Game over';
}

/** The last answer, or the action shown, with the seat that gave it; empty at the start. */
export function answerText(frame: IceAndFireFrame): string {
  if (frame.last === null) return '';
  const text = (frame.now?.label ?? frame.last.answer).trim();
  return `${seatName(frame.last.seat)}: ${text === '' ? '(empty answer)' : text}`;
}

/** The text a screen reader gets for the whole board. */
export function boardLabel(frame: IceAndFireFrame): string {
  return [
    'A Code of Ice and Fire board',
    turnText(frame),
    toMoveText(frame),
    `gold ${frame.gold[0]} red, ${frame.gold[1]} blue`,
    `military power ${frame.military[0]} red, ${frame.military[1]} blue`,
  ]
    .filter((part) => part !== '')
    .join(', ');
}

/** How a finished game ended, from the frame's result; null while it is not over. */
export function resultDetail(frame: IceAndFireFrame): string | null {
  const result: unknown = frame.result;
  if (!isObject(result)) return null;
  const { winner, end } = result;
  if (end === 'hq') {
    return isSeat(winner)
      ? `${seatName(winner)} captured ${seatName(winner === 0 ? 1 : 0)}'s HQ.`
      : null;
  }
  if (end === 'turns') {
    return isSeat(winner)
      ? `${seatName(winner)} had more military power after ${TURNS} turns.`
      : `Equal military power after ${TURNS} turns.`;
  }
  return null;
}

/** The centre of a cell, in the board's units (a cell is 1 x 1). */
export const centre = ([x, y]: Point): Point => [x + 0.5, y + 0.5];

/**
 * An arrow between two cells' centres: the shaft, kept off the unit's disc, and the head's
 * corners. Null when both ends are one cell.
 */
export function arrow(
  from: Point,
  to: Point,
): { x1: number; y1: number; x2: number; y2: number; head: string } | null {
  const [fx, fy] = centre(from);
  const [tx, ty] = centre(to);
  const length = Math.hypot(tx - fx, ty - fy);
  if (length === 0) return null;
  const ux = (tx - fx) / length;
  const uy = (ty - fy) / length;
  const size = 0.3;
  const tipX = tx - ux * 0.15;
  const tipY = ty - uy * 0.15;
  const baseX = tipX - ux * size;
  const baseY = tipY - uy * size;
  const half = size * 0.55;
  const head = [
    [tipX, tipY],
    [baseX - uy * half, baseY + ux * half],
    [baseX + uy * half, baseY - ux * half],
  ]
    .map(([px, py]) => `${px?.toFixed(3)},${py?.toFixed(3)}`)
    .join(' ');
  return { x1: fx + ux * 0.3, y1: fy + uy * 0.3, x2: baseX, y2: baseY, head };
}

/** The diagonal strokes, one path, that mark cells as cut off from their owner's HQ. */
export function hatchPath(cells: readonly Point[]): string {
  const r = (n: number): number => +n.toFixed(2);
  return cells
    .map(
      ([x, y]) =>
        `M${r(x + 0.12)} ${r(y + 0.88)}L${r(x + 0.88)} ${r(y + 0.12)}` +
        `M${r(x + 0.12)} ${r(y + 0.5)}L${r(x + 0.5)} ${r(y + 0.12)}` +
        `M${r(x + 0.5)} ${r(y + 0.88)}L${r(x + 0.88)} ${r(y + 0.5)}`,
    )
    .join('');
}

/**
 * Whether a unit stands on a cell of its owner that is cut off from the owner's HQ. Such a unit
 * stays on the board, and can still block or be beaten, until the start of its owner's next turn,
 * when it dies (games/ice-and-fire/RULES.md, "Start of a player's turn" and "Active cells").
 */
export function isDoomed(frame: IceAndFireFrame, unit: Unit): boolean {
  return frame.owner[unit.y]?.[unit.x] === unit.owner && frame.active[unit.y]?.[unit.x] !== true;
}

/** The words that say when a unit on a cut-off cell dies. */
export const doomNote = (unit: Unit): string =>
  `cut off, dies at the start of ${seatName(unit.owner)}'s turn`;

/** The cells a seat owns that are cut off from its HQ (owned but not active). */
export function inactiveCells(frame: IceAndFireFrame, owner: Seat): Point[] {
  const cells: Point[] = [];
  for (let y = 0; y < SIZE; y++) {
    for (let x = 0; x < SIZE; x++) {
      if (frame.owner[y]?.[x] === owner && frame.active[y]?.[x] !== true) cells.push([x, y]);
    }
  }
  return cells;
}
