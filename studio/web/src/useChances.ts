/* The evaluation bar's value from the analysis engine, for a game whose frames have none. */

import { useEffect, useMemo, useState, useSyncExternalStore } from 'react';
import type { Session } from './api';
import {
  cachedChances,
  ChanceRunner,
  engineApi,
  requestsOf,
  type Computed,
} from './chanceAnalysis';

const onVisibility = (listener: () => void) => {
  document.addEventListener('visibilitychange', listener);
  return () => document.removeEventListener('visibilitychange', listener);
};
const isVisible = () => document.visibilityState === 'visible';

/**
 * The first seat's chance in the position of `frame`, a finished `session`'s (null for no session:
 * nothing is ever asked of a game being played). The analyses run while `run` is true and the
 * browser shows the page. While a position's value is not known, the last one given stays; null
 * before the first.
 */
export function useChances(session: Session | null, frame: number, run: boolean): number | null {
  const visible = useSyncExternalStore(onVisibility, isVisible);
  // As text, so that the same game read again is not a new one.
  const text =
    session === null
      ? null
      : JSON.stringify(requestsOf(session.turns, session.opening_turns, session.frames.length));
  const requests = useMemo(
    () => (text === null ? null : (JSON.parse(text) as string[][] | null)),
    [text],
  );
  const game = session?.game ?? '';
  // The moves say which game it is: the same moves give the same values.
  const key = requests === null ? null : `${game}:${JSON.stringify(requests.at(-1))}`;

  const [computed, setComputed] = useState<Computed | null>(null);
  const [runner] = useState(() => new ChanceRunner(engineApi, setComputed));
  useEffect(() => runner.want(frame), [runner, frame]);
  useEffect(() => {
    if (!run || !visible || key === null || requests === null) return undefined;
    runner.start(key, game, requests);
    return () => runner.stop();
  }, [runner, run, visible, key, game, requests]);

  const values =
    key === null || requests === null
      ? null
      : computed?.key === key
        ? computed.values
        : cachedChances(key, requests.length);
  const value = values?.[frame] ?? null;
  const [held, setHeld] = useState<{ key: string; value: number } | null>(null);
  if (key !== null && value !== null && (held?.key !== key || held.value !== value)) {
    setHeld({ key, value });
  }
  return value ?? (held !== null && held.key === key ? held.value : null);
}
