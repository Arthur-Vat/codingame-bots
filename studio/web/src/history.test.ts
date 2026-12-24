import { describe, expect, it } from 'vitest';
import { ApiError, type HistoryEntry } from './api';
import {
  ARENA_NOTE,
  arenaEmptyText,
  droppedText,
  emptyText,
  faultTag,
  filtersActive,
  historyQuery,
  importFiles,
  NO_FILTERS,
  RESULT_OPTIONS,
  resultOptionsFor,
  parseRecordText,
  releaseOptions,
  resultSymbol,
  sourceTag,
  summaryText,
} from './history';

const entry = (patch: Partial<HistoryEntry> = {}): HistoryEntry => ({
  id: 'uttt-1-abc',
  game: 'uttt',
  unix_time: 1_760_000_000,
  players: ['uttt-v010', 'uttt-v009'],
  winner: 0,
  end: 'finished',
  turns: 41,
  source: 'arena match',
  ...patch,
});

describe('historyQuery', () => {
  it('always names the game', () => {
    expect(historyQuery(NO_FILTERS, 'uttt')).toBe('?game=uttt');
    expect(filtersActive(NO_FILTERS)).toBe(false);
  });

  it('maps each filter to the server parameter', () => {
    const query = (patch: Partial<typeof NO_FILTERS>) =>
      historyQuery({ ...NO_FILTERS, ...patch }, 'uttt');
    expect(query({ release: 'uttt-v009' })).toBe('?game=uttt&release=uttt-v009');
    expect(query({ result: 'x' })).toBe('?game=uttt&result=x');
    expect(query({ result: 'o' })).toBe('?game=uttt&result=o');
    expect(query({ result: 'draw' })).toBe('?game=uttt&result=draw');
    expect(query({ result: 'unfinished' })).toBe('?game=uttt&result=unfinished');
    expect(query({ result: 'fault' })).toBe('?game=uttt&result=fault');
    expect(query({ source: 'studio' })).toBe('?game=uttt&source=studio');
    expect(query({ source: 'arena' })).toBe('?game=uttt&source=arena');
    expect(query({ from: '2026-10-01' })).toBe('?game=uttt&from=2026-10-01');
    expect(query({ to: '2026-10-10' })).toBe('?game=uttt&to=2026-10-10');
  });

  it('joins several filters and encodes the values', () => {
    const query = historyQuery(
      {
        release: 'my bot&co',
        result: 'fault',
        source: 'arena',
        from: '2026-10-01',
        to: '2026-10-10',
      },
      'uttt',
    );
    const params = new URLSearchParams(query);
    expect(query.startsWith('?')).toBe(true);
    expect(params.get('game')).toBe('uttt');
    expect(params.get('release')).toBe('my bot&co');
    expect(params.get('result')).toBe('fault');
    expect(params.get('source')).toBe('arena');
    expect(params.get('from')).toBe('2026-10-01');
    expect(params.get('to')).toBe('2026-10-10');
    expect(query).not.toContain('&co');
    expect(filtersActive({ ...NO_FILTERS, from: '2026-10-01' })).toBe(true);
  });

  it('encodes a game id that is not a plain word', () => {
    const query = historyQuery(NO_FILTERS, 'a b&c=d');
    expect(query).toBe('?game=a+b%26c%3Dd');
    expect(new URLSearchParams(query).get('game')).toBe('a b&c=d');
  });
});

describe('table cells', () => {
  it('writes the result', () => {
    expect(resultSymbol(entry({ winner: 0 }))).toBe('1–0');
    expect(resultSymbol(entry({ winner: 1 }))).toBe('0–1');
    expect(resultSymbol(entry({ winner: null }))).toBe('½–½');
    expect(resultSymbol(entry({ winner: null, end: 'aborted' }))).toBe('—');
    expect(resultSymbol(entry({ winner: 1, end: 'timeout' }))).toBe('0–1');
  });

  it('tags the faults only', () => {
    expect(faultTag(entry({ end: 'timeout' }))).toBe('timeout');
    expect(faultTag(entry({ end: 'crash' }))).toBe('crash');
    expect(faultTag(entry({ end: 'invalid' }))).toBe('invalid');
    expect(faultTag(entry({ end: 'finished' }))).toBeNull();
    expect(faultTag(entry({ end: 'resigned' }))).toBeNull();
    expect(faultTag(entry({ end: 'aborted' }))).toBeNull();
  });

  it('shortens the source', () => {
    expect(sourceTag('studio')).toBe('studio');
    expect(sourceTag('arena match')).toBe('arena');
    expect(sourceTag('arena sprt')).toBe('arena');
    expect(sourceTag('something else')).toBe('something else');
  });

  it('says why the table is empty', () => {
    expect(emptyText(true)).toBe('No saved game matches these filters.');
    expect(emptyText(false)).toContain('No saved games yet');
  });

  it('says why the arena games are empty, and what is left out', () => {
    expect(arenaEmptyText(false)).toBe('No arena games published yet.');
    expect(arenaEmptyText(true)).toBe('No saved game matches these filters.');
    expect(ARENA_NOTE).toBe('Bot games played on GitHub (SPRT and league samples).');
    expect(droppedText(0)).toBeNull();
    expect(droppedText(1)).toBe('1 entry of the published index is not valid and not listed.');
    expect(droppedText(3)).toBe('3 entries of the published index are not valid and not listed.');
  });
});

