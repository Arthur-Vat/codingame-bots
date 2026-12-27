import { describe, expect, it } from 'vitest';
import { KEY_CHANCE, readChance, writeChance, type SettingsStorage } from './chanceSetting';

function memory(
  initial: Record<string, string> = {},
): SettingsStorage & { data: Map<string, string> } {
  const data = new Map(Object.entries(initial));
  return {
    data,
    getItem: (key) => data.get(key) ?? null,
    setItem: (key, value) => void data.set(key, value),
  };
}

const blocked: SettingsStorage = {
  getItem: () => {
    throw new Error('blocked');
  },
  setItem: () => {
    throw new Error('blocked');
  },
};

describe('the evaluation bar’s setting', () => {
  it('is on by default, and for anything that is not a setting', () => {
    expect(readChance(memory())).toBe(true);
    expect(readChance(memory({ 'studio.board.chance': 'no' }))).toBe(true);
    expect(readChance(null)).toBe(true);
  });

  it('is written under its key and read back', () => {
    const storage = memory();
    writeChance(false, storage);
    expect(KEY_CHANCE).toBe('studio.board.chance');
    expect([...storage.data]).toEqual([['studio.board.chance', '0']]);
    expect(readChance(storage)).toBe(false);
    writeChance(true, storage);
    expect(readChance(storage)).toBe(true);
  });

  it('survives blocked storage: the default when reading, nothing thrown when writing', () => {
    expect(readChance(blocked)).toBe(true);
    expect(() => writeChance(false, blocked)).not.toThrow();
    expect(() => writeChance(false, null)).not.toThrow();
  });
});
