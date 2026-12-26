import { emptyFrame, type IceAndFireFrame } from './view';
import { describe, expect, it } from 'vitest';
import { sample } from './sample';
import {
  acceptedAnswer,
  answerOf,
  asPreviewReply,
  buildOption,
  cellNote,
  changedCells,
  createSequencer,
  describeCell,
  emptyList,
  explainReason,
  labelOf,
  listReducer,
  movableUnits,
  pickerFor,
  pieceOf,
  reasonsByCell,
  shortLabelOf,
  targetOf,
  trainOptions,
  verdictAt,
  type ListAction,
  type PreviewReply,
  type TurnList,
  choicesOf,
  debtDeaths,
  debtWarning,
  destinationsOf,
  noActionNote,
  opponentNews,
  replacedBy,
} from './turn';

const apply = (actions: ListAction[]): TurnList => actions.reduce(listReducer, emptyList());
const add = (text: string): ListAction => ({ type: 'add', text });
const reply = (...oks: (string | true)[]): PreviewReply => ({
  frame: null,
  commands: oks.map((ok, i) =>
    ok === true ? { text: `c${i}`, ok } : { text: `c${i}`, ok: false, reason: ok },
  ),
});

describe('the command list', () => {
  it('adds, deletes, undoes and clears', () => {
    const list = apply([add('TRAIN 1 0 1'), add('MOVE 1 2 2'), add('BUILD MINE 3 3')]);
    expect(answerOf(list.entries)).toBe('TRAIN 1 0 1;MOVE 1 2 2;BUILD MINE 3 3');
    const middle = list.entries[1]!.key;
    expect(answerOf(listReducer(list, { type: 'delete', key: middle }).entries)).toBe(
      'TRAIN 1 0 1;BUILD MINE 3 3',
    );
    expect(answerOf(listReducer(list, { type: 'undo' }).entries)).toBe('TRAIN 1 0 1;MOVE 1 2 2');
    expect(listReducer(list, { type: 'clear' }).entries).toEqual([]);
    expect(listReducer(emptyList(), { type: 'undo' }).entries).toEqual([]);
  });

  it('never reuses a key', () => {
    const list = apply([add('A'), { type: 'undo' }, add('B')]);
    expect(list.entries.map((e) => e.key)).toEqual([2]);
  });

  it('sends only the accepted commands, and counts those left out', () => {
    const list = apply([add('TRAIN 1 0 1'), add('MOVE 1 2 2'), add('BUILD MINE 3 3')]);
    expect(acceptedAnswer(list.entries, reply(true, 'no step', true))).toEqual({
      answer: 'TRAIN 1 0 1;BUILD MINE 3 3',
      left: 1,
    });
    expect(acceptedAnswer(list.entries, reply('x', 'y', 'z'))).toEqual({ answer: '', left: 3 });
  });

  it('sends the empty answer for an empty list, and waits for a preview that matches the list', () => {
    expect(acceptedAnswer([], null)).toEqual({ answer: '', left: 0 });
    const list = apply([add('TRAIN 1 0 1')]);
    expect(acceptedAnswer(list.entries, null)).toBeNull();
    expect(acceptedAnswer(list.entries, reply(true, true))).toBeNull();
    expect(verdictAt(list.entries, reply(true, true), 0)).toBeNull();
    expect(verdictAt(list.entries, reply(true), 0)?.ok).toBe(true);
  });
});

