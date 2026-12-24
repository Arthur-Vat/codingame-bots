/* Frames of a short game for the tests, with their steps, as the adapter writes them: red trains
   two units, blue waits, red moves one, and a unit of blue's dies as the turn ends. */
import { emptyFrame, type IceAndFireFrame, type Step, type Unit } from './view';

const unit = (id: number, owner: 0 | 1, level: 1 | 2 | 3, x: number, y: number): Unit => ({
  id,
  owner,
  level,
  x,
  y,
});

export const step = (text: string, extra: Partial<Step>): Step => ({
  text,
  cells: [],
  gone: [],
  units: [],
  razed: [],
  built: [],
  gold: [0, 0],
  income: [0, 0],
  military: [0, 0],
  ...extra,
});

/** New frames each call. */
export function game(): IceAndFireFrame[] {
  const none = { moved: [], trained: [], built: [], removed: [] };
  const start = emptyFrame();
  start.owner[0]![0] = 0;
  start.active[0]![0] = true;
  start.owner[5]![5] = 1;
  start.active[5]![5] = false;
  start.buildings = [{ owner: 0, kind: 'hq', x: 0, y: 0 }];
  start.units = [unit(9, 1, 1, 5, 5)];
  start.gold = [40, 20];
  start.to_move = 0;
  start.steps = [];

  const first = structuredClone(start);
  first.owner[0]![1] = 0;
  first.owner[0]![2] = 0;
  first.active[0]![1] = true;
  first.active[0]![2] = true;
  first.units = [unit(1, 0, 1, 1, 0), unit(2, 0, 2, 2, 0), unit(9, 1, 1, 5, 5)];
  first.gold = [10, 21];
  first.to_move = 1;
  first.last = {
    ...none,
    seat: 0,
    answer: 'TRAIN 1 1 0;TRAIN 2 2 0',
    trained: [
      { id: 1, level: 1, x: 1, y: 0 },
      { id: 2, level: 2, x: 2, y: 0 },
    ],
  };
  first.steps = [
    step('TRAIN 1 1 0', {
      cells: [[1, 0, 0, true]],
      units: [unit(1, 0, 1, 1, 0)],
      gold: [30, 20],
    }),
    step('TRAIN 2 2 0', {
      cells: [[2, 0, 0, true]],
      units: [unit(2, 0, 2, 2, 0)],
      gold: [10, 20],
    }),
  ];

  const second = structuredClone(first);
  second.gold = [12, 21];
  second.turn = 2;
  second.to_move = 0;
  second.last = { ...none, seat: 1, answer: 'WAIT' };
  second.steps = [];

  const third = structuredClone(second);
  third.owner[1]![1] = 0;
  third.active[1]![1] = true;
  third.units = [unit(1, 0, 1, 1, 1), unit(2, 0, 2, 2, 0)];
  third.gold = [12, 23];
  third.to_move = 1;
  third.last = {
    ...none,
    seat: 0,
    answer: 'MOVE 1 1 1',
    moved: [{ id: 1, from: [1, 0], to: [1, 1] }],
    removed: [unit(9, 1, 1, 5, 5)],
  };
  third.steps = [
    step('MOVE 1 1 1', {
      cells: [[1, 1, 0, true]],
      units: [unit(1, 0, 1, 1, 1)],
      gold: [12, 21],
    }),
  ];
  return [start, first, second, third];
}
