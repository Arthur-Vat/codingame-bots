/* What the history page needs, as pure functions: the filters and their query, how a saved game
   is written in the table, and loading files into the history. */

import type { GameSummary, HistoryEntry } from './api';

/** The result filter's values are the server's own, or '' for any. */
export type ResultFilter = '' | 'x' | 'o' | 'draw' | 'unfinished' | 'fault';
export type SourceFilter = '' | 'studio' | 'arena';

/** The options of the result select, with the text shown. */
export const RESULT_OPTIONS: readonly { value: ResultFilter; label: string }[] = [
  { value: '', label: 'Any result' },
  { value: 'x', label: 'X wins' },
  { value: 'o', label: 'O wins' },
  { value: 'draw', label: 'Draw' },
  { value: 'unfinished', label: 'Unfinished' },
  { value: 'fault', label: 'Faults' },
];

/** The result options with a game's own seat names in place of X and O. */
export function resultOptionsFor(names: readonly [string, string]): typeof RESULT_OPTIONS {
  return RESULT_OPTIONS.map((option) =>
    option.value === 'x'
      ? { ...option, label: `${names[0]} wins` }
      : option.value === 'o'
        ? { ...option, label: `${names[1]} wins` }
        : option,
  );
}

export const SOURCE_OPTIONS: readonly { value: SourceFilter; label: string }[] = [
  { value: '', label: 'All games' },
  { value: 'studio', label: 'Played in the studio' },
  { value: 'arena', label: 'Arena samples' },
];

export interface HistoryFilters {
  /** A release name, or '' for all. */
  release: string;
  result: ResultFilter;
  source: SourceFilter;
  /** `YYYY-MM-DD`, or ''. */
  from: string;
  to: string;
}

export const NO_FILTERS: HistoryFilters = {
  release: '',
  result: '',
  source: '',
  from: '',
  to: '',
};

/** The filters as query parameters, the game's aside. */
function filterParams(filters: HistoryFilters): URLSearchParams {
  const params = new URLSearchParams();
  if (filters.release !== '') params.set('release', filters.release);
  if (filters.result !== '') params.set('result', filters.result);
  if (filters.source !== '') params.set('source', filters.source);
  if (filters.from !== '') params.set('from', filters.from);
  if (filters.to !== '') params.set('to', filters.to);
  return params;
}

/**
 * The query of `GET /api/history` (and of `POST /api/filter`) for the filters of one game's
 * history: always `game=<id>` first, then the filters that are set. Starts with `?`.
 */
export function historyQuery(filters: HistoryFilters, game: string): string {
  const params = new URLSearchParams({ game });
  for (const [key, value] of filterParams(filters)) params.set(key, value);
  return `?${params.toString()}`;
}

/** Whether any filter is set (the game is not a filter the visitor chose). */
export function filtersActive(filters: HistoryFilters): boolean {
  return filterParams(filters).size > 0;
}

/** The release names of one game, then its baseline bots, each once, in the order the server gave them. */
export function releaseOptions(games: readonly GameSummary[] | null, gameId: string): string[] {
  const names: string[] = [];
  for (const game of games ?? []) {
    if (game.id !== gameId) continue;
    for (const release of [...game.releases, ...game.baselines]) {
      if (!names.includes(release)) names.push(release);
    }
  }
  return names;
}

/** The result as the table writes it: 1–0, 0–1, ½–½, or — for a game that was not finished. */
export function resultSymbol(entry: Pick<HistoryEntry, 'winner' | 'end'>): string {
  if (entry.end === 'aborted') return '—';
  if (entry.winner === 0) return '1–0';
  if (entry.winner === 1) return '0–1';
  return '½–½';
}

/** The tag of a game that ended by a fault of a bot, or null. */
export function faultTag(entry: Pick<HistoryEntry, 'end'>): string | null {
  return entry.end === 'timeout' || entry.end === 'crash' || entry.end === 'invalid'
    ? entry.end
    : null;
}

/** The source as a short tag: `studio`, `arena`, or the text itself. */
export function sourceTag(source: string): string {
  return source.startsWith('arena') ? 'arena' : source;
}

/** What the table says when it has no row. */
export function emptyText(filtered: boolean, board = 'Analysis board'): string {
  return filtered
    ? 'No saved game matches these filters.'
    : `No saved games yet. Save one from the ${board.toLowerCase()}, or load game files.`;
}