describe('labels and targets', () => {
  it('words each command', () => {
    expect(labelOf('MOVE 3 4 5')).toBe('Unit 3 → (4, 5)');
    expect(labelOf('TRAIN 2 0 1')).toBe('Train level 2 at (0, 1)');
    expect(labelOf('BUILD MINE 3 3')).toBe('Mine at (3, 3)');
    expect(labelOf('BUILD TOWER 1 2')).toBe('Tower at (1, 2)');
    expect(labelOf(' WAIT ')).toBe('WAIT');
  });

  it('names the piece of each command, and its cell in short', () => {
    const start = sample();
    const unit = start.units[0]!;
    const { id, level, x, y } = unit;
    expect(pieceOf(`MOVE ${id} ${x} ${y}`, start)).toBe(`unit-${level}`);
    expect(pieceOf('MOVE 9999 1 1', start)).toBeNull();
    expect(pieceOf('TRAIN 3 0 1', start)).toBe('unit-3');
    expect(pieceOf('TRAIN 4 0 1', start)).toBeNull();
    expect(pieceOf('BUILD MINE 3 3', start)).toBe('mine');
    expect(pieceOf('BUILD TOWER 3 3', start)).toBe('tower');
    expect(pieceOf('WAIT', start)).toBeNull();
    // A move's arrow is its step's direction; a unit the frame does not hold keeps the plain one.
    expect(shortLabelOf(`MOVE ${id} ${x} ${y + 1}`, start)).toBe(`↓ ${x},${y + 1}`);
    expect(shortLabelOf(`MOVE ${id} ${x} ${y - 1}`, start)).toBe(`↑ ${x},${y - 1}`);
    expect(shortLabelOf(`MOVE ${id} ${x - 1} ${y}`, start)).toBe(`← ${x - 1},${y}`);
    expect(shortLabelOf(`MOVE ${id} ${x + 1} ${y}`, start)).toBe(`→ ${x + 1},${y}`);
    expect(shortLabelOf('MOVE 9999 1 1', start)).toBe('→ 1,1');
    expect(shortLabelOf('TRAIN 2 0 1', start)).toBe('0,1');
    expect(shortLabelOf(' WAIT ', start)).toBe('WAIT');
  });

  it('reads the cell a command aims at', () => {
    expect(targetOf('MOVE 3 4 5')).toEqual([4, 5]);
    expect(targetOf('BUILD TOWER 1 2')).toEqual([1, 2]);
    expect(targetOf('WAIT')).toBeNull();
  });

  it('keys the reasons of rejected commands by cell', () => {
    const list = apply([add('MOVE 1 2 2'), add('TRAIN 1 0 1')]);
    const reasons = reasonsByCell(list.entries, reply('too far', true));
    expect([...reasons]).toEqual([['2,2', 'too far']]);
  });
});

describe('the picker', () => {
  it('offers three trainings with their costs, disabled when the gold is short', () => {
    const options = trainOptions([0, 1], 25);
    expect(options.map((o) => o.command)).toEqual(['TRAIN 1 0 1', 'TRAIN 2 0 1', 'TRAIN 3 0 1']);
    expect(options.map((o) => o.detail)).toEqual([
      '10 gold, upkeep 1',
      '20 gold, upkeep 4',
      '30 gold, upkeep 20',
    ]);
    expect(options.map((o) => o.disabled)).toEqual([false, false, true]);
    expect(options.map((o) => o.key)).toEqual(['1', '2', '3']);
    expect(options.map((o) => o.piece)).toEqual(['unit-1', 'unit-2', 'unit-3']);
  });

  it('offers a mine on a mine spot, a tower elsewhere, disabled under 15 gold', () => {
    expect(buildOption([3, 3], true, 15)).toMatchObject({
      command: 'BUILD MINE 3 3',
      label: 'Build mine',
      disabled: false,
      piece: 'mine',
    });
    expect(buildOption([2, 2], false, 14)).toMatchObject({
      command: 'BUILD TOWER 2 2',
      label: 'Build tower',
      disabled: true,
      piece: 'tower',
    });
  });

  it('opens by the kind of cell: training off your land, building on empty land of yours, nothing else', () => {
    const frame = sample();
    expect(pickerFor(frame, 0, [5, 5], 12)?.options).toHaveLength(3);
    expect(pickerFor(frame, 0, [11, 0], 12)).toBeNull(); // void
    expect(pickerFor(frame, 0, [0, 0], 12)).toBeNull(); // own HQ
    expect(pickerFor(frame, 0, [1, 0], 12)).toBeNull(); // own unit
    expect(pickerFor(frame, 0, [0, 2], 12)?.options[0]?.label).toBe('Build tower');
    frame.owner[3]![3] = 0;
    expect(pickerFor(frame, 0, [3, 3], 12)?.options[0]?.label).toBe('Build mine');
  });
});

describe('the position', () => {
  it('lists the units that can still move: not one moved already', () => {
    const frame = sample();
    const list = apply([add('MOVE 1 2 2')]);
    expect([...movableUnits(frame, 0, [], null)]).toEqual([1]);
    expect([...movableUnits(frame, 0, list.entries, reply(true))]).toEqual([]);
    expect([...movableUnits(frame, 0, list.entries, reply('no step'))]).toEqual([1]);
  });

  it('finds the cells the commands took', () => {
    const before = sample();
    const after = sample();
    after.owner[1]![1] = 0;
    expect(changedCells(before, after)).toEqual([[1, 1]]);
  });

  it('describes a cell for the cursor', () => {
    const frame = sample();
    expect(describeCell(frame, [1, 0], 0, new Set([1]), new Map())).toBe(
      'Cell 1, 0, yours, unit 1 level 1, can move',
    );
    expect(describeCell(frame, [11, 0], 0, new Set(), new Map())).toBe('Cell 11, 0, void');
    expect(describeCell(frame, [3, 3], 0, new Set(), new Map([['3,3', 'no']]))).toContain(
      'mine spot, refused: no',
    );
  });

  it('reads the preview answer, or refuses a wrong shape', () => {
    expect(
      asPreviewReply({ frame: {}, commands: [{ text: 'a', ok: false, reason: 'r' }] }),
    ).toEqual({ frame: {}, commands: [{ text: 'a', ok: false, reason: 'r' }] });
    expect(asPreviewReply({ commands: [{ text: 1, ok: true }] })).toBeNull();
    expect(asPreviewReply(null)).toBeNull();
  });
});

