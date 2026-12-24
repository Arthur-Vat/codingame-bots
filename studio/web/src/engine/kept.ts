/* The browser engine's sessions as they are kept across a reload: the `RulesState` of each, as it
   is (src/kept.ts). Only the shape is checked here; the engine also asks the rules to accept it. */

import { isObject, keptStore, type KeptStore } from '../kept';
import type { RulesState } from './rules';

export type SessionKeeper = KeptStore<RulesState>;

const isSeat = (value: unknown): boolean => value === 0 || value === 1;

function isSeatInfo(value: unknown): boolean {
  if (!isObject(value)) return false;
  if (value.kind === 'human') return typeof value.name === 'string';
  const iters = value.fixed_iters;
  return (
    value.kind === 'bot' &&
    typeof value.release === 'string' &&
    typeof value.think_ms === 'number' &&
    (value.mode === 'fixed' || value.mode === 'realtime') &&
    (iters === null ||
      iters === undefined ||
      (Number.isSafeInteger(iters) && (iters as number) > 0))
  );
}

const isAnswer = (value: unknown): boolean =>
  isObject(value) &&
  isSeat(value.seat) &&
  typeof value.ms === 'number' &&
  Array.isArray(value.lines) &&
  value.lines.every((line) => typeof line === 'string');

function isResult(value: unknown): boolean {
  return (
    value === null ||
    (isObject(value) &&
      (value.winner === null || isSeat(value.winner)) &&
      isObject(value.end) &&
      typeof value.end.kind === 'string')
  );
}

export function checkState(value: unknown): RulesState | null {
  return isObject(value) &&
    typeof value.game === 'string' &&
    typeof value.seed === 'number' &&
    typeof value.opening_plies === 'number' &&
    Array.isArray(value.seats) &&
    value.seats.length === 2 &&
    value.seats.every(isSeatInfo) &&
    Array.isArray(value.turns) &&
    value.turns.every((turn) => Array.isArray(turn) && turn.every(isAnswer)) &&
    isResult(value.result)
    ? (value as unknown as RulesState)
    : null;
}

export function keptSessions(
  storage?: () => Storage | undefined,
  now?: () => number,
): SessionKeeper {
  return keptStore('session', checkState, storage, now);
}
