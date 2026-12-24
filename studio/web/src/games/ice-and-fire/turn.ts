/* The turn editor's pure parts for A Code of Ice and Fire: the list of commands a human builds
   for one turn, the words for each, the choices the picker offers, and the sequencing of preview
   requests. They hold no rules: whether a command is accepted is the preview's verdict
   (`POST /api/sessions/{id}/preview`). The costs shown before a click are the ones of
   games/ice-and-fire/RULES.md ("TRAIN", "BUILD", "Upkeep"). */

import { SIZE, doomNote, isDoomed, type IceAndFireFrame, type Level, type Point } from './view';

/** What the preview says of one command: the referee's own verdict. */
export interface Verdict {
  text: string;
  ok: boolean;
  reason?: string;
}

/** The preview route's answer: the position after the commands, and one verdict per command. */
export interface PreviewReply {
  frame: unknown;
  commands: Verdict[];
}

/** One action of the turn: a command text, and a number that tells it from the others. */
export interface Entry {
  key: number;
  text: string;
}

/** The turn's list, with the next key to give. */
export interface TurnList {
  entries: Entry[];
  next: number;
}

export const emptyList = (): TurnList => ({ entries: [], next: 1 });

/* Costs of RULES.md: training costs 10, 20 and 30 gold for levels 1 to 3, with upkeep 1, 4 and 20
   a turn per unit on an active cell; a mine or a tower costs 15 gold. */
export const TRAIN_COST: Record<Level, number> = { 1: 10, 2: 20, 3: 30 };
export const UPKEEP: Record<Level, number> = { 1: 1, 2: 4, 3: 20 };
export const BUILD_COST = 15;

export type ListAction =
  | { type: 'add'; text: string }
  | { type: 'delete'; key: number }
  | { type: 'undo' }
  | { type: 'clear' };

/** The list after an action: add at the end, delete one, undo the last, clear. */
export function listReducer(list: TurnList, action: ListAction): TurnList {
  switch (action.type) {
    case 'add':
      return {
        entries: [...list.entries, { key: list.next, text: action.text }],
        next: list.next + 1,
      };
    case 'delete':
      return { ...list, entries: list.entries.filter((entry) => entry.key !== action.key) };
    case 'undo':
      return { ...list, entries: list.entries.slice(0, -1) };
    case 'clear':
      return { ...list, entries: [] };
  }
}

export const moveCommand = (id: number, [x, y]: Point): string => `MOVE ${id} ${x} ${y}`;
export const trainCommand = (level: Level, [x, y]: Point): string => `TRAIN ${level} ${x} ${y}`;
export type BuildKind = 'mine' | 'tower';
export const buildCommand = (kind: BuildKind, [x, y]: Point): string =>
  `BUILD ${kind.toUpperCase()} ${x} ${y}`;

/** The whole list as the answer line the preview takes. */
export const answerOf = (entries: readonly Entry[]): string =>
  entries.map((entry) => entry.text).join(';');

/** The verdict of the entry at `index`, when the preview answered for exactly this list. */
export function verdictAt(
  entries: readonly Entry[],
  reply: PreviewReply | null,
  index: number,
): Verdict | null {
  if (reply === null || reply.commands.length !== entries.length) return null;
  return reply.commands[index] ?? null;
}

/** The commands the preview accepted, joined: what End turn sends. Null while the preview does not match the list. */
export function acceptedAnswer(
  entries: readonly Entry[],
  reply: PreviewReply | null,
): { answer: string; left: number } | null {
  if (entries.length === 0) return { answer: '', left: 0 };
  if (reply === null || reply.commands.length !== entries.length) return null;
  const kept = entries.filter((_, index) => reply.commands[index]?.ok === true);
  return { answer: answerOf(kept), left: entries.length - kept.length };
}

/** The command's plain-language label: "Unit 3 → (4, 5)", "Train level 2 at (0, 1)", "Mine at (3, 3)". */
export function labelOf(text: string): string {
  const parts = text.trim().split(/\s+/);
  const [word, a, b, c] = parts;
  if (word === 'MOVE' && parts.length === 4) return `Unit ${a} → (${b}, ${c})`;
  if (word === 'TRAIN' && parts.length === 4) return `Train level ${a} at (${b}, ${c})`;
  if (word === 'BUILD' && parts.length === 4) {
    return `${a === 'MINE' ? 'Mine' : a === 'TOWER' ? 'Tower' : 'Build'} at (${b}, ${c})`;
  }
  return text.trim();
}

