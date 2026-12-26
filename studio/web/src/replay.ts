/* A game of the history, an arena game or a file, as the session the game's page draws: the page
   shows it as it shows a game that has just been played on it. */

import type { AnalysisModel, AnalysisPlayer } from './analysis';
import type { SeatInfo, Session } from './api';

/** A game that was not played on the page: the session to draw, and where it comes from. */
export interface Replay {
  model: AnalysisModel;
  session: Session;
  /** The list the game was opened from. */
  back: { hash: string; label: string };
}

function seatOf(player: AnalysisPlayer): SeatInfo {
  return player.kind === 'human'
    ? { kind: 'human', name: player.name }
    : {
        kind: 'bot',
        name: player.name,
        release: player.name,
        mode: 'realtime',
        fixed_iters: null,
      };
}

/** The finished session of a record's model. */
export function sessionOfModel(model: AnalysisModel): Session {
  return {
    id: `${model.kind}/${model.id}`,
    game: model.game,
    seed: model.seed,
    opening_plies: 0,
    seats: [seatOf(model.players[0]), seatOf(model.players[1])],
    status: 'over',
    error: null,
    to_act: [],
    opening_turns: model.openingTurns,
    turns: model.turns,
    frames: model.frames,
    human_moves: [],
    result: model.result,
    progress: null,
  };
}
