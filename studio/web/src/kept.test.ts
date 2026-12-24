import { describe, expect, it } from 'vitest';
import { memoryStorage } from './engine/testSupport';
import { KEPT_AGE_MS, KEPT_MAX, keptStore } from './kept';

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