describe('units on cut-off cells', () => {
  const CANNOT =
    'the cell cannot be entered: it is protected, or holds a unit or building that is not beaten';
  /** Blue's unit 15 (level 1) stands on (2, 0), a blue cell cut off from blue's HQ. */
  const cutOff = () => {
    const frame = sample();
    frame.owner[0]![2] = 1;
    frame.active[0]![2] = false;
    frame.units.push({ id: 15, owner: 1, level: 1, x: 2, y: 0 });
    return frame;
  };
  const note = "Unit 15 (level 1) is still there: cut off, dies at the start of Blue's turn";

  it("explains a refusal caused by a unit that dies at its owner's next turn", () => {
    const frame = cutOff();
    expect(explainReason(frame, 'MOVE 1 2 0', CANNOT)).toBe(`${CANNOT}. ${note}`);
    expect(explainReason(frame, 'TRAIN 1 2 0', CANNOT)).toBe(`${CANNOT}. ${note}`);
    expect(reasonsByCell(apply([add('MOVE 1 2 0')]).entries, reply(CANNOT), frame).get('2,0')).toBe(
      `${CANNOT}. ${note}`,
    );
    expect(describeCell(frame, [2, 0], 0, new Set(), new Map())).toBe(
      "Cell 2, 0, the opponent's, unit 15 level 1, cut off, dies at the start of Blue's turn",
    );
  });

  it('leaves the other refusals as the referee said them', () => {
    const frame = cutOff();
    // A farther target is reached through another cell.
    expect(explainReason(frame, 'MOVE 1 3 0', CANNOT)).toBe(CANNOT);
    expect(explainReason(frame, 'MOVE 1 2 0', 'no such unit')).toBe('no such unit');
    expect(explainReason(frame, 'MOVE 1 2 0', undefined)).toBe('refused');
    expect(explainReason(null, 'MOVE 1 2 0', CANNOT)).toBe(CANNOT);
    frame.active[0]![2] = true;
    expect(explainReason(frame, 'MOVE 1 2 0', CANNOT)).toBe(CANNOT);
  });
});

describe('preview sequencing', () => {
  const later = () => {
    const pending: { answer: string; settle: (v: string) => void }[] = [];
    const delivered: string[] = [];
    const sequencer = createSequencer<string>(
      (answer) => new Promise((settle) => pending.push({ answer, settle })),
      (answer, result) => delivered.push('value' in result ? `${answer}=${result.value}` : 'error'),
    );
    return { pending, delivered, sequencer };
  };
  const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

  it('asks one request at a time and drops the older answer for the newest', async () => {
    const { pending, delivered, sequencer } = later();
    sequencer.ask('a');
    sequencer.ask('a;b');
    sequencer.ask('a;b;c');
    expect(pending.map((p) => p.answer)).toEqual(['a']);
    pending[0]!.settle('one');
    await tick();
    expect(delivered).toEqual([]);
    expect(pending.map((p) => p.answer)).toEqual(['a', 'a;b;c']);
    pending[1]!.settle('three');
    await tick();
    expect(delivered).toEqual(['a;b;c=three']);
  });

  it('delivers nothing after a cancel, and asks again afterwards', async () => {
    const { pending, delivered, sequencer } = later();
    sequencer.ask('a');
    sequencer.cancel();
    pending[0]!.settle('late');
    await tick();
    expect(delivered).toEqual([]);
    sequencer.ask('b');
    pending[1]!.settle('ok');
    await tick();
    expect(delivered).toEqual(['b=ok']);
  });

  it('delivers a failure', async () => {
    const delivered: string[] = [];
    const sequencer = createSequencer<string>(
      () => Promise.reject(new Error('x')),
      (_, result) => delivered.push('error' in result ? 'error' : 'value'),
    );
    sequencer.ask('a');
    await tick();
    expect(delivered).toEqual(['error']);
  });
});

