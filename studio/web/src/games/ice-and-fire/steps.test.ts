import { describe, expect, it } from 'vitest';
import { changes, sameBoard, splitMarks, turnPositions, uncheckedTurnPositions } from './steps';
import { game, step } from './stepsSample';
import { answerText, asIceAndFireFrame, type IceAndFireFrame } from './view';

const [start, first, second, third] = game() as [
  IceAndFireFrame,
  IceAndFireFrame,
  IceAndFireFrame,
  IceAndFireFrame,
];

describe('turnPositions', () => {
  it('makes one of the last command and the frame when the turn ends without a change', () => {
    const positions = turnPositions(start, first);
    expect(positions.map((p) => p.label)).toEqual([
      'Train level 1 at (1, 0)',
      'Train level 2 at (2, 0)',
    ]);
    const [one, two] = positions.map((p) => p.frame) as [IceAndFireFrame, IceAndFireFrame];
    expect(one.units.map((u) => u.id)).toEqual([1, 9]);
    expect(one.owner[0]!.slice(0, 3)).toEqual([0, 0, null]);
    expect(one.active[0]!.slice(0, 3)).toEqual([true, true, false]);
    expect(one).toMatchObject({ gold: [30, 20], turn: 1, to_move: 0, result: null });
    expect(one.last?.trained.map((t) => t.id)).toEqual([1]);
    expect(one.now?.trained.map((t) => t.id)).toEqual([1]);
    // The last position is the frame, gold of the next start of turn included.
    const { now, ...rest } = two;
    expect(rest).toEqual(first);
    expect(now).toMatchObject({ label: 'Train level 2 at (2, 0)', moved: [], removed: [] });
    expect(now?.trained.map((t) => t.id)).toEqual([2]);
    expect(answerText(one)).toBe('Red: Train level 1 at (1, 0)');
  });

  it('ends on the frame, apart, when the end of the turn changes the board', () => {
    const positions = turnPositions(second, third);
    expect(positions.map((p) => p.label)).toEqual(['Level 1: (1, 0) → (1, 1)', 'End of turn']);
    const [moved, ended] = positions.map((p) => p.frame) as [IceAndFireFrame, IceAndFireFrame];
    expect(moved.units.map((u) => u.id)).toEqual([1, 2, 9]);
    expect(moved.last).toMatchObject({ removed: [], moved: [{ id: 1 }] });
    expect(moved).toMatchObject({ turn: 2, to_move: 0 });
    expect(ended.units).toEqual(third.units);
    expect(ended.now).toMatchObject({ moved: [], removed: [{ id: 9 }] });
    expect(ended.last).toEqual(third.last);
  });

  it("keeps the chance of winning of the turn's start until the turn is complete", () => {
    const chances = (before: number, after: number, from: IceAndFireFrame, to: IceAndFireFrame) =>
      turnPositions({ ...from, chance: before }, { ...to, chance: after }).map(
        (position) => position.frame.chance,
      );
    // With the last action when nothing follows it, else with the end of the turn.
    expect(chances(0.5, 0.7, start, first)).toEqual([0.5, 0.7]);
    expect(chances(0.7, 0.2, second, third)).toEqual([0.7, 0.2]);
    expect(chances(0.2, 0.3, first, second)).toEqual([0.3]);
  });

  it('gives a turn without steps as its frame alone', () => {
    expect(turnPositions(first, second)).toEqual([{ frame: second, label: 'No action' }]);
    const ended = { ...third, steps: [] };
    expect(turnPositions(second, ended)[0]?.label).toBe('End of turn');
    const old = { ...first };
    delete old.steps;
    expect(turnPositions(start, old)).toEqual([{ frame: old, label: '' }]);
    expect(turnPositions(start, { ...first, last: null })).toHaveLength(1);
  });

  it('copies only the rows that change, and changes no frame it is given', () => {
    const before = game()[0]!;
    const after = game()[1]!;
    const one = turnPositions(before, after)[0]!.frame;
    expect(one.owner[0]).not.toBe(before.owner[0]);
    expect(one.owner[1]).toBe(before.owner[1]);
    expect(one.active[5]).toBe(before.active[5]);
    expect(before).toEqual(start);
    expect(after).toEqual(first);
  });

  it('replaces and razes buildings, and captures an HQ', () => {
    const before = { ...start, buildings: [...start.buildings] };
    before.buildings.push({ owner: 1, kind: 'mine', x: 5, y: 5 });
    const after: IceAndFireFrame = {
      ...before,
      to_move: null,
      result: { winner: 1, end: 'hq' },
      buildings: [{ owner: 1, kind: 'hq', x: 0, y: 0 }],
      last: { seat: 1, answer: 'x', moved: [], trained: [], built: [], removed: [] },
      steps: [
        step('A', { razed: [[5, 5]], built: [{ owner: 1, kind: 'tower', x: 5, y: 5 }] }),
        step('B', {
          razed: [
            [5, 5],
            [0, 0],
          ],
          built: [{ owner: 1, kind: 'hq', x: 0, y: 0 }],
        }),
      ],
    };
    const positions = turnPositions(before, after);
    expect(positions.map((p) => p.label)).toEqual(['A', 'B']);
    expect(positions[0]?.frame).toMatchObject({ to_move: 1, result: null });
    expect(positions[0]?.frame.now?.built).toEqual([{ kind: 'tower', x: 5, y: 5 }]);
    expect(positions[1]?.frame.result).toEqual({ winner: 1, end: 'hq' });
  });

  it('gives positions the board accepts', () => {
    for (const [before, after] of [
      [start, first],
      [first, second],
      [second, third],
    ] as const) {
      for (const { frame } of turnPositions(before, after)) {
        expect(asIceAndFireFrame(frame)).not.toBeNull();
      }
    }
  });
});

