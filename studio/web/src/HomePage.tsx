import { createElement, useSyncExternalStore } from 'react';
import { thumbFor } from './games/registry';
import type { GamesState } from './hooks';
import { HOME_HEADING, SERVER_HINT, botSummary } from './home';
import { runningGame } from './kept';
import { offlineState, onOfflineState, type OfflineState } from './offline';
import { routeHash } from './route';
import { versus } from './RunningPanel';
import { defaultRelease } from './setup';

/** The notice shown in place of the content when the server does not answer. */
export function ServerNotice({ message }: { message?: string }) {
  return (
    <section className="panel notice" role="alert">
      <h2>The server is not running</h2>
      <p>{SERVER_HINT}</p>
      <p className="hint">The page connects by itself as soon as the server answers.</p>
      {message && <p className="hint">{message}</p>}
    </section>
  );
}

const OFFLINE_NOTE: Record<OfflineState, string> = {
  none: '',
  saving: 'Saving the games for offline play…',
  ready: 'Ready to play offline',
};

/** At the foot of the page: whether the site is kept in this browser for offline play. */
function OfflineNote() {
  const offline = useSyncExternalStore(onOfflineState, offlineState);
  return <span role="status">{OFFLINE_NOTE[offline]}</span>;
}

export function HomePage({ state }: { state: GamesState }) {
  const { games, error } = state;
  return (
    <main className="wrap">
      <div className="home-head">
        <h1>{HOME_HEADING}</h1>
      </div>
      {error ? (
        error.unreachable ? (
          <ServerNotice />
        ) : (
          <section className="panel notice" role="alert">
            <h2>The games could not be loaded</h2>
            <p>{error.message}</p>
            <button type="button" className="btn" onClick={state.retry}>
              Try again
            </button>
          </section>
        )
      ) : games === null ? (
        <p className="hint">Loading the games…</p>
      ) : (
        <div className="cards">
          {games.map((game) => {
            // A game in progress is one click away, and says so.
            const running = runningGame(game.id);
            const href = routeHash({
              page: 'game',
              gameId: game.id,
              tab: 'play',
              sessionId: running?.id ?? null,
            });
            return (
              <a key={game.id} className="card live" href={href}>
                <div className="thumb">{createElement(thumbFor(game.id))}</div>
                <h2>{game.name}</h2>
                {running !== null && (
                  <p className="card-running">
                    <strong>Game in progress</strong> {versus(running.state)}
                  </p>
                )}
                <div className="meta">
                  <span>{botSummary(game.releases.length, game.baselines.length)}</span>
                  {game.releases.length > 0 && <span>Latest: {defaultRelease(game.releases)}</span>}
                </div>
              </a>
            );
          })}
        </div>
      )}
      <footer className="home-foot">
        <a href="THIRD-PARTY-NOTICES.txt" target="_blank" rel="noopener">
          Licenses
        </a>
        <OfflineNote />
      </footer>
    </main>
  );
}
