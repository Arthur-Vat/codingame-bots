/* The evaluation bar's setting, in localStorage. Every access may fail (blocked storage, a full
   disk): a failed read gives the default, a failed write is forgotten. */

export const KEY_CHANCE = 'studio.board.chance';

/** The part of `Storage` the settings use. */
export interface SettingsStorage {
  getItem: (key: string) => string | null;
  setItem: (key: string, value: string) => void;
}

function browserStorage(): SettingsStorage | null {
  try {
    return localStorage;
  } catch {
    return null;
  }
}

/** The evaluation bar is on unless the user turned it off. */
export const DEFAULT_CHANCE = true;

export function readChance(storage: SettingsStorage | null = browserStorage()): boolean {
  try {
    const value = storage?.getItem(KEY_CHANCE);
    return value === '1' ? true : value === '0' ? false : DEFAULT_CHANCE;
  } catch {
    return DEFAULT_CHANCE;
  }
}

export function writeChance(on: boolean, storage: SettingsStorage | null = browserStorage()) {
  try {
    storage?.setItem(KEY_CHANCE, on ? '1' : '0');
  } catch {
    // Not remembered; the setting holds until the page is left.
  }
}
