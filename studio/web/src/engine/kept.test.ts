/* A reload of the page is a second engine over the same storage. */

import { describe, expect, it } from 'vitest';
import { keptSessions } from './kept';
import type { Engine } from './routes';
import {
  firstLegalMove,
  memoryStorage,
  request,
  scriptedFactory,
  testEngine,
  until,
  type Script,
} from './testSupport';

const legal: Script = async (input) => [firstLegalMove(input)];
const human = { kind: 'human', name: 'me' };
const bot = (mode: 'fixed' | 'realtime') => ({
  kind: 'bot',
  release: 'uttt-v001',
  think_ms: 100,
  mode,
});

interface View {
  status: string;
  error: string | null;
  turns: { seat: number; lines: string[] }[][];
  result: unknown;
  seats: { fixed_iters?: number | null }[];
}

async function start(engine: Engine, ...seats: unknown[]): Promise<string> {
  const body = { game: 'uttt', seed: 11, opening_plies: 0, seats };
  const created = await request(engine, 'POST', '/api/sessions', body);
  expect(created.status).toBe(200);
  return (created.body as { id: string }).id;
}

const read = async (engine: Engine, id: string) => request(engine, 'GET', `/api/sessions/${id}`);
const view = async (engine: Engine, id: string) => (await read(engine, id)).body as View;
const untilStatus = (engine: Engine, id: string, status: string) =>
  until(
    () => view(engine, id),
    (current) => current.status === status,
  );
const move = (engine: Engine, id: string, seat: number, index = 0) =>
  request(engine, 'POST', `/api/sessions/${id}/move`, { seat, index });

function kept() {
  const storage = memoryStorage();
  return { storage, keeper: keptSessions(() => storage) };
}

