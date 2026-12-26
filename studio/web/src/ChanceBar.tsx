import type { CSSProperties } from 'react';
import { seatMark, type SeatNames } from './sessionView';

/**
 * Each side's chance as a whole percentage; the two make 100. Only a game that is won is said to be
 * certain: any other position keeps 1% for the side behind.
 */
export function percentages(chance: number): [number, number] {
  if (chance <= 0) return [0, 100];
  if (chance >= 1) return [100, 0];
  const first = Math.min(99, Math.max(1, Math.round(chance * 100)));
  return [first, 100 - first];
}

/**
 * The evaluation bar, against the right edge of the cells: red and blue share it as they share the
 * chances of winning, the side at the foot of the board at its foot. `chance` is the first seat's, from 0
 * to 1; without one (the start of a session, a frame of an older file) the bar is not drawn.
 */
export function ChanceBar({
  chance,
  bottom,
  names,
}: {
  chance: number | null;
  /** The seat at the foot of the board. */
  bottom: number;
  names: SeatNames;
}) {
  if (chance === null) return <div className="chance off" aria-hidden="true" />;
  const [first, second] = percentages(chance);
  const label = `${seatMark(0, names)} ${first}%, ${seatMark(1, names)} ${second}%`;
  const share = bottom === 0 ? chance : 1 - chance;
  return (
    <div
      className={`chance foot-${bottom === 0 ? 0 : 1}`}
      role="img"
      aria-label={`Chances of winning: ${label}`}
      title={label}
      style={{ '--share': `${(share * 100).toFixed(1)}%` } as CSSProperties}
      data-testid="chance"
    >
      <i />
    </div>
  );
}
