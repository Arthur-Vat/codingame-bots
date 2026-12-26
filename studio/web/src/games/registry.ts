import { createElement, type ComponentType, type ReactNode } from 'react';
import IceAndFireBoard from './ice-and-fire/Board';
import { uncheckedTurnPositions } from './ice-and-fire/steps';
import { listLines as iceAndFireLines } from './ice-and-fire/turn';
import { FreeTurn, TurnPanel, useEditProps } from './ice-and-fire/Editor';
import {
  asIceAndFireFrame,
  emptyFrame as iceAndFireEmptyFrame,
  resultDetail as iceAndFireResultDetail,
} from './ice-and-fire/view';
import { DEFAULT_SEAT_NAMES, type SeatNames } from '../sessionView';
import { BoardThumb } from '../BoardThumb';
import { SeatCard as IceAndFireCard } from './ice-and-fire/Card';
import { IceAndFireThumb } from './ice-and-fire/Thumb';
import {
  SeatAvatar as IceAndFireAvatar,
  SeatStats as IceAndFireStats,
  turnCounter as iceAndFireTurn,
} from './ice-and-fire/Stats';
import UtttBoard from './uttt/Board';
export { themes, themesFor, type GameThemes, type ThemeChoice } from './themeChoices';
import {
  asUtttFrame,
  cellKey as utttCellKey,
  emptyFrame as utttEmptyFrame,
  resultDetail as utttResultDetail,
} from './uttt/view';

/* A game's renderer lives in `games/<game>/` and is listed here by the game's id (its folder
   name). The shell looks a game up with `renderers[id]`; a new game plugs in by adding one entry. */

/**
 * A map keyed by a game's id. A game id comes from the address or from a loaded file, so it may be
 * a name every object inherits (`constructor`, `__proto__`): the map has no prototype, and only
 * its own entries are found.
 */
function byId<T>(entries: Record<string, T>): Record<string, T> {
  return Object.assign(Object.create(null) as Record<string, T>, entries);
}

/** What the shell gives any renderer. `frame` is the adapter's JSON, which only the game reads. */
export interface RendererProps {
  frame: unknown;
  /** When true, the cells a player may play are clickable. */
  interactive: boolean;
  /**
   * A player chose an action. It is the game's own JSON, the `action` of one entry of the
   * session's `human_moves`; the shell matches it and sends the index.
   */
  onAction?: (action: unknown) => void;
  showCoordinates: boolean;
  /** Key "row,col" to share 0..1 of the search, drawn on legal cells only. */
  heat?: Map<string, number> | null;
  /** A move to outline, for the one hovered in a list of top moves. */
  highlight?: [number, number] | null;
  /** The evaluation bar, for a game in `chances` to draw against the right edge of its cells. */
  edge?: ReactNode;
}

function Uttt({ frame, onAction, ...rest }: RendererProps) {
  const checked = asUtttFrame(frame);
  return checked
    ? createElement(UtttBoard, {
        frame: checked,
        onCell: onAction ? (row: number, col: number) => onAction({ row, col }) : undefined,
        ...rest,
      })
    : null;
}

/** The board shows the position; on a human's turn it takes the turn editor's input (`freeTurns`). */
function IceAndFire({ frame, interactive, ...rest }: RendererProps) {
  const editing = useEditProps();
  const checked = asIceAndFireFrame(frame);
  if (interactive && editing !== null) {
    return createElement(IceAndFireBoard, {
      ...rest,
      frame: editing.frame,
      edit: editing.edit,
      interactive,
    });
  }
  return checked ? createElement(IceAndFireBoard, { frame: checked, interactive, ...rest }) : null;
}

/**
 * A game whose human turns are free answer lines (`free_turns`) has a turn editor: `Provider`
 * wraps the page and holds the turn, the board takes its input through the renderer, and `Panel`
 * is the turn panel beside the board.
 */
export const freeTurns = byId({
  'ice-and-fire': { Provider: FreeTurn, Panel: TurnPanel },
});

export const renderers: Record<string, ComponentType<RendererProps>> = byId({
  uttt: Uttt,
  'ice-and-fire': IceAndFire,
});

