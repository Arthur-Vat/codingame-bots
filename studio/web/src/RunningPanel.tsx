import type { Running } from './kept';

/** Who plays whom in a game in progress. */
export function versus(running: Running): string {
  return `${running.names[0]} against ${running.names[1]}`;
}

/** Over the board of a Play page with no session, while a game of this kind is not over. */
export function RunningPanel({
  running,
  href,
  onNewGame,
}: {
  running: Running;
  href: string;
  onNewGame: () => void;
}) {
  return (
    <div className="rewind running" role="group" aria-label="Game in progress">
      <strong>Game in progress</strong>
      <p>
        {versus(running)}, move {running.move}
      </p>
      <a className="btn primary" href={href}>
        Continue
      </a>
      <button type="button" className="btn" onClick={onNewGame}>
        New game
      </button>
    </div>
  );
}
