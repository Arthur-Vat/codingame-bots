/* What the page keeps in localStorage so that a reload, or leaving the game, loses nothing: one
   key per thing, `studio.<kind>.<session id>`, holding `{v, touched, state}`. Every access may
   fail (storage blocked or full, broken text): it then behaves as if nothing were kept, and never
   throws. What is read back is checked before it is used. */

/** How many entries of one kind are kept: the last touched ones. */
export const KEPT_MAX = 5;
/** Older entries are dropped. */
export const KEPT_AGE_MS = 7 * 24 * 60 * 60 * 1000;

export interface Kept<T> {
  id: string;
  touched: number;
  state: T;
}

export interface KeptStore<T> {
  load: (id: string) => T | null;
  /** False when the browser did not take it. */
  save: (id: string, state: T) => boolean;
  remove: (id: string) => void;
  /** Every entry that can be used, the last touched first. */
  all: () => Kept<T>[];
}

/** A store of one kind. `check` gives the value back when its shape is right, else null. */
export function keptStore<T>(
  kind: string,
  check: (value: unknown) => T | null,
  storage: () => Storage | undefined = () => globalThis.localStorage,
  now: () => number = Date.now,
): KeptStore<T> {
  const prefix = `studio.${kind}.`;

  const read = (store: Storage, id: string): Kept<T> | null => {
    try {
      const entry = JSON.parse(store.getItem(prefix + id) ?? 'null') as {
        v?: unknown;
        touched?: unknown;
        state?: unknown;
      } | null;
      if (entry?.v !== 1 || typeof entry.touched !== 'number') return null;
      if (!(now() - entry.touched <= KEPT_AGE_MS)) return null;
      const state = check(entry.state);
      return state === null ? null : { id, touched: entry.touched, state };
    } catch {
      return null;
    }
  };

  const keys = (store: Storage): string[] => {
    const found: string[] = [];
    for (let i = 0; i < store.length; i++) {
      const key = store.key(i);
      if (key?.startsWith(prefix)) found.push(key);
    }
    return found;
  };

  const all = (): Kept<T>[] => {
    try {
      const store = storage();
      if (store === undefined) return [];
      return keys(store)
        .flatMap((key) => read(store, key.slice(prefix.length)) ?? [])
        .sort((a, b) => b.touched - a.touched);
    } catch {
      return [];
    }
  };

  /** Drops what is too old, unreadable, or beyond the last touched ones. */
  const prune = (store: Storage) => {
    const good = all()
      .slice(0, KEPT_MAX)
      .map((entry) => prefix + entry.id);
    for (const key of keys(store)) if (!good.includes(key)) store.removeItem(key);
  };

  return {
    all,
    load(id) {
      try {
        const store = storage();
        return store === undefined ? null : (read(store, id)?.state ?? null);
      } catch {
        return null;
      }
    },
    save(id, state) {
      try {
        const store = storage();
        if (store === undefined) return false;
        const added = store.getItem(prefix + id) === null;
        store.setItem(prefix + id, JSON.stringify({ v: 1, touched: now(), state }));
        // Only a new key can make too many, so a game is not read back at each of its moves.
        if (added) prune(store);
        return true;
      } catch {
        return false;
      }
    },
    remove(id) {
      try {
        storage()?.removeItem(prefix + id);
      } catch {
        // Nothing was kept, then.
      }
    },
  };
}

export const isObject = (value: unknown): value is Record<string, unknown> =>
  typeof value === 'object' && value !== null && !Array.isArray(value);

const isStrings = (value: unknown): value is string[] =>
  Array.isArray(value) && value.every((item) => typeof item === 'string');

// ---- the unfinished turn of a game with free turns ----

interface Draft {
  turnKey: string;
  commands: string[];
}

const drafts = keptStore<Draft>('draft', (value) =>
  isObject(value) && typeof value.turnKey === 'string' && isStrings(value.commands)
    ? { turnKey: value.turnKey, commands: value.commands }
    : null,
);

/** The commands written for this turn of the session and not sent yet. */
export function loadDraft(sessionId: string, turnKey: string): string[] {
  const draft = drafts.load(sessionId);
  return draft?.turnKey === turnKey ? draft.commands : [];
}

export function saveDraft(sessionId: string, turnKey: string, commands: string[]): void {
  if (commands.length === 0) drafts.remove(sessionId);
  else drafts.save(sessionId, { turnKey, commands });
}

// ---- the clocks ----

export interface KeptClock {
  settings: { minutes: number; incrementSeconds: number };
  state: {
    remaining: (number | null)[];
    turns: (number | null)[];
    expired: number | null;
    incrementMs: number;
  };
}

const isNumberOrNull = (value: unknown): value is number | null =>
  value === null || (typeof value === 'number' && Number.isFinite(value) && value >= 0);

function checkClock(value: unknown): KeptClock | null {
  if (!isObject(value) || !isObject(value.settings) || !isObject(value.state)) return null;
  const { minutes, incrementSeconds } = value.settings;
  const { remaining, turns, expired, incrementMs } = value.state;
  return typeof minutes === 'number' &&
    typeof incrementSeconds === 'number' &&
    Array.isArray(remaining) &&
    remaining.length === 2 &&
    remaining.every(isNumberOrNull) &&
    Array.isArray(turns) &&
    turns.every(isNumberOrNull) &&
    isNumberOrNull(expired) &&
    typeof incrementMs === 'number'
    ? (value as unknown as KeptClock)
    : null;
}

export const keptClocks = keptStore<KeptClock>('clock', checkClock);

// ---- the games in progress, for the home page and the Play page ----

/** A game in progress as it is announced: who plays whom, and the move being played. */
export interface Running {
  gameId: string;
  names: [string, string];
  move: number;
}

export const runningNotes = keptStore<Running>('running', (value) =>
  isObject(value) &&
  typeof value.gameId === 'string' &&
  isStrings(value.names) &&
  value.names.length === 2 &&
  typeof value.move === 'number'
    ? (value as unknown as Running)
    : null,
);

// ---- the finished games that are in the history ----

/** The sessions whose finished game went to the history: a reload does not save it again. */
export const savedNotes = keptStore<true>('saved', (value) => (value === true ? value : null));

/** The last touched game in progress of a game, or null. */
export function runningGame(gameId: string): Kept<Running> | null {
  return runningNotes.all().find((entry) => entry.state.gameId === gameId) ?? null;
}

/** Everything the page keeps beside a session that is gone or replaced. */
export function forgetSession(sessionId: string): void {
  runningNotes.remove(sessionId);
  keptClocks.remove(sessionId);
  drafts.remove(sessionId);
  savedNotes.remove(sessionId);
}