/** What the table says in the arena games when it has no row. */
export function arenaEmptyText(filtered: boolean): string {
  return filtered ? emptyText(true) : 'No arena games published yet.';
}

/** The note under the switch of the arena games. */
export const ARENA_NOTE = 'Bot games played on GitHub (SPRT and league samples).';

/** What is said of the rows of the published index that were left out, or null. */
export function droppedText(dropped: number): string | null {
  if (dropped <= 0) return null;
  return `${dropped} ${dropped === 1 ? 'entry' : 'entries'} of the published index ${dropped === 1 ? 'is' : 'are'} not valid and not listed.`;
}

/** A file to load: its name and its text, or null when it could not be read. */
export interface ImportInput {
  name: string;
  text: string | null;
}

export interface ImportRefusal {
  name: string;
  reason: string;
}

export interface ImportSummary {
  imported: number;
  duplicates: number;
  refused: ImportRefusal[];
  /** The files taken, by the game their record names (untrusted text). */
  games: Record<string, { imported: number; duplicates: number }>;
}

/** What to say of the games of one game loaded from files. */
export interface ImportNote {
  gameId: string;
  text: string;
}

/**
 * The notes of a load that touched another game than `current`: "Imported 1 game of A Code of Ice
 * and Fire", one per game. Empty when every file taken is of the current game. A name that is no
 * game the app has is left out.
 */
export function otherGameNotes(
  summary: ImportSummary,
  current: string,
  games: readonly { id: string; name: string }[],
): ImportNote[] {
  const known = games.filter((game) => Object.hasOwn(summary.games, game.id));
  if (known.every((game) => game.id === current)) return [];
  return known.map((game) => {
    const { imported, duplicates } = summary.games[game.id]!;
    const count = (n: number) => `${n} ${n === 1 ? 'game' : 'games'} of ${game.name}`;
    const parts: string[] = [];
    if (imported > 0) parts.push(`Imported ${count(imported)}`);
    if (duplicates > 0) parts.push(`${count(duplicates)} already there`);
    return { gameId: game.id, text: parts.join(', ') };
  });
}

/**
 * The JSON of a file's text, which must be an object; the server checks that it is a game record.
 * `reason` says why a file is refused here. The parsed `record` is for reading a field (the game's
 * name); what is kept, shown or sent is `text`, the file's own: a number beyond 2^53 (a seed) is
 * rounded in `record`.
 */
export function parseRecordText(
  text: string | null,
): { record: object; text: string } | { reason: string } {
  if (text === null) return { reason: 'the file cannot be read' };
  let record: unknown;
  try {
    record = JSON.parse(text);
  } catch {
    return { reason: 'not a JSON file' };
  }
  if (typeof record !== 'object' || record === null || Array.isArray(record)) {
    return { reason: 'not a game record (the JSON is not an object)' };
  }
  return { record, text };
}

/**
 * Loads files into the history, one after the other. A file that is not JSON, or not an object,
 * is refused here; the rest goes to `save` as the file's own text, and a failure of `save` is the
 * file's refusal, with the server's reason.
 */
export async function importFiles(
  inputs: readonly ImportInput[],
  save: (recordText: string) => Promise<{ id: string; duplicate: boolean }>,
): Promise<ImportSummary> {
  const summary: ImportSummary = {
    imported: 0,
    duplicates: 0,
    refused: [],
    games: Object.create(null) as ImportSummary['games'],
  };
  for (const { name, text } of inputs) {
    const parsed = parseRecordText(text);
    if ('reason' in parsed) {
      summary.refused.push({ name, reason: parsed.reason });
      continue;
    }
    try {
      // The text that was checked, unchanged: parsing and writing it again would round a seed
      // beyond 2^53.
      const { duplicate } = await save(parsed.text);
      if (duplicate) summary.duplicates += 1;
      else summary.imported += 1;
      const named = (parsed.record as { game?: unknown }).game;
      if (typeof named === 'string') {
        const count = (summary.games[named] ??= { imported: 0, duplicates: 0 });
        if (duplicate) count.duplicates += 1;
        else count.imported += 1;
      }
    } catch (failure) {
      summary.refused.push({
        name,
        reason: failure instanceof Error ? failure.message : String(failure),
      });
    }
  }
  return summary;
}

/** `Imported 1, 1 already there, 1 refused`. */
export function summaryText(summary: ImportSummary): string {
  return `Imported ${summary.imported}, ${summary.duplicates} already there, ${summary.refused.length} refused`;
}
