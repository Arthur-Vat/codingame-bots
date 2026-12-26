/* Whether the evaluation bar is drawn: one setting for every game screen of the page (the Play tab
   stays there behind a replay), remembered in the browser. */

import { useSyncExternalStore } from 'react';
import { readChance, writeChance } from './analysisSettings';

const listeners = new Set<() => void>();
/** Read from the browser's storage the first time it is asked for. */
let current: boolean | null = null;

const subscribe = (listener: () => void) => {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
};

export const chanceOn = (): boolean => (current ??= readChance());

export function setChanceOn(on: boolean): void {
  current = on;
  writeChance(on);
  for (const listener of listeners) listener();
}

export const useChanceOn = (): boolean => useSyncExternalStore(subscribe, chanceOn);