/**
 * A turn's answer line for the move list: one short line per action, "Unit 3 → (4, 5)", "Level 1 at
 * (0, 1)", "Mine at (3, 3)". `WAIT` and `MSG` do nothing (RULES.md, "Commands"), so a turn of only
 * those is "No action"; a part that cannot be read is shown as it is.
 */
export function listLines(answer: string): string[] {
  const lines: string[] = [];
  for (const part of answer.split(';')) {
    const text = part.trim();
    if (text === '' || text === 'WAIT' || text.startsWith('MSG ')) continue;
    const train = /^TRAIN ([123]) (\d+) (\d+)$/.exec(text);
    if (train !== null) lines.push(`Level ${train[1]} at (${train[2]}, ${train[3]})`);
    else if (/^(MOVE \d+|BUILD (MINE|TOWER)) \d+ \d+$/.test(text)) lines.push(labelOf(text));
    else lines.push(text);
  }
  return lines.length === 0 ? ['No action'] : lines;
}

/** The piece an action is about, without its side (`unit-1` to `unit-3`, `mine`, `tower`): a move's is the unit's own, looked up in the turn's starting frame. */
export function pieceOf(text: string, start: IceAndFireFrame): string | null {
  const [word, a] = text.trim().split(/\s+/);
  if (word === 'TRAIN') return a === '1' || a === '2' || a === '3' ? `unit-${a}` : null;
  if (word === 'BUILD') return a === 'MINE' ? 'mine' : a === 'TOWER' ? 'tower' : null;
  const unit = word === 'MOVE' ? start.units.find((u) => u.id === Number(a)) : undefined;
  return unit === undefined ? null : `unit-${unit.level}`;
}

/** An action's cell in a few characters, for a chip that already shows its piece: "4,5", or "→ 4,5" for a move, the arrow being the step's direction. */
export function shortLabelOf(text: string, start: IceAndFireFrame): string {
  const cell = targetOf(text);
  if (cell === null) return text.trim();
  const [x, y] = cell;
  const [word, id] = text.trim().split(/\s+/);
  if (word !== 'MOVE') return `${x},${y}`;
  const unit = start.units.find((u) => u.id === Number(id));
  const down = unit !== undefined && unit.x === x;
  const arrow =
    down && y > unit.y
      ? '↓'
      : down && y < unit.y
        ? '↑'
        : unit !== undefined && x < unit.x
          ? '←'
          : '→';
  return `${arrow} ${x},${y}`;
}

/** The cell a command acts on (a move's target), or null for one that has none. */
export function targetOf(text: string): Point | null {
  const parts = text.trim().split(/\s+/);
  const [word] = parts;
  if (parts.length !== 4 || (word !== 'MOVE' && word !== 'TRAIN' && word !== 'BUILD')) return null;
  const [x, y] = parts.slice(2).map(Number);
  return x === undefined || y === undefined || !Number.isInteger(x) || !Number.isInteger(y)
    ? null
    : [x, y];
}

/** What the picker offers on a cell. */
export interface PickerOption {
  /** The command that clicking it adds. */
  command: string;
  /** The button's text. */
  label: string;
  /** The cost and upkeep line. */
  detail: string;
  cost: number;
  disabled: boolean;
  /** The key that picks it while the picker is open. */
  key: string | null;
  /** The piece it adds, without its side: `unit-1` to `unit-3`, `mine` or `tower`. */
  piece: string;
}

/** The three training choices, disabled when `gold` (the previewed gold) is short. */
export function trainOptions(at: Point, gold: number): PickerOption[] {
  return ([1, 2, 3] as const).map((level) => ({
    command: trainCommand(level, at),
    label: `Level ${level}`,
    detail: `${TRAIN_COST[level]} gold, upkeep ${UPKEEP[level]}`,
    cost: TRAIN_COST[level],
    disabled: gold < TRAIN_COST[level],
    key: String(level),
    piece: `unit-${level}`,
  }));
}

