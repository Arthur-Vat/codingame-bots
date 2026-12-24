import { useState } from 'react';
import { announcement } from './announce';
import type { Session } from './api';
import { moveSays, ownEntry, seatNamesFor } from './games/registry';

/** The Play tab's live region: the moves and the result, for a screen reader. */
export function Announcer({
  gameId,
  session,
  detail,
}: {
  gameId: string;
  session: Session | null;
  detail: string | null;
}) {
  const [held, setHeld] = useState({ session, text: '' });
  // A state adjusted while rendering, when the session changes: each change is said once.
  if (held.session !== session) {
    const before = held.session;
    let text = held.text;
    if (before === null || session === null || before.id !== session.id) text = '';
    else {
      const next = announcement(
        before,
        session,
        detail,
        seatNamesFor(gameId),
        ownEntry(moveSays, gameId),
      );
      if (next !== null) text = next;
      else if (session.turns.length < before.turns.length) text = '';
    }
    setHeld({ session, text });
  }
  return (
    <p className="visually-hidden announce" aria-live="polite" data-testid="announce">
      {held.text}
    </p>
  );
}