describe('releaseOptions', () => {
  const games = [
    {
      id: 'uttt',
      name: 'U',
      releases: ['uttt-v010', 'uttt-v009', 'uttt-v010'],
      baselines: ['uttt-greedy', 'uttt-random'],
      analysis: true,
      human_play: true,
    },
    {
      id: 'other',
      name: 'O',
      releases: ['uttt-v009', 'other-v001'],
      baselines: [],
      analysis: false,
      human_play: true,
    },
  ];

  it('lists the releases of the game only, once each, then its baseline bots', () => {
    expect(releaseOptions(games, 'uttt')).toEqual([
      'uttt-v010',
      'uttt-v009',
      'uttt-greedy',
      'uttt-random',
    ]);
    expect(releaseOptions(games, 'other')).toEqual(['uttt-v009', 'other-v001']);
  });

  it('lists none for an unknown game or before the games are loaded', () => {
    expect(releaseOptions(games, 'nope')).toEqual([]);
    expect(releaseOptions(null, 'uttt')).toEqual([]);
  });
});

describe('parseRecordText', () => {
  it('accepts a JSON object', () => {
    expect(parseRecordText('{"format":1}')).toEqual({
      record: { format: 1 },
      text: '{"format":1}',
    });
  });

  it('keeps the text of the file as it is, big seeds and CRLF included', () => {
    const text = '{\r\n  "seed": 18446744073709551557,\r\n  "bot_seed": 9007199254740993\r\n}\r\n';
    const parsed = parseRecordText(text);
    expect(parsed).toMatchObject({ text });
  });

  it('refuses what is not a JSON object', () => {
    expect(parseRecordText(null)).toEqual({ reason: 'the file cannot be read' });
    expect(parseRecordText('PK\u0003\u0004 zipped')).toEqual({ reason: 'not a JSON file' });
    expect(parseRecordText('')).toEqual({ reason: 'not a JSON file' });
    for (const text of ['[1]', '3', 'null', '"x"']) {
      expect(parseRecordText(text)).toEqual({
        reason: 'not a game record (the JSON is not an object)',
      });
    }
  });
});

describe('importFiles', () => {
  it('counts what was imported, what was there already, and what was refused', async () => {
    const saved: unknown[] = [];
    const summary = await importFiles(
      [
        { name: 'new.json', text: '{"seed":1}' },
        { name: 'again.json', text: '{"seed":2}' },
        { name: 'bad.json', text: '{"seed":3}' },
        { name: 'zip.json', text: 'not json' },
      ],
      async (text) => {
        saved.push(text);
        const seed = (JSON.parse(text) as { seed: number }).seed;
        if (seed === 3)
          throw new ApiError('the record does not replay: turn 5 is not legal', false);
        return { id: `id-${seed}`, duplicate: seed === 2 };
      },
    );
    expect(summary).toEqual({
      games: {},
      imported: 1,
      duplicates: 1,
      refused: [
        { name: 'bad.json', reason: 'the record does not replay: turn 5 is not legal' },
        { name: 'zip.json', reason: 'not a JSON file' },
      ],
    });
    // A file that is not JSON never reaches the server.
    expect(saved).toEqual(['{"seed":1}', '{"seed":2}', '{"seed":3}']);
    expect(summaryText(summary)).toBe('Imported 1, 1 already there, 2 refused');
  });

  it('says it for no file at all, and for every file refused', async () => {
    expect(summaryText(await importFiles([], async () => ({ id: 'x', duplicate: false })))).toBe(
      'Imported 0, 0 already there, 0 refused',
    );
    const summary = await importFiles([{ name: 'a', text: '{' }], async () => {
      throw new Error('unreachable');
    });
    expect(summaryText(summary)).toBe('Imported 0, 0 already there, 1 refused');
  });

  it('reads the reason of a failure that is not an Error', async () => {
    const summary = await importFiles([{ name: 'a', text: '{}' }], () => Promise.reject('no'));
    expect(summary.refused).toEqual([{ name: 'a', reason: 'no' }]);
  });

  it('sends the text of each file as it was validated, seeds beyond 2^53 included', async () => {
    const texts = [
      '{"seed":18446744073709551557,"players":[{"bot_seed":9007199254740993},{"bot_seed":null}]}',
      '{\r\n  "seed": 18446744073709551615,\r\n  "other": -1.5\r\n}\r\n',
      '{"seed":0}',
      '{"seed":9007199254740992}',
    ];
    const sent: string[] = [];
    const summary = await importFiles(
      texts.map((text, index) => ({ name: `f${index}`, text })),
      async (text) => {
        sent.push(text);
        return { id: `id-${sent.length}`, duplicate: false };
      },
    );
    expect(summary.imported).toBe(4);
    expect(sent).toEqual(texts);
  });

  it('saves the files one after the other', async () => {
    const order: string[] = [];
    await importFiles(
      [
        { name: 'a', text: '{"n":1}' },
        { name: 'b', text: '{"n":2}' },
      ],
      async (text) => {
        const n = (JSON.parse(text) as { n: number }).n;
        order.push(`start ${n}`);
        await Promise.resolve();
        order.push(`end ${n}`);
        return { id: String(n), duplicate: false };
      },
    );
    expect(order).toEqual(['start 1', 'end 1', 'start 2', 'end 2']);
  });
});

describe('resultOptionsFor', () => {
  it('writes the wins with the names of the seats, and keeps the values and the rest', () => {
    const options = resultOptionsFor(['Red', 'Blue']);
    expect(options.map((option) => option.value)).toEqual(RESULT_OPTIONS.map((o) => o.value));
    expect(options.find((option) => option.value === 'x')?.label).toBe('Red wins');
    expect(options.find((option) => option.value === 'o')?.label).toBe('Blue wins');
    expect(options.find((option) => option.value === 'draw')?.label).toBe('Draw');
    expect(resultOptionsFor(['X', 'O'])).toEqual(RESULT_OPTIONS);
  });
});