describe('a game is found again after a reload', () => {
  it('between two people, at once, turn for turn', async () => {
    const { keeper } = kept();
    const first = (await testEngine({ kept: keeper })).engine;
    const id = await start(first, human, human);
    await move(first, id, 0);
    await move(first, id, 1);
    const before = await view(first, id);
    const again = (await testEngine({ kept: keeper })).engine;
    expect(await view(again, id)).toEqual(before);
    await move(again, id, 0);
    expect((await view(again, id)).turns).toHaveLength(3);
  });

  it('against a bot, which answers again with the same iterations, not measured anew', async () => {
    const { keeper } = kept();
    const one = scriptedFactory([legal]);
    const first = (await testEngine({ kept: keeper, makeBot: one.factory })).engine;
    const id = await start(first, human, bot('fixed'));
    await untilStatus(first, id, 'waiting_human');
    await move(first, id, 0);
    const before = await untilStatus(first, id, 'waiting_human');
    // The page is left.
    first.sessions.flush();
    const two = scriptedFactory([legal]);
    const again = (
      await testEngine({
        kept: keeper,
        makeBot: two.factory,
        measure: async () => {
          throw new Error('measured again');
        },
      })
    ).engine;
    expect((await view(again, id)).status).toBe('rewinding');
    const restored = await untilStatus(again, id, 'waiting_human');
    expect(restored.turns).toEqual(before.turns);
    expect(restored.seats[1]?.fixed_iters).toBe(before.seats[1]?.fixed_iters);
    expect(two.envs[0]).toEqual(one.envs[0]);
  });

  it('between two bots in real time, keeping the recorded answers', async () => {
    const { keeper } = kept();
    let hold = false;
    const slow: Script = async (input) => (hold ? new Promise(() => {}) : [firstLegalMove(input)]);
    let asked = 0;
    const stopping: Script = async (input) => {
      if (++asked === 3) hold = true;
      return slow(input, 1, 0);
    };
    const one = scriptedFactory([slow, stopping]);
    const first = (await testEngine({ kept: keeper, makeBot: one.factory })).engine;
    const id = await start(first, bot('realtime'), bot('realtime'));
    const before = await until(
      () => view(first, id),
      (current) => current.turns.length >= 5,
    );
    first.sessions.flush();
    // They answer something else the second time.
    const other: Script = async (input) => [input.split('\n')[3] ?? firstLegalMove(input)];
    const two = scriptedFactory([other, other]);
    const again = (await testEngine({ kept: keeper, makeBot: two.factory })).engine;
    const after = await until(
      () => view(again, id),
      (current) => current.status === 'over',
    );
    expect(after.turns.slice(0, before.turns.length)).toEqual(before.turns);
  });

  it('finished, over at once and without its bots', async () => {
    const { keeper } = kept();
    const first = (await testEngine({ kept: keeper, makeBot: scriptedFactory([legal]).factory }))
      .engine;
    const id = await start(first, human, bot('fixed'));
    await untilStatus(first, id, 'waiting_human');
    await request(first, 'POST', `/api/sessions/${id}/end`, { seat: 0, reason: 'resign' });
    const before = await view(first, id);
    const two = scriptedFactory([]);
    const again = (await testEngine({ kept: keeper, makeBot: two.factory })).engine;
    expect(await view(again, id)).toEqual(before);
    expect(two.envs).toHaveLength(0);
  });

  it('is not restored from a turn the rules refuse, or from a wrong shape', async () => {
    const { keeper, storage } = kept();
    const first = (await testEngine({ kept: keeper })).engine;
    const id = await start(first, human, human);
    await move(first, id, 0);
    const state = keeper.load(id)!;
    state.turns[0]![0]!.lines = ['9 9'];
    keeper.save(id, state);
    const gone = { error: 'This game is no longer in this browser.' };
    const refused = await read((await testEngine({ kept: keeper })).engine, id);
    expect([refused.status, refused.body]).toEqual([404, gone]);
    storage.setItem(`studio.session.${id}`, '{"v":1,"touched":0,"state":{}}');
    expect((await read((await testEngine({ kept: keeper })).engine, id)).status).toBe(404);
  });

  it('is gone once deleted, also after a reload', async () => {
    const { keeper } = kept();
    const first = (await testEngine({ kept: keeper })).engine;
    const id = await start(first, human, human);
    const second = (await testEngine({ kept: keeper })).engine;
    expect((await request(second, 'DELETE', `/api/sessions/${id}`)).status).toBe(200);
    expect(keeper.load(id)).toBeNull();
    expect((await request(second, 'DELETE', `/api/sessions/${id}`)).status).toBe(404);
  });

  it('tells the page while a game in progress cannot be kept', async () => {
    const { keeper, storage } = kept();
    const seen: boolean[] = [];
    const { engine } = await testEngine({ kept: keeper, onUnkept: (u) => seen.push(u) });
    const id = await start(engine, human, human);
    expect(seen.at(-1)).toBe(false);
    storage.setItem = () => {
      throw new Error('full');
    };
    await move(engine, id, 0);
    expect(seen.at(-1)).toBe(true);
    await request(engine, 'POST', `/api/sessions/${id}/end`, { seat: 1, reason: 'resign' });
    expect(seen.at(-1)).toBe(false);
  });
});

describe('a session that failed is tried again', () => {
  it('from all its turns, also between bots in real time', async () => {
    const broken: string[] = ['uttt-v001'];
    for (const mode of ['fixed', 'realtime'] as const) {
      const { factory } = scriptedFactory([legal, legal]);
      broken[0] = 'uttt-v001';
      const { engine } = await testEngine({ makeBot: factory, broken });
      const id = await start(engine, human, bot(mode));
      await untilStatus(engine, id, 'failed');
      broken.length = 1;
      broken[0] = 'none';
      const retried = await request(engine, 'POST', `/api/sessions/${id}/takeback`, { turns: 0 });
      expect(retried.status).toBe(200);
      await untilStatus(engine, id, 'waiting_human');
    }
  });
});
