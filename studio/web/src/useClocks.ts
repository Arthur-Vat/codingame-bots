import { useEffect, useRef, useState } from 'react';
import type { Session } from './api';
import { initClocks, reconcile, tick, type ClockState } from './clock';
import { keptClocks } from './kept';
import { runningSeat, turnSeats } from './play';
import type { ClockSettings } from './setup';

/** How often a running clock is redrawn: often enough for tenths of a second. */
export const TICK_MS = 100;

interface Held {
  id: string;
  state: ClockState;
}

function keep({ held, settings }: { held: Held; settings: ClockSettings }) {
  keptClocks.save(held.id, { settings, state: held.state });
}

/** The least time between two writes of a running clock. */
const KEEP_EVERY_MS = 1000;

/**
 * The clocks of the human seats of a session, run by the front end. They need the clock chosen
 * in the setup dialog (`settings`; without it there are none). A clock runs while the server
 * waits for that human, also while their move is on its way, and only while this is mounted: its
 * state is kept (`studio.clock.<session>`) and taken up again where it stopped.
 */
export function useClocks(
  session: Session | null,
  settings: ClockSettings | null,
): ClockState | null {
  const [held, setHeld] = useState<Held | null>(null);
  const id = session?.id ?? null;
  const running = settings === null ? null : runningSeat(session);

  // Follow the turns: increments for new moves, and the undoing of them after a takeback. This
  // is a state adjusted while rendering (it only changes when the turns changed).
  if (session !== null && settings !== null) {
    const turns = turnSeats(session.turns);
    const before =
      held?.id === session.id ? held.state : (keptClocks.load(session.id)?.state ?? null);
    const next: Held = {
      id: session.id,
      state:
        before === null
          ? initClocks(
              settings,
              session.seats.map((seat) => seat.kind === 'human'),
              turns,
            )
          : reconcile(before, turns),
    };
    if (held === null || next.id !== held.id || next.state !== held.state) {
      setHeld(next);
    }
  }

  // Run the clock of the seat to move. The time since the last tick is counted when the clock
  // stops or changes hands, so no time is lost between a move and the next tick.
  useEffect(() => {
    if (id === null || running === null) return;
    let last = performance.now();
    const count = () => {
      const now = performance.now();
      const dt = now - last;
      last = now;
      setHeld((previous) =>
        previous === null || previous.id !== id
          ? previous
          : { id, state: tick(previous.state, dt, running).state },
      );
    };
    const timer = setInterval(count, TICK_MS);
    return () => {
      clearInterval(timer);
      count();
    };
  }, [id, running]);

  // Kept at each played turn, at most once a second while running, and when the page is hidden,
  // left, or this unmounts.
  const current = useRef<{ held: Held; settings: ClockSettings } | null>(null);
  const written = useRef<{ at: number; turns: unknown }>({ at: 0, turns: null });
  useEffect(() => {
    current.current =
      held !== null && held.id === id && settings !== null ? { held, settings } : null;
    if (current.current === null || held === null) return;
    const due = performance.now() - written.current.at >= KEEP_EVERY_MS;
    if (!due && written.current.turns === held.state.turns) return;
    written.current = { at: performance.now(), turns: held.state.turns };
    keep(current.current);
  });
  useEffect(() => {
    const flush = () => {
      if (current.current !== null) keep(current.current);
    };
    window.addEventListener('pagehide', flush);
    document.addEventListener('visibilitychange', flush);
    return () => {
      window.removeEventListener('pagehide', flush);
      document.removeEventListener('visibilitychange', flush);
      flush();
    };
  }, []);

  return held !== null && held.id === id && settings !== null ? held.state : null;
}
