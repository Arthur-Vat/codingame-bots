/* A game of the history, an arena game or a file, at its address: it is loaded, then shown on the
   game's own screen (`replay`), with a way back to the list it came from. */

import { useMemo, type ReactNode } from 'react';
import { Redirect, StatusPanel } from './Panels';
import { sessionOfModel, type Replay } from './replay';
import { routeHash, type AnalysisKind } from './route';
import { useReplay } from './useReplay';

export function ReplayPage({
  gameId,
  kind,
  id,
  replay,
}: {
  gameId: string;
  kind: Exclude<AnalysisKind, 'session'>;
  id: string;
  replay: (replay: Replay) => ReactNode;
}) {
  const { model, error } = useReplay(kind, id);
  const session = useMemo(() => (model === null ? null : sessionOfModel(model)), [model]);
  // Back to the list the game came from: the arena games for an arena game.
  const back = {
    hash: routeHash({
      page: 'game',
      gameId,
      tab: 'history',
      set: kind === 'arena' ? 'arena' : 'mine',
    }),
    label: 'Back to history',
  };
  if (model === null || session === null) {
    return error === null ? (
      <StatusPanel text="Loading the game…" />
    ) : (
      <StatusPanel text={error} alert>
        <a className="back-link" href={back.hash}>
          {back.label}
        </a>
      </StatusPanel>
    );
  }
  // A hand-typed address with another game's id: the game belongs to its own game's page.
  if (model.game !== gameId) {
    return (
      <Redirect
        hash={routeHash({
          page: 'game',
          gameId: model.game,
          tab: 'analysis',
          board: { kind, id },
        })}
      />
    );
  }
  return replay({ model, session, back });
}
