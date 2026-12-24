/* What a screen reader is told on the Play tab, as a pure function of the session before and after. */

import type { Session } from './api';
import { resultText, seatMark, turnText, type SeatNames } from './sessionView';

/** "You won" or "You lost" in a game of one human against a bot that has a winner, else null. */
export function ownResult(session: Pick<Session, 'seats' | 'result'>): string | null {
  const winner = session.result?.winner;
  const humans = session.seats.flatMap((seat, index) => (seat.kind === 'human' ? [index] : []));
  if (winner === null || winner === undefined || humans.length !== 1) return null;
  if (session.seats.length !== 2) return null;
  return winner === humans[0] ? 'You won' : 'You lost';
}

/**
 * What to say when `before` became `after`: the last turn played (in the game's words, `says`) and
 * whose turn it is, then the result when the game has just ended. Null for no news: another
 * session, a takeback or a game of two bots still going on.
 */
export function announcement(
  before: Session,
  after: Session,
  detail: string | null,
  names: SeatNames,
  says: ((text: string) => string | null) | undefined,
): string | null {
  if (before.id !== after.id) return null;
  const bots = after.seats.filter((seat) => seat.kind === 'bot').length;
  const ended = after.result !== null && before.result === null;
  const parts: string[] = [];
  if (says !== undefined && bots < 2 && after.turns.length > before.turns.length) {
    const turn = after.turns[after.turns.length - 1] ?? [];
    const said = says(turnText(turn));
    const seat = turn[0]?.seat;
    if (said !== null && seat !== undefined && !ended) {
      parts.push(`${seatMark(seat, names)} ${said}.`);
      const next = after.status === 'waiting_human' ? after.to_act[0] : undefined;
      if (next !== undefined) {
        parts.push(bots === 1 ? 'Your turn.' : `${seatMark(next, names)} to move.`);
      }
    }
  }
  if (ended && after.result !== null) {
    const { winner } = after.result;
    const own = ownResult(after);
    if (own !== null) parts.push(`${own}.`);
    parts.push(winner === null ? 'Draw.' : `${seatMark(winner, names)} wins.`);
    const reason = resultText(after.result, after.seats, detail, names).detail;
    if (reason !== '') parts.push(reason.endsWith('.') ? reason : `${reason}.`);
  }
  return parts.length === 0 ? null : parts.join(' ');
}