/**
 * The first seat's chance of winning in a position, from 0 to 1, as the game's frames have it, or
 * null. Optional: only a game with an entry has an evaluation bar beside its board.
 */
export const chances: Record<string, (frame: unknown) => number | null> = byId({
  'ice-and-fire': (frame: unknown) => asIceAndFireFrame(frame)?.chance ?? null,
});

/** What the shell gives a game's stats for one seat, drawn in that player's strip. */
export interface SeatStatsProps {
  frame: unknown;
  seat: number;
  /** True on a human's turn, when the turn editor's frame is the one to count. */
  interactive: boolean;
}

/** A game's figures for each seat (gold, power...), drawn in the players' strips. */
export const seatStats: Record<string, ComponentType<SeatStatsProps>> = byId({
  'ice-and-fire': IceAndFireStats,
});

/** A game's picture of each seat (its headquarters, say), drawn in the players' strips. Optional. */
export const seatAvatars: Record<string, ComponentType<{ seat: number }>> = byId({
  'ice-and-fire': IceAndFireAvatar,
});

/** What the shell gives a game's card of a seat. */
export interface SeatCardProps extends SeatStatsProps {
  /** The classes of the strip, which the card's own element takes. */
  className: string;
  /** The strip's own parts: the name, the stats, the clock. */
  children: ReactNode;
}

/**
 * A game's own card of a player, around the strip's parts: beside the board, on a wide screen, it
 * adds a banner and all the figures. Optional: without one the strip's parts are on a plain card.
 */
export const seatCards: Record<string, ComponentType<SeatCardProps>> = byId({
  'ice-and-fire': IceAndFireCard,
});

/** A game's turn counter ("4/100"), drawn in the top bar on a phone. Optional. */
export const turnCounters: Record<string, (frame: unknown) => string | null> = byId({
  'ice-and-fire': iceAndFireTurn,
});

/**
 * A game's own words for how a finished game ended (the renderer knows the game; the shell does
 * not compute rules), from the last frame. Optional; null when there is nothing to add.
 */
export const resultDetails: Record<string, (frame: unknown) => string | null> = byId({
  uttt: (frame: unknown) => {
    const checked = asUtttFrame(frame);
    return checked ? utttResultDetail(checked) : null;
  },
  'ice-and-fire': (frame: unknown) => {
    const checked = asIceAndFireFrame(frame);
    return checked ? iceAndFireResultDetail(checked) : null;
  },
});

/**
 * A game's board with nothing played and nothing to play, drawn where there is no frame yet (no
 * game started, or a session still compiling). Optional: a game without one keeps the shell's
 * placeholder.
 */
export const emptyFrames: Record<string, () => unknown> = byId({
  uttt: utttEmptyFrame,
  'ice-and-fire': iceAndFireEmptyFrame,
});

/**
 * The names a game gives its two seats (seat 0 moves first), where the shell writes a seat as a
 * letter or a name; a game without an entry has X and O.
 */
export const seatNames: Record<string, SeatNames> = byId({
  'ice-and-fire': ['Red', 'Blue'],
});

/** A position inside a turn: a frame of the game, and the plain words for the action that led to it. */
export interface TurnStep {
  frame: unknown;
  label: string;
}

/**
 * A game whose turns are made of several actions gives a turn's positions, one after each action:
 * from the frame before the turn and the one after it, at least one, the last being the turn's
 * frame. Optional: a game without an entry has one position per turn.
 */
export const turnSteps: Record<string, (previous: unknown, frame: unknown) => TurnStep[]> = byId({
  'ice-and-fire': uncheckedTurnPositions,
});

/** Where a move is on the board: the renderer's cell key (for its heat map) and the cell to outline. */
export interface MoveCell {
  key: string;
  at: [number, number];
}

/**
 * A game's reading of a move's answer text (as the analysis program writes it) into the cell it
 * plays, for the heat map and the outline; null for a text that is no move of the game. The shell
 * does not know a move's shape.
 */
