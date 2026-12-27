import { describe, expect, it } from 'vitest';
import { announcement, ownResult } from './announce';
import type { Session } from './api';
import { moveLines, moveSays } from './games/registry';
import { listLines } from './games/ice-and-fire/turn';
import { emptyFrame } from './games/ice-and-fire/view';
import { otherGameNotes } from './history';
import { boardName, pageTitle, splitName } from './labels';

describe('listLines', () => {
  it('writes each action in plain words', () => {
    expect(listLines('MOVE 15 7 8;TRAIN 1 11 10; BUILD MINE 3 3;BUILD TOWER 4 3')).toEqual([
      'Unit 15 → 7,8',
      'L1 at 11,10',
      'Mine at 3,3',
      'Tower at 4,3',
    ]);
  });

  it('says which level moves, and from where, when it knows the board', () => {
    const start = emptyFrame();
    start.units = [{ id: 15, owner: 0, level: 2, x: 7, y: 7 }];
    expect(listLines('MOVE 15 7 8;MOVE 16 1 1', start)).toEqual(['L2 7,7 → 7,8', 'Unit 16 → 1,1']);
  });

  it('says "No action" for a turn that does nothing', () => {
    expect(listLines('WAIT')).toEqual(['No action']);
    expect(listLines('WAIT;MSG hello;')).toEqual(['No action']);
    expect(listLines('')).toEqual(['No action']);
  });

  it('shows what it cannot read as it is', () => {
    expect(listLines('MOVE 1 x 2;hop')).toEqual(['MOVE 1 x 2', 'hop']);
  });

  it('is only for A Code of Ice and Fire; only Ultimate Tic-Tac-Toe says its moves', () => {
    expect(Object.keys(moveLines)).toEqual(['ice-and-fire']);
    expect(Object.keys(moveSays)).toEqual(['uttt']);
  });
});

describe('splitName', () => {
  it('cuts at the last "-"', () => {
    expect(splitName('ice-and-fire-v047')).toEqual(['ice-and-fire', '-v047']);
    expect(splitName('Player 1')).toEqual(['Player 1', '']);
    expect(splitName('-x')).toEqual(['-x', '']);
  });
});

describe('titles', () => {
  const uttt = { name: 'Ultimate Tic-Tac-Toe', analysis: true };
  const iaf = { name: 'A Code of Ice and Fire', analysis: false };

  it('names the board after a game by its engine', () => {
    expect([boardName(uttt), boardName(iaf), boardName(null)]).toEqual([
      'Analysis board',
      'Replay',
      'Analysis board',
    ]);
  });

  it('names every page', () => {
    expect(pageTitle({ page: 'home' }, null)).toBe('studio');
    expect(pageTitle({ page: 'game', gameId: 'uttt', tab: 'play', sessionId: null }, uttt)).toBe(
      'Ultimate Tic-Tac-Toe · studio',
    );
    expect(pageTitle({ page: 'game', gameId: 'x', tab: 'history', set: 'mine' }, iaf)).toBe(
      'History · A Code of Ice and Fire · studio',
    );
    const board = { kind: 'saved', id: 'a' } as const;
    expect(pageTitle({ page: 'game', gameId: 'x', tab: 'analysis', board }, iaf)).toBe(
      'Replay · A Code of Ice and Fire · studio',
    );
  });
});

describe('otherGameNotes', () => {
  const games = [
    { id: 'uttt', name: 'Ultimate Tic-Tac-Toe' },
    { id: 'ice-and-fire', name: 'A Code of Ice and Fire' },
  ];
  const summary = (counts: Record<string, { imported: number; duplicates: number }>) => ({
    imported: 0,
    duplicates: 0,
    refused: [],
    games: counts,
  });

  it('is empty when every game is of this page', () => {
    expect(
      otherGameNotes(summary({ uttt: { imported: 2, duplicates: 0 } }), 'uttt', games),
    ).toEqual([]);
    expect(
      otherGameNotes(summary({ nope: { imported: 1, duplicates: 0 } }), 'uttt', games),
    ).toEqual([]);
  });

  it('has one part per game', () => {
    const counts = {
      'ice-and-fire': { imported: 1, duplicates: 2 },
      uttt: { imported: 2, duplicates: 0 },
    };
    expect(otherGameNotes(summary(counts), 'uttt', games)).toEqual([
      { gameId: 'uttt', text: 'Imported 2 games of Ultimate Tic-Tac-Toe' },
      {
        gameId: 'ice-and-fire',
        text: 'Imported 1 game of A Code of Ice and Fire, 2 games of A Code of Ice and Fire already there',
      },
    ]);
  });
});

describe('announcement', () => {
  const session = (patch: Partial<Session>): Session => ({
    id: 'a',
    game: 'uttt',
    seed: 1,
    opening_plies: 0,
    seats: [
      { kind: 'human', name: 'You' },
      { kind: 'human', name: 'Too' },
    ],
    status: 'waiting_human',
    error: null,
    to_act: [1],
    opening_turns: 0,
    turns: [],
    frames: [],
    human_moves: [],
    result: null,
    progress: null,
    ...patch,
  });
  const turns = [[{ seat: 0, lines: ['3 4'], ms: 0 }]];
  const says = moveSays['uttt'];

  it('says the move and who is next', () => {
    expect(announcement(session({}), session({ turns }), null, ['X', 'O'], says)).toBe(
      'X played 3 4. O to move.',
    );
  });

  it('says the result once, and nothing of another session or a takeback', () => {
    const over = session({
      turns,
      status: 'over',
      result: { winner: 0, end: { kind: 'finished' } },
    });
    expect(announcement(session({}), over, null, ['X', 'O'], says)).toBe('X wins.');
    expect(announcement(over, over, null, ['X', 'O'], says)).toBeNull();
    expect(announcement(session({ turns }), session({}), null, ['X', 'O'], says)).toBeNull();
    expect(announcement(session({ id: 'b' }), over, null, ['X', 'O'], says)).toBeNull();
  });

  it('knows whose side the human is on', () => {
    const seats: Session['seats'] = [
      { kind: 'human', name: 'You' },
      { kind: 'bot', name: 'b', release: 'b', mode: 'fixed', fixed_iters: 1 },
    ];
    const end = { kind: 'finished' } as const;
    expect(ownResult({ seats, result: { winner: 0, end } })).toBe('You won');
    expect(ownResult({ seats, result: { winner: 1, end } })).toBe('You lost');
    expect(ownResult({ seats, result: { winner: null, end } })).toBeNull();
  });
});