describe('uncheckedTurnPositions', () => {
  it('leaves a frame of another shape as it is', () => {
    for (const bad of [null, 3, {}, { ...first, steps: 'x' }]) {
      expect(uncheckedTurnPositions(start, bad)).toEqual([{ frame: bad, label: '' }]);
      expect(uncheckedTurnPositions(bad, first)).toEqual([{ frame: first, label: '' }]);
    }
    expect(uncheckedTurnPositions(start, first)).toHaveLength(2);
  });

  it('does not fail on steps that do not lead to the frame', () => {
    const odd = {
      ...first,
      steps: [step('TRAIN', { cells: [[11, 11, 1, true]], gone: [77], razed: [[3, 3]] })],
    };
    const positions = uncheckedTurnPositions(start, odd);
    expect(positions.map((p) => p.label)).toEqual(['TRAIN', 'End of turn']);
    expect(positions[1]?.frame).toMatchObject({ units: first.units });
  });
});

describe('changes and sameBoard', () => {
  it('finds what the adapter writes in last', () => {
    const { seat, answer, ...marks } = third.last!;
    expect([seat, answer]).toEqual([0, 'MOVE 1 1 1']);
    expect(changes(second, third)).toEqual(marks);
  });

  it('leaves gold and income out of the board', () => {
    expect(sameBoard(first, { ...first, gold: [0, 0], income: [9, 9] })).toBe(true);
    expect(sameBoard(first, { ...first, units: [] })).toBe(false);
    expect(sameBoard(second, third)).toBe(false);
  });
});

describe('splitMarks', () => {
  it('sets the turn’s earlier marks apart from this action’s', () => {
    const [one, two] = turnPositions(start, first).map((p) => splitMarks(p.frame));
    expect(one?.earlier.trained).toEqual([]);
    expect(two?.now.trained.map((t) => t.id)).toEqual([2]);
    expect(two?.earlier.trained.map((t) => t.id)).toEqual([1]);
    const ended = splitMarks(turnPositions(second, third)[1]!.frame);
    expect(ended.now.removed.map((r) => r.id)).toEqual([9]);
    expect(ended.earlier.moved.map((m) => m.id)).toEqual([1]);
  });

  it('takes every mark as this one’s without now', () => {
    expect(splitMarks(first)).toMatchObject({ now: first.last, earlier: { trained: [] } });
    expect(splitMarks(start).now.trained).toEqual([]);
  });
});

describe('the shape check of steps and now', () => {
  const withStep = (extra: object) => ({ ...first, steps: [{ ...step('x', {}), ...extra }] });

  it('accepts a frame without steps, and with sound ones', () => {
    const old = { ...first };
    delete old.steps;
    expect(asIceAndFireFrame(old)).not.toBeNull();
    expect(asIceAndFireFrame(first)).not.toBeNull();
    expect(asIceAndFireFrame(withStep({}))).not.toBeNull();
  });

  it('refuses anything else', () => {
    const cells = Array.from({ length: 145 }, () => [0, 0, 0, true]);
    for (const extra of [
      { text: 1 },
      { cells: [[0, 0, 0]] },
      { cells: [[0, 12, 0, true]] },
      { cells: [[0, 0, 2, true]] },
      { cells: [[0, 0, 0, 1]] },
      { cells },
      { gone: ['1'] },
      { units: [{ id: 1 }] },
      { razed: [[0]] },
      { built: [{ owner: 0, kind: 'wall', x: 0, y: 0 }] },
      { gold: [1] },
      { income: null },
      { military: ['1', 2] },
    ]) {
      expect(asIceAndFireFrame(withStep(extra)), JSON.stringify(extra).slice(0, 60)).toBeNull();
    }
    const long = Array.from({ length: 145 }, () => step('x', {}));
    for (const steps of [null, {}, 'x', [null], long]) {
      expect(asIceAndFireFrame({ ...first, steps })).toBeNull();
    }
    for (const now of [null, {}, { ...first.last, label: 3 }]) {
      expect(asIceAndFireFrame({ ...first, now })).toBeNull();
    }
  });
});
