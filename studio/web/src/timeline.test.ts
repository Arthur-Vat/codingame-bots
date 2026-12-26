import { describe, expect, it } from 'vitest';
import type { Answer } from './api';
import { emptyFrame } from './games/ice-and-fire/view';
import { captionOf, frameOfPosition, lastPosition, positionOfFrame, timelineOf } from './timeline';
import { game as iceAndFireGame } from './games/ice-and-fire/stepsSample';

const turns = (count: number): Answer[][] =>
  Array.from({ length: count }, (_, i) => [{ seat: i % 2, lines: ['x'], ms: 0 }]);

describe('timelineOf', () => {
  it('counts positions as frames for a game without steps', () => {
    const frames = [{ a: 1 }, { a: 2 }, { a: 3 }];
    const timeline = timelineOf('uttt', frames);
    expect(timeline.byAction).toBe(false);
    expect(timeline.positions.map((p) => p.frame)).toEqual(frames);
    expect(lastPosition(timeline)).toBe(2);
    for (const i of [0, 1, 2]) {
      expect(positionOfFrame(timeline, i)).toBe(i);
      expect(frameOfPosition(timeline, i)).toBe(i);
      expect(timeline.positions[i]).toMatchObject({ turnFrame: i, step: 1, steps: 1, label: '' });
    }
  });

  it('has nothing to show without frames, and one position for the start', () => {
    const empty = timelineOf('ice-and-fire', []);
    expect(lastPosition(empty)).toBe(-1);
    expect(positionOfFrame(empty, 0)).toBe(0);
    expect(frameOfPosition(empty, 0)).toBe(0);
    expect(timelineOf('ice-and-fire', [emptyFrame()]).positions).toHaveLength(1);
  });

  it('gives a game with steps one position for each action', () => {
    const timeline = timelineOf('ice-and-fire', iceAndFireGame());
    expect(timeline.byAction).toBe(true);
    expect(timeline.positions.map((p) => [p.turnFrame, p.step, p.steps])).toEqual([
      [0, 1, 1],
      [1, 1, 2],
      [1, 2, 2],
      [2, 1, 1],
      [3, 1, 2],
      [3, 2, 2],
    ]);
    // A frame is shown by its turn's last position.
    expect([0, 1, 2, 3].map((frame) => positionOfFrame(timeline, frame))).toEqual([0, 2, 3, 5]);
    expect(positionOfFrame(timeline, 99)).toBe(5);
    expect(positionOfFrame(timeline, -1)).toBe(0);
    expect([0, 1, 2, 3, 4, 5].map((at) => frameOfPosition(timeline, at))).toEqual([
      0, 1, 1, 2, 3, 3,
    ]);
    expect(frameOfPosition(timeline, 99)).toBe(0);
  });

  it('shows a turn whose frame is broken as one position', () => {
    const frames: unknown[] = iceAndFireGame();
    frames[1] = { ...(frames[1] as object), steps: [{ text: 3 }] };
    const timeline = timelineOf('ice-and-fire', frames);
    expect(timeline.positions.map((p) => p.turnFrame)).toEqual([0, 1, 2, 3, 3]);
    expect(timeline.positions[1]?.frame).toBe(frames[1]);
  });

  it('takes a name every object inherits for a game without steps', () => {
    expect(timelineOf('constructor', [1, 2]).byAction).toBe(false);
  });
});

describe('captionOf', () => {
  it('names the move of a game without steps', () => {
    const timeline = timelineOf('uttt', [0, 1, 2]);
    const game = { gameId: 'uttt', turns: turns(2), openingTurns: 0 };
    expect(captionOf(timeline, 0, game)).toBe('Move 0 of 2');
    expect(captionOf(timeline, 2, game)).toBe('Move 2 of 2');
    expect(captionOf(timelineOf('uttt', []), 0, game)).toBe('Move 0 of 0');
    // With an opening of two moves, frame 0 is the position after them.
    const opened = { gameId: 'uttt', turns: turns(4), openingTurns: 2 };
    expect([0, 1, 2].map((at) => captionOf(timeline, at, opened))).toEqual([
      'Move 2 of 4',
      'Move 3 of 4',
      'Move 4 of 4',
    ]);
  });

  it('names the turn, the side, the action and its place in the turn', () => {
    const timeline = timelineOf('ice-and-fire', iceAndFireGame());
    const game = { gameId: 'ice-and-fire', turns: turns(3), openingTurns: 0 };
    expect([0, 1, 2, 3, 4, 5].map((at) => captionOf(timeline, at, game))).toEqual([
      'Start',
      'Turn 1 · Red · 1 of 2 · Train level 1 at (1, 0)',
      'Turn 1 · Red · 2 of 2 · Train level 2 at (2, 0)',
      'Turn 1 · Blue · 1 of 1 · No action',
      'Turn 2 · Red · 1 of 2 · Level 1: (1, 0) → (1, 1)',
      'Turn 2 · Red · 2 of 2 · End of turn',
    ]);
  });
});
