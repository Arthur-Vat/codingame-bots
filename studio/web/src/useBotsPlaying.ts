/* Whether bots play each other in this page: they think on real time, and an analysis beside them
   would slow them down. Such a game goes on behind a replay, or once another page is shown. */

import { useEffect, useSyncExternalStore } from 'react';
import { ApiError, getSession, type Session } from './api';
import { sessionMode } from './play';

const listeners = new Set<() => void>();
/** The games of two bots that this page started or showed, and that are not known to be over. */
const going = new Set<string>();

const subscribe = (listener: () => void) => {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
};
const isGoing = () => going.size > 0;

function note(id: string, on: boolean): void {
  if (going.has(id) === on) return;
  if (on) going.add(id);
  else going.delete(id);
  for (const listener of listeners) listener();
}

const goesOn = ({ status }: Session) => status !== 'over' && status !== 'failed';

/** Takes note of the session a game's page shows. */
export function useNoteOfBots(session: Session | null): void {
  const id = session !== null && sessionMode(session) === 'bots' ? session.id : null;
  const on = session !== null && goesOn(session);
  useEffect(() => {
    if (id !== null) note(id, on);
  }, [id, on]);
}

const CHECK_MS = 1000;

/**
 * True while bots play each other. With `watch`, the games are asked for until they end: the page
 * that showed them may be gone.
 */
export function useBotsPlaying(watch: boolean): boolean {
  const playing = useSyncExternalStore(subscribe, isGoing);
  useEffect(() => {
    if (!watch || !playing) return undefined;
    const timer = setInterval(() => {
      for (const id of going) {
        getSession(id).then(
          (session) => note(id, goesOn(session)),
          // Forgotten by the server: a new game took its place. Anything else is asked again.
          (error: unknown) => note(id, !(error instanceof ApiError && error.status === 404)),
        );
      }
    }, CHECK_MS);
    return () => clearInterval(timer);
  }, [watch, playing]);
  return playing;
}
