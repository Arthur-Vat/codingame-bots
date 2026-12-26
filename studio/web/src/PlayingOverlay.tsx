import type { ReactNode } from 'react';

/**
 * Over the board while two bots play, of whose game nothing is shown: the two sides facing each
 * other, a light going from one to the other, and how far the game is.
 */
export function PlayingOverlay({
  sides,
  progress,
}: {
  /** The picture of each seat. */
  sides: readonly [ReactNode, ReactNode];
  /** "Turn 12 of 100". */
  progress: string;
}) {
  return (
    <div className="playing" role="status" aria-label="The bots are playing" data-testid="playing">
      <div className="playing-card" aria-hidden="true">
        <span className="duel">
          {sides[0]}
          <span className="duel-line">
            <i />
          </span>
          {sides[1]}
        </span>
        <small>{progress}</small>
      </div>
    </div>
  );
}
