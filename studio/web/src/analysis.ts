/* What the analysis board needs, as pure functions: the one model a saved game, an arena game, a
   file and a game played here are turned into, and the timing and the stepping of the playback. */

import type { Answer, GameRecord, RecordPlayer, RecordView, SessionResult } from './api';
import { exportFileName } from './play';
import type { AnalysisKind } from './route';

/** One player of the game on the analysis board. */
export interface AnalysisPlayer {
  name: string;
  kind: 'human' | 'bot';
  /** How a bot played, when it is known (iterations, time factor). */
  settings: string | null;
}

/** A player with how they played, when it is known. */
export function playerLine(player: AnalysisPlayer): string {
  return player.settings === null ? player.name : `${player.name}, ${player.settings}`;
}

/** Why a game ended, `detail`, with a word of its last answer when the board cannot show it. */
export function endOf(model: AnalysisModel, detail: string): string {
  return model.hiddenTurns > 0 ? `${detail}, not shown` : detail;
}

/** A game on the analysis board, whatever it came from. */
export interface AnalysisModel {
  kind: AnalysisKind;
  /** The saved game's id, the arena game's id, the id of the loaded file, or the session's id. */
  id: string;
  game: string;
  players: [AnalysisPlayer, AnalysisPlayer];
  /** The turns the board can show, openings included. */
  turns: Answer[][];
  /** The turns of the record that do not replay (a last invalid answer) and are not listed. */
  hiddenTurns: number;
  /** The board's frames: frame 0 is the position after the opening. */
  frames: unknown[];
  openingTurns: number;
  result: SessionResult;
  /** Its exact digits when the number is beyond 2^53 (see `parseKeepingSeeds`). */
  seed: number | string;
  /** Where the game comes from, as the info card says it. */
  source: string;
  /** Seconds since the Unix epoch. */
  unixTime: number;
  /** Whether the game is in the history already. */
  saved: boolean;
}

function recordPlayer(player: RecordPlayer): AnalysisPlayer {
  let settings: string | null = null;
  if (player.kind === 'bot') {
    if (player.fixed_iters !== null) {
      settings = `${player.fixed_iters} iterations`;
    } else if (player.time_scale !== 1) {
      settings = `time × ${player.time_scale}`;
    }
  }
  return { name: player.name, kind: player.kind, settings };
}

/** Where a record came from. */
export type RecordOrigin =
  | { kind: 'saved'; id: string }
  | { kind: 'file'; id: string; name: string }
  | { kind: 'arena'; id: string }
  | { kind: 'session'; id: string };

function sourceText(origin: RecordOrigin, record: GameRecord): string {
  if (origin.kind === 'file') return origin.name;
  if (origin.kind === 'session') return 'Played here';
  return `${origin.kind === 'arena' ? 'Arena game' : 'Saved'} (${record.source})`;
}

/** The model of a record with its frames: a saved game, a game played here, or a file shown before it is saved. */
export function analysisOfRecord(view: RecordView, origin: RecordOrigin): AnalysisModel {
  const record: GameRecord = view.record;
  const shown = Math.min(view.shown_turns, record.turns.length);
  return {
    kind: origin.kind,
    id: origin.id,
    game: record.game,
    players: [recordPlayer(record.players[0]), recordPlayer(record.players[1])],
    turns: record.turns.slice(0, shown),
    hiddenTurns: record.turns.length - shown,
    frames: view.frames,
    openingTurns: view.opening_turns,
    result: { winner: record.winner, end: record.end },
    seed: record.seed,
    source: sourceText(origin, record),
    unixTime: record.unix_time,
    saved: origin.kind === 'saved',
  };
}

/** The last frame index of a model, or -1 without frames. */
export function lastFrame(model: AnalysisModel): number {
  return model.frames.length - 1;
}

/** How long the whole game lasts at 1×, in milliseconds. */
export const GAME_PLAYBACK_MS = 120_000;

/** The least time between two positions at 1×: a game of many actions takes longer than the above. */
export const MIN_STEP_MS = 400;

/** The playback speeds, as the speed buttons offer them. */
export const SPEEDS = [0.25, 0.5, 1, 2, 4] as const;
export const DEFAULT_SPEED = 1;

/** `0.25×`, `1×`. */
export function speedLabel(speed: number): string {
  return `${speed}×`;
}

/** The next speed of the list, the first one after the last. */
export function speedAfter(speed: number): number {
  return SPEEDS[SPEEDS.findIndex((value) => value === speed) + 1] ?? SPEEDS[0];
}

/**
 * The time between two positions, in milliseconds: the whole game lasts 120 s at 1×, so the
 * interval is that over the number of steps, but never less than `MIN_STEP_MS`, and shorter at a
 * higher speed. Null for a game with no step to play.
 */