describe('what can be done', () => {
  const frame = emptyFrame();
  frame.gold = [5, 0];
  const choices = choicesOf({
    frame,
    commands: [],
    legal: ['MOVE 1 2 0', 'MOVE 2 3 3'],
    short: ['TRAIN 1 0 1'],
    far: [[5, 5]],
  });

  it('gives the cells a unit can move to', () => {
    expect(destinationsOf(choices, 1)).toEqual([[2, 0]]);
    expect(destinationsOf(choices, null)).toEqual([]);
    expect(destinationsOf(null, 1)).toEqual([]);
  });

  it('says why a cell offers nothing', () => {
    expect(noActionNote(frame, 0, [0, 1], choices)).toBe(
      'Not enough gold to train or build at (0, 1).',
    );
    expect(noActionNote(frame, 0, [5, 5], choices)).toBe(
      'Nothing to do at (5, 5): train on land joined to your HQ, or next to it.',
    );
    expect(noActionNote(frame, 0, [4, 4], choices)).toBe(
      'Nothing to do at (4, 4): it cannot be taken.',
    );
    // Without the preview's lists, the picker opens as before.
    expect(noActionNote(frame, 0, [5, 5], null)).toBeNull();
  });

  it('warns of debt, except on the last turn, and says when the army died of it', () => {
    const army = [{ id: 1, owner: 0 as const, level: 3 as const, x: 1, y: 0 }];
    const broke: IceAndFireFrame = { ...emptyFrame(), gold: [2, 0], income: [-13, 0], units: army };
    expect(debtWarning({ ...broke, units: [] }, 0)).toBeNull();
    expect(debtWarning(broke, 0)).toBe(
      'Gold 2, income -13: all your units die next turn, unless your income rises.',
    );
    expect(debtWarning({ ...broke, income: [-2, 0] }, 0)).toBeNull();
    expect(debtWarning({ ...broke, turn: 100 }, 0)).toBeNull();
    const died: IceAndFireFrame = {
      ...broke,
      units: [],
      gold: [0, 0],
      last: {
        seat: 1,
        answer: 'WAIT',
        moved: [],
        trained: [],
        built: [],
        removed: [{ id: 1, owner: 0, level: 3, x: 1, y: 0 }],
      },
    };
    expect(debtDeaths(died, 0)).toBe('Your gold ran out: all your units died.');
    expect(debtDeaths({ ...died, income: [1, 0] }, 0)).toBeNull();
    expect(opponentNews(died, 0)).toBe('Blue: no action. Turn 1, your turn.');
    expect(opponentNews(died, 1)).toBe('');
  });

  it('replaces the refused actions of a unit or a cell, and brings back a cleared list', () => {
    let list = emptyList();
    for (const text of ['MOVE 1 0 0', 'TRAIN 1 5 5', 'MOVE 2 0 0']) {
      list = listReducer(list, { type: 'add', text });
    }
    const reply = {
      frame,
      commands: list.entries.map((entry) => ({ text: entry.text, ok: false })),
    };
    expect(replacedBy('MOVE 1 2 0', list.entries, reply)).toEqual([1]);
    expect(replacedBy('BUILD TOWER 5 5', list.entries, reply)).toEqual([2]);
    expect(replacedBy('MOVE 3 5 5', list.entries, reply)).toEqual([]);
    expect(replacedBy('MOVE 1 2 0', list.entries, null)).toEqual([]);
    const cleared = listReducer(list, { type: 'clear' });
    expect(cleared.entries).toEqual([]);
    expect(listReducer(cleared, { type: 'undo' }).entries).toEqual(list.entries);
  });
});

describe('the note at the mouse', () => {
  it('says what a cell holds: the piece, else a mine spot, and nothing for bare ground', () => {
    const frame = sample();
    frame.buildings.push({ owner: 0, kind: 'mine', x: 3, y: 3 });
    frame.buildings.push({ owner: 1, kind: 'tower', x: 10, y: 10 });
    expect(cellNote(frame, [1, 0])).toBe('Level 1 unit');
    expect(cellNote(frame, [0, 0])).toBe('HQ');
    expect(cellNote(frame, [3, 3])).toBe('Mine');
    expect(cellNote(frame, [10, 10])).toBe('Tower');
    expect(cellNote(frame, [8, 8])).toBe('Mine spot');
    const [x, y] = frame.void
      .flatMap((row, y) => row.map((cell, x) => ({ cell, at: [x, y] as [number, number] })))
      .find(({ cell }) => cell)!.at;
    expect(cellNote(frame, [x, y])).toBe('Void');
    expect(cellNote(frame, [6, 6])).toBe('');
  });
});
