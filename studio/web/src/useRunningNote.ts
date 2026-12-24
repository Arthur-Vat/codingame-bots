import { useEffect } from 'react';
import type { Session } from './api';
import { forgetSession, runningNotes } from './kept';

/**
 * Announces the session the page shows while it is not over, so that the home page and the Play
 * page lead back to it; a session that is gone is forgotten.
 */
export function useRunningNote(session: Session | null, gone: string | null): void {
  const id = session?.id;
  const gameId = session?.game;
  const over = session?.status === 'over';
  const move = (session?.turns.length ?? 0) + 1;
  const [first, second] = session?.seats.map((s) => (s.kind === 'bot' ? s.release : s.name)) ?? [];
  useEffect(() => {
    if (gone !== null) {
      forgetSession(gone);
    } else if (id !== undefined && gameId !== undefined && first && second) {
      if (over) runningNotes.remove(id);
      else runningNotes.save(id, { gameId, names: [first, second], move });
    }
  }, [gone, id, gameId, over, move, first, second]);
}