export function playbackInterval(positionCount: number, speed: number): number | null {
  if (positionCount < 2 || !(speed > 0)) return null;
  return Math.max(MIN_STEP_MS, GAME_PLAYBACK_MS / (positionCount - 1)) / speed;
}

/** How much the wanted delay may differ from the one in use before the timer is restarted. */
const RETIME_RATIO = 0.25;

/**
 * The delay to keep between two frames. The one in use stays unless the wanted one differs from it
 * by more than a quarter: a game still being played adds a frame every few moments, and each one
 * must not restart the timer.
 */
export function retime(current: number | null, wanted: number | null): number | null {
  if (current === null || wanted === null) return wanted;
  return Math.abs(wanted - current) / current > RETIME_RATIO ? wanted : current;
}

export interface PlaybackState {
  /** The frame on the board. */
  cursor: number;
  playing: boolean;
  speed: number;
}

export type PlaybackAction =
  | { type: 'goto'; frame: number; last: number }
  | { type: 'tick'; last: number }
  | { type: 'toggle'; last: number }
  | { type: 'speed'; speed: number };

export const PLAYBACK_START: PlaybackState = { cursor: 0, playing: false, speed: DEFAULT_SPEED };

function clamp(frame: number, last: number): number {
  return Math.max(0, Math.min(frame, Math.max(last, 0)));
}

/**
 * The playback's state machine. A step moves the cursor and keeps playing; reaching the last frame
 * stops. A change of speed while playing keeps playing. Play at the end starts again from the
 * first frame. A jump by the user keeps playing, unless it lands on the last frame.
 */
export function playbackReducer(state: PlaybackState, action: PlaybackAction): PlaybackState {
  switch (action.type) {
    case 'goto': {
      const cursor = clamp(action.frame, action.last);
      return { ...state, cursor, playing: state.playing && cursor < action.last };
    }
    case 'tick': {
      if (!state.playing) return state;
      const cursor = clamp(state.cursor + 1, action.last);
      return { ...state, cursor, playing: cursor < action.last };
    }
    case 'toggle': {
      if (state.playing) return { ...state, playing: false };
      if (action.last < 1) return state;
      const cursor = state.cursor >= action.last ? 0 : state.cursor;
      return { ...state, cursor, playing: true };
    }
    case 'speed':
      return { ...state, speed: action.speed };
  }
}

/** What a playback holds: its state, and the game it was started for (null before any). */
export interface HeldPlayback {
  key: string | null;
  state: PlaybackState;
}

export const NO_PLAYBACK: HeldPlayback = { key: null, state: PLAYBACK_START };

/**
 * The playback to use for the game `key`: the one held when it is for that game, else a new one,
 * stopped at normal speed on frame `start`. A game going on has no key until it is over; then its
 * playback starts on the frame that was on the board.
 */
export function playbackFor(held: HeldPlayback, key: string | null, start: number): HeldPlayback {
  if (held.key === key) return held;
  return { key, state: { ...PLAYBACK_START, cursor: Math.max(0, start) } };
}

/** The cursor to draw: the state's, kept within the frames there are. */
export function shownCursor(state: PlaybackState, last: number): number {
  return clamp(state.cursor, last);
}

/** What a key does with a game that is over or on the analysis board: a frame to go to, `'toggle'` for Space, or undefined. */
export function analysisKey(
  key: string,
  cursor: number,
  last: number,
): number | 'toggle' | undefined {
  if (key === ' ') return 'toggle';
  switch (key) {
    case 'ArrowLeft':
      return clamp(cursor - 1, last);
    case 'ArrowRight':
      return clamp(cursor + 1, last);
    case 'Home':
      return 0;
    case 'End':
      return clamp(last, last);
    default:
      return undefined;
  }
}

function two(n: number): string {
  return String(n).padStart(2, '0');
}

/** `2026-10-10 14:05`, in the computer's local time. */
export function formatDate(unixSeconds: number): string {
  const date = new Date(unixSeconds * 1000);
  return `${date.getFullYear()}-${two(date.getMonth() + 1)}-${two(date.getDate())} ${two(date.getHours())}:${two(date.getMinutes())}`;
}

/**
 * The name a record is exported under: `uttt-1-ab…` for a saved or an arena game, the name the
 * Play tab uses (`now` dates it) for a game played here, else the file's own.
 */
export function exportName(model: AnalysisModel, now: Date = new Date()): string {
  if (model.kind === 'saved' || model.kind === 'arena') return `${model.id}.json`;
  if (model.kind === 'session') return exportFileName(model.game, model.seed, now);
  return model.source.toLowerCase().endsWith('.json') ? model.source : `${model.source}.json`;
}
