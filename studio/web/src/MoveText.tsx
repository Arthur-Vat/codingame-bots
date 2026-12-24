import { moveLines, ownEntry } from './games/registry';

/** A turn's cell of a move list: the game's plain lines, one per action, or the text as it is. */
export function MoveText({ gameId, text }: { gameId: string; text: string }) {
  const lines = ownEntry(moveLines, gameId)?.(text);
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
}

/** The cell's title: the raw text of a turn that is written in other words. */
export const moveTitle = (gameId: string, text: string): string | undefined =>
  ownEntry(moveLines, gameId) === undefined ? undefined : text;
