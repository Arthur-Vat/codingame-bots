import { afterEach, describe, expect, it, vi } from 'vitest';
import { memoryStorage } from './engine/testSupport';
import {
  KEPT_AGE_MS,
  KEPT_MAX,
  forgetSession,
  keptClocks,
  keptStore,
  loadDraft,
  runningGame,
  runningNotes,
  saveDraft,
} from './kept';
import { loadSetup, saveSetup } from './setupMemory';

const text = (value: unknown) => (typeof value === 'string' ? value : null);

function store(storage: Storage | undefined, clock = { now: 1000 }) {
  return keptStore(
    'test',
    text,
    () => storage,
    () => clock.now,
  );
}

describe('what the page keeps', () => {
  it('gives back what it saved, and nothing once removed', () => {
    const kept = store(memoryStorage());
    expect(kept.save('a', 'one')).toBe(true);
    expect(kept.load('a')).toBe('one');
    kept.remove('a');
    expect(kept.load('a')).toBeNull();
  });

  it('behaves as if nothing were kept when the storage is blocked', () => {
    const kept = keptStore('test', text, () => {
      throw new Error('SecurityError');
    });
    expect(kept.save('a', 'one')).toBe(false);
    expect(kept.load('a')).toBeNull();
    expect(kept.all()).toEqual([]);
    expect(() => kept.remove('a')).not.toThrow();
    expect(store(undefined).save('a', 'one')).toBe(false);
  });

  it('says so when the storage is full', () => {
    const storage = memoryStorage();
    storage.setItem = () => {
      throw new Error('QuotaExceededError');
    };
    expect(store(storage).save('a', 'one')).toBe(false);
  });

  it('ignores broken text, another version and a wrong shape', () => {
    const storage = memoryStorage();
    storage.setItem('studio.test.broken', '{');
    storage.setItem('studio.test.version', '{"v":2,"touched":1000,"state":"x"}');
    storage.setItem('studio.test.shape', '{"v":1,"touched":1000,"state":3}');
    storage.setItem('studio.test.null', 'null');
    const kept = store(storage);
    for (const id of ['broken', 'version', 'shape', 'null']) expect(kept.load(id)).toBeNull();
    expect(kept.all()).toEqual([]);
  });

  it('forgets what is older than seven days', () => {
    const clock = { now: 1000 };
    const kept = store(memoryStorage(), clock);
    kept.save('a', 'one');
    clock.now += KEPT_AGE_MS;
    expect(kept.load('a')).toBe('one');
    clock.now += 1;
    expect(kept.load('a')).toBeNull();
  });

  it('keeps the last touched five', () => {
    const clock = { now: 1000 };
    const storage = memoryStorage();
    storage.setItem('studio.other', 'left alone');
    const kept = store(storage, clock);
    for (let i = 0; i < KEPT_MAX; i++) {
      clock.now += 1;
      kept.save(`s${i}`, 'x');
    }
    clock.now += 1;
    kept.save('s0', 'again');
    clock.now += 1;
    kept.save('new', 'x');
    expect(kept.all().map((entry) => entry.id)).toEqual(['new', 's0', 's4', 's3', 's2']);
    expect(storage.getItem('studio.test.s1')).toBeNull();
    expect(storage.getItem('studio.other')).toBe('left alone');
  });
});

describe('what is kept of a game beside its session', () => {
  afterEach(() => vi.unstubAllGlobals());
  const stub = () => vi.stubGlobal('localStorage', memoryStorage());
  const clock = {
    settings: { minutes: 10, incrementSeconds: 2 },
    state: { remaining: [1000, null], turns: [0, 1], expired: null, incrementMs: 2000 },
  };

  it('the clocks as they stood, and not a broken one', () => {
    stub();
    keptClocks.save('a', clock);
    expect(keptClocks.load('a')).toEqual(clock);
    keptClocks.save('b', { ...clock, state: { ...clock.state, remaining: [-1, null] } });
    expect(keptClocks.load('b')).toBeNull();
  });

  it('the unfinished turn, for that turn only', () => {
    stub();
    saveDraft('a', '3', ['MOVE 1 2 3']);
    expect(loadDraft('a', '3')).toEqual(['MOVE 1 2 3']);
    expect(loadDraft('a', '4')).toEqual([]);
    saveDraft('a', '4', []);
    expect(loadDraft('a', '3')).toEqual([]);
  });

  it('the game in progress of each game, until the session is forgotten', () => {
    stub();
    runningNotes.save('a', { gameId: 'uttt', names: ['You', 'uttt-v001'], move: 3 });
    saveDraft('a', '2', ['x']);
    keptClocks.save('a', clock);
    expect(runningGame('uttt')?.id).toBe('a');
    expect(runningGame('ice-and-fire')).toBeNull();
    forgetSession('a');
    expect(runningGame('uttt')).toBeNull();
    expect(keptClocks.load('a')).toBeNull();
    expect(loadDraft('a', '2')).toEqual([]);
  });

  it('the choices of the setup menu, without a release that is gone', () => {
    stub();
    saveSetup('uttt', { mode: 'bots', release: 'uttt-v001', thinkIndex: 4, side: 'o' });
    expect(loadSetup('uttt', ['uttt-v001'])).toMatchObject({
      mode: 'bots',
      release: 'uttt-v001',
      thinkIndex: 4,
      side: 'o',
    });
    expect(loadSetup('uttt', ['uttt-v002']).release).toBeUndefined();
    localStorage.setItem('studio.setup.uttt', '{');
    expect(loadSetup('uttt')).toEqual({});
  });
});
