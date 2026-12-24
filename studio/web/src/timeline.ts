/* The positions of a game as the board steps through them: one after each action for a game whose
   turns have several (`turnSteps` of the registry), else one a frame. The page's cursor counts
   positions; the engine, the evaluation chart, the side lines and the move list count frames. */

import type { Answer } from './api';
import { seatNamesFor, turnStepsFor } from './games/registry';
import { turnOfFrame } from './play';
import { seatMark } from './sessionView';

export interface TimelinePosition {
  /** What the renderer draws. */
  frame: unknown;
  /** The frame of the turn it belongs to. */
  turnFrame: number;
  /** Its place in the turn, from 1, and how many positions the turn has. */
  step: number;
  steps: number;
  /** The plain words for its action; '' for a game without steps. */
  label: string;
}

export interface Timeline {
  positions: TimelinePosition[];
  /** Whether the game is seen action by action. */
  byAction: boolean;
}

/** The positions of the game whose frames these are. */
export function timelineOf(gameId: string, frames: readonly unknown[]): Timeline {
  const stepsOf = turnStepsFor(gameId);
  const positions = frames.flatMap((frame, turnFrame): TimelinePosition[] => {
    const turn =
      stepsOf === undefined || turnFrame === 0
        ? [{ frame, label: '' }]
        : stepsOf(frames[turnFrame - 1], frame);
    return turn.map((position, index) => ({
      ...position,
      turnFrame,
      step: index + 1,
      steps: turn.length,
    }));
  });
  return { positions, byAction: stepsOf !== undefined };
}

/** The index of the last position, or -1 without any. */
export function lastPosition(timeline: Timeline): number {
  return timeline.positions.length - 1;
}

/** The last position of a frame, the one that shows its whole turn; the nearest one for a frame outside the game. */
export function positionOfFrame({ positions }: Timeline, frame: number): number {
  const next = positions.findIndex(({ turnFrame }) => turnFrame > frame);
  return Math.max(0, (next === -1 ? positions.length : next) - 1);
}

/** The frame a position belongs to; 0 without positions. */
export function frameOfPosition({ positions }: Timeline, position: number): number {
  return positions[position]?.turnFrame ?? 0;
}

/** The game a caption is about: its turns, and how many of them come before frame 0's position. */
export interface CaptionGame {
  gameId: string;
  turns: readonly (readonly Answer[])[];
  openingTurns: number;
}

/**
 * The line that says where the board is: "Turn 12 · Red · 2 of 6 · Train level 1 at (3, 4)" for a
 * game seen action by action, else "Move 12 of 57". The turns are numbered as the move list's rows,
 * and the moves of an opening are counted as the list counts them.
 */
export function captionOf(timeline: Timeline, position: number, game: CaptionGame): string {
  if (!timeline.byAction) {
    const { openingTurns } = game;
    return `Move ${openingTurns + position} of ${openingTurns + Math.max(0, lastPosition(timeline))}`;
  }
  const shown = timeline.positions[position];
  if (shown === undefined || shown.turnFrame === 0) return 'Start';
  const turn = turnOfFrame(shown.turnFrame, game.openingTurns);
  const seat = game.turns[turn]?.[0]?.seat;
  return [
    `Turn ${Math.floor(turn / 2) + 1}`,
    seat === undefined ? '' : seatMark(seat, seatNamesFor(game.gameId)),
    `${shown.step} of ${shown.steps}`,
    shown.label,
  ]
    .filter((part) => part !== '')
    .join(' · ');
}