export const moveCells: Record<string, (text: string) => MoveCell | null> = byId({
  uttt: (text: string) => {
    const match = /^([0-8]) ([0-8])$/.exec(text.trim());
    if (match === null) return null;
    const row = Number(match[1]);
    const col = Number(match[2]);
    return { key: utttCellKey(row, col), at: [row, col] };
  },
});

/**
 * A turn's answer text as the move list writes it, one short line per action. Optional: a game
 * without an entry has its text shown as it is.
 */
export const moveLines: Record<string, (text: string) => string[]> = byId({
  'ice-and-fire': iceAndFireLines,
});

/**
 * What a screen reader is told of a turn's answer text, such as "played 3 4" after the seat's
 * name; null for a text it cannot say. Optional: a game without an entry says its moves itself.
 */
export const moveSays: Record<string, (text: string) => string | null> = byId({
  uttt: (text: string) => {
    const match = /^([0-8]) ([0-8])$/.exec(text.trim());
    return match === null ? null : `played ${match[1]} ${match[2]}`;
  },
});

/**
 * A game's writing of an action of its renderer (what `onAction` gives) as the move's answer text,
 * the inverse of `moveCells`; null for something that is no action of the game. The shell does not
 * know an action's shape.
 */
export const actionTexts: Record<string, (action: unknown) => string | null> = byId({
  uttt: (action: unknown) => {
    if (typeof action !== 'object' || action === null) return null;
    const { row, col } = action as { row?: unknown; col?: unknown };
    const inside = (n: unknown): n is number =>
      Number.isInteger(n) && (n as number) >= 0 && (n as number) <= 8;
    return inside(row) && inside(col) ? `${row} ${col}` : null;
  },
});

/**
 * The entry of a map keyed by a game's id, or undefined. A game id comes from the address or from
 * a loaded file, so it may be a name every object inherits (`constructor`, `__proto__`): only an
 * entry the map owns counts.
 */
export function ownEntry<T>(map: Readonly<Record<string, T>>, gameId: string): T | undefined {
  return Object.hasOwn(map, gameId) ? map[gameId] : undefined;
}

/** A game's words for how a finished game ended, from the last frame, if it has any. */
export function resultDetailFor(gameId: string, frame: unknown): string | null {
  return ownEntry(resultDetails, gameId)?.(frame) ?? null;
}

/** The cell a move of a game plays, if the game can tell. */
export function moveCellFor(gameId: string, text: string): MoveCell | null {
  return ownEntry(moveCells, gameId)?.(text) ?? null;
}

/** The answer text of an action of a game's renderer, if the game can tell. */
export function actionTextFor(gameId: string, action: unknown): string | null {
  return ownEntry(actionTexts, gameId)?.(action) ?? null;
}

/** Whether a game can write its renderer's actions as moves (it can have side lines). */
export function hasActionTexts(gameId: string): boolean {
  return ownEntry(actionTexts, gameId) !== undefined;
}

/** A game's reading of a turn as several positions, if its turns have several actions. */
export function turnStepsFor(
  gameId: string,
): ((previous: unknown, frame: unknown) => TurnStep[]) | undefined {
  return ownEntry(turnSteps, gameId);
}

/** The names of a game's two seats: its own, else X and O. */
export function seatNamesFor(gameId: string): SeatNames {
  return ownEntry(seatNames, gameId) ?? DEFAULT_SEAT_NAMES;
}

/** Whether a game names its seats itself (its marks are then coloured squares, not X and O). */
export function hasSeatNames(gameId: string): boolean {
  return ownEntry(seatNames, gameId) !== undefined;
}

/** A game's empty board, if it has one. */
export function emptyFrameFor(gameId: string): unknown {
  return ownEntry(emptyFrames, gameId)?.();
}

/**
 * A game's picture on its home page card: a fixed drawing of a game in progress. A game without
 * one shows Ultimate Tic-Tac-Toe's.
 */
export const thumbs: Record<string, ComponentType> = byId({
  uttt: BoardThumb,
  'ice-and-fire': IceAndFireThumb,
});

/** A game's picture for its card. */
export function thumbFor(gameId: string): ComponentType {
  return ownEntry(thumbs, gameId) ?? BoardThumb;
}
