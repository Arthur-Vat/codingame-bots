import { memo } from 'react';
import { moveLines, ownEntry } from './games/registry';

/**
 * A turn's cell of a move list: the game's plain lines, one per action, or the text as it is. Kept as
 * it is while its turn is the same: reading a frame for each turn would weigh on a long game.
 */
export const MoveText = memo(function MoveText({
  gameId,
  text,
  before,
}: {
  gameId: string;
  text: string;
  /** The frame the turn began with, when it is known. */
  before?: unknown;
}) {
  const lines = ownEntry(moveLines, gameId)?.(text, before);
  if (lines === undefined) return text;
  return (
    <span className="actions">
      {lines.map((line, index) => (
        <span key={index} className="action">
          {line}
        </span>
      ))}
    </span>
  );
});

/** The cell's title: the raw text of a turn that is written in other words. */
export const moveTitle = (gameId: string, text: string): string | undefined =>
  ownEntry(moveLines, gameId) === undefined ? undefined : text;
