/* The shape checks of A Code of Ice and Fire's frames, part by part. Frames come from records users
   load, so nothing is taken on trust. */

import type { Building, Kind, Level, Now, Point, Seat, Step, Unit } from './view';

/** The map is 12 x 12 cells, x along a row, y down the rows. */
export const SIZE = 12;

/** No list in a frame is longer than the map has cells. */
const MAX_ITEMS = SIZE * SIZE;

export const isObject = (v: unknown): v is Record<string, unknown> =>
  typeof v === 'object' && v !== null && !Array.isArray(v);
export const isInt = (v: unknown): v is number => typeof v === 'number' && Number.isInteger(v);
const isCoord = (v: unknown): v is number => isInt(v) && v >= 0 && v < SIZE;
export const isSeat = (v: unknown): v is Seat => v === 0 || v === 1;
const isLevel = (v: unknown): v is Level => v === 1 || v === 2 || v === 3;
const isKind = (v: unknown): v is Kind => v === 'hq' || v === 'mine' || v === 'tower';
const isId = (v: unknown): v is number => isInt(v) && v >= 0;
export const isBool = (v: unknown): v is boolean => typeof v === 'boolean';
export const isOwner = (v: unknown): v is Seat | null => v === null || isSeat(v);

/** A list of at most `MAX_ITEMS` items that all pass the check. */
export function allOf<T>(v: unknown, check: (item: unknown) => item is T): v is T[] {
  return Array.isArray(v) && v.length <= MAX_ITEMS && v.every(check);
}

export function isGrid(v: unknown, check: (cell: unknown) => boolean): boolean {
  return (
    Array.isArray(v) &&
    v.length === SIZE &&
    v.every((row) => Array.isArray(row) && row.length === SIZE && row.every(check))
  );
}

export function isPoint(v: unknown): v is Point {
  return Array.isArray(v) && v.length === 2 && isCoord(v[0]) && isCoord(v[1]);
}

/** A pair of whole numbers: a value for each seat. */
export function isPair(v: unknown): v is [number, number] {
  return Array.isArray(v) && v.length === 2 && isInt(v[0]) && isInt(v[1]);
}

export function isUnit(v: unknown): v is Unit {
  return isPiece(v) && isSeat(v['owner']);
}

export function isBuilding(v: unknown): v is Building {
  return (
    isObject(v) && isSeat(v['owner']) && isKind(v['kind']) && isCoord(v['x']) && isCoord(v['y'])
  );
}

/** What every description of a unit has: its id, its level and its cell. */
function isPiece(v: unknown): v is Record<string, unknown> {
  return isObject(v) && isId(v['id']) && isLevel(v['level']) && isCoord(v['x']) && isCoord(v['y']);
}

const isMove = (v: unknown): v is unknown =>
  isObject(v) && isId(v['id']) && isPoint(v['from']) && isPoint(v['to']);

const isBuilt = (v: unknown): v is unknown =>
  isObject(v) &&
  (v['kind'] === 'mine' || v['kind'] === 'tower') &&
  isCoord(v['x']) &&
  isCoord(v['y']);

/** The four lists of what changed, as `last` and `now` have them. */
function hasMarks(v: Record<string, unknown>): boolean {
  return (
    allOf(v['moved'], isMove) &&
    allOf(v['trained'], isPiece) &&
    allOf(v['built'], isBuilt) &&
    allOf(v['removed'], isUnit)
  );
}

export function isLast(v: unknown): boolean {
  return isObject(v) && isSeat(v['seat']) && typeof v['answer'] === 'string' && hasMarks(v);
}

export function isNow(v: unknown): v is Now {
  return isObject(v) && typeof v['label'] === 'string' && hasMarks(v);
}

const isChangedCell = (v: unknown): v is Step['cells'][number] =>
  Array.isArray(v) &&
  v.length === 4 &&
  isCoord(v[0]) &&
  isCoord(v[1]) &&
  isOwner(v[2]) &&
  isBool(v[3]);

/** One command of a turn, as the adapter's `steps` has it. */
/** A chance of winning, or none. */
export const isChance = (v: unknown): boolean =>
  v === undefined || v === null || (typeof v === 'number' && v >= 0 && v <= 1);

export function isStep(v: unknown): v is Step {
  return (
    isObject(v) &&
    typeof v['text'] === 'string' &&
    allOf(v['cells'], isChangedCell) &&
    allOf(v['gone'], isId) &&
    allOf(v['units'], isUnit) &&
    allOf(v['razed'], isPoint) &&
    allOf(v['built'], isBuilding) &&
    isPair(v['gold']) &&
    isPair(v['income']) &&
    isPair(v['military']) &&
    isChance(v['chance'])
  );
}