/** Build mine on a mine spot, build tower elsewhere, disabled when the gold is short. */
export function buildOption(at: Point, mineSpot: boolean, gold: number): PickerOption {
  const kind: BuildKind = mineSpot ? 'mine' : 'tower';
  return {
    command: buildCommand(kind, at),
    label: mineSpot ? 'Build mine' : 'Build tower',
    detail: `${BUILD_COST} gold`,
    cost: BUILD_COST,
    disabled: gold < BUILD_COST,
    key: null,
    piece: kind,
  };
}

/** The picker of a cell, or null when no action applies there. */
export interface Picker {
  at: Point;
  options: PickerOption[];
}

/**
 * The picker for a click on `at` with no unit selected, from the position the preview shows: a
 * void cell and a cell with a building of the player's own have none; an own empty cell offers
 * the build (then the training); any other cell offers the training. `gold` is the previewed gold.
 */
export function pickerFor(
  frame: IceAndFireFrame,
  seat: 0 | 1,
  at: Point,
  gold: number,
): Picker | null {
  const [x, y] = at;
  if (frame.void[y]?.[x] !== false) return null;
  const owner = frame.owner[y]?.[x] ?? null;
  if (owner !== seat) return { at, options: trainOptions(at, gold) };
  const holdsBuilding = frame.buildings.some((b) => b.x === x && b.y === y);
  const holdsUnit = frame.units.some((u) => u.x === x && u.y === y);
  if (holdsBuilding || holdsUnit) return null;
  const spot = frame.mine_spots.some(([sx, sy]) => sx === x && sy === y);
  return { at, options: [buildOption(at, spot, gold), ...trainOptions(at, gold)] };
}

/**
 * The units of `seat` that can still move this turn: those of the turn's starting frame (one
 * trained this turn is not) that no accepted MOVE of the list names.
 */
export function movableUnits(
  start: IceAndFireFrame,
  seat: 0 | 1,
  entries: readonly Entry[],
  reply: PreviewReply | null,
): Set<number> {
  const moved = new Set<number>();
  entries.forEach((entry, index) => {
    const parts = entry.text.split(' ');
    if (parts[0] !== 'MOVE') return;
    // Without a verdict yet the command counts as done: the unit is not offered twice.
    const verdict = verdictAt(entries, reply, index);
    if (verdict === null || verdict.ok) moved.add(Number(parts[1]));
  });
  return new Set(start.units.filter((u) => u.owner === seat && !moved.has(u.id)).map((u) => u.id));
}

/** The cells whose owner differs between two frames: the land the turn's commands took or lost. */
export function changedCells(before: IceAndFireFrame, after: IceAndFireFrame): Point[] {
  const cells: Point[] = [];
  for (let y = 0; y < SIZE; y++) {
    for (let x = 0; x < SIZE; x++) {
      if ((before.owner[y]?.[x] ?? null) !== (after.owner[y]?.[x] ?? null)) cells.push([x, y]);
    }
  }
  return cells;
}

/** The start of the referee's reason when a unit may not enter a cell. */
const CANNOT_ENTER = 'the cell cannot be entered';

/**
 * The reason a refused command is shown with. When a unit could not enter a cell because of a unit
 * on a cut-off cell, it says so: such a unit looks beaten but stays until its owner's next turn.
 * `frame` is the position the preview drew; a MOVE is explained only when its target is next to
 * the unit, since a farther target is reached through another cell. That position comes after
 * all the accepted commands, not at the refused one: a later command of the list can move or cut
 * off a unit, and then the note is missing or, rarely, wrong; the referee's own reason is always
 * shown first.
 */
export function explainReason(
  frame: IceAndFireFrame | null,
  text: string,
  reason: string | undefined,
): string {
  const said = reason ?? 'refused';
  if (frame === null || !said.startsWith(CANNOT_ENTER)) return said;
  const cell = targetOf(text);
  if (cell === null) return said;
  const [x, y] = cell;
  const parts = text.trim().split(/\s+/);
  if (parts[0] === 'MOVE') {
    const mover = frame.units.find((u) => u.id === Number(parts[1]));
    if (mover === undefined || Math.abs(mover.x - x) + Math.abs(mover.y - y) !== 1) return said;
  }
  const blocker = frame.units.find((u) => u.x === x && u.y === y);
  if (blocker === undefined || !isDoomed(frame, blocker)) return said;
  return `${said}. Unit ${blocker.id} (level ${blocker.level}) is still there: ${doomNote(blocker)}`;
}

/** The reasons of the rejected commands, by the cell they aim at (the last one wins). */
export function reasonsByCell(
  entries: readonly Entry[],
  reply: PreviewReply | null,
  frame: IceAndFireFrame | null = null,
): Map<string, string> {
  const reasons = new Map<string, string>();
  entries.forEach((entry, index) => {
    const verdict = verdictAt(entries, reply, index);
    const cell = targetOf(entry.text);
    if (verdict !== null && !verdict.ok && cell !== null) {
      reasons.set(`${cell[0]},${cell[1]}`, explainReason(frame, entry.text, verdict.reason));
    }
  });
  return reasons;
}

/**
 * Runs one request at a time and keeps only the newest answer. `ask(answer)` starts a request, or
 * remembers the answer to ask once the one in flight settles; a request whose answer is no longer
 * the newest asked is dropped, not delivered.
 */
export function createSequencer<T>(
  send: (answer: string) => Promise<T>,
  deliver: (answer: string, result: { value: T } | { error: unknown }) => void,
): { ask: (answer: string) => void; cancel: () => void } {
  let running = false;
  let queued: string | null = null;
  let epoch = 0;
  const run = async (answer: string, mine: number): Promise<void> => {
    running = true;
    let result: { value: T } | { error: unknown };
    try {
      result = { value: await send(answer) };
    } catch (error) {
      result = { error };
    }
    running = false;
    if (queued !== null) {
      const next = queued;
      queued = null;
      await run(next, epoch);
      return;
    }
    if (mine === epoch) deliver(answer, result);
  };
  return {
    ask(answer) {
      if (running) {
        queued = answer;
        return;
      }
      void run(answer, epoch);
    },
    cancel() {
      epoch += 1;
      queued = null;
    },
  };
}

/** Reads the preview route's answer, or null when it has not the shape. */
export function asPreviewReply(value: unknown): PreviewReply | null {
  if (typeof value !== 'object' || value === null) return null;
  const { frame, commands } = value as { frame?: unknown; commands?: unknown };
  if (!Array.isArray(commands)) return null;
  const verdicts: Verdict[] = [];
  for (const command of commands as unknown[]) {
    if (typeof command !== 'object' || command === null) return null;
    const { text, ok, reason } = command as { text?: unknown; ok?: unknown; reason?: unknown };
    if (typeof text !== 'string' || typeof ok !== 'boolean') return null;
    verdicts.push(typeof reason === 'string' ? { text, ok, reason } : { text, ok });
  }
  return { frame, commands: verdicts };
}

/** What a cell holds, in words, for the cursor's announcement and the hover. */
export function describeCell(
  frame: IceAndFireFrame,
  [x, y]: Point,
  seat: 0 | 1,
  movable: ReadonlySet<number>,
  reasons: ReadonlyMap<string, string>,
): string {
  const parts = [`Cell ${x}, ${y}`];
  if (frame.void[y]?.[x] !== false) {
    parts.push('void');
  } else {
    const owner = frame.owner[y]?.[x] ?? null;
    parts.push(owner === null ? 'neutral' : owner === seat ? 'yours' : "the opponent's");
    const building = frame.buildings.find((b) => b.x === x && b.y === y);
    if (building !== undefined) parts.push(building.kind === 'hq' ? 'HQ' : building.kind);
    const unit = frame.units.find((u) => u.x === x && u.y === y);
    if (unit !== undefined) {
      parts.push(`unit ${unit.id} level ${unit.level}${movable.has(unit.id) ? ', can move' : ''}`);
      if (isDoomed(frame, unit)) parts.push(doomNote(unit));
    }
    if (frame.mine_spots.some(([sx, sy]) => sx === x && sy === y)) parts.push('mine spot');
  }
  const reason = reasons.get(`${x},${y}`);
  if (reason !== undefined) parts.push(`refused: ${reason}`);
  return parts.join(', ');
}
