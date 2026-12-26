//! The interface a game implements to plug into the studio
//! ([ADR 0025](../../../docs/adr/0025-studio.md)).
//!
//! An adapter holds no rules of its own. A position is rebuilt by replaying
//! the game's referee, and a human's legal moves come from the referee's turn
//! input for that seat. The adapter only translates between the referee's
//! text protocol and the JSON the board renderer and the move picker use.

use cg_arena::live::{LiveGame, ReplayError};
use cg_arena::record::RecordedAnswer;
use cg_arena::referee::{GameSetup, Referee};
use serde::Serialize;
use std::fmt;

/// Which game an adapter is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameInfo {
    /// The game's folder name, for example `uttt`. Records name their game
    /// with it.
    pub id: &'static str,
    /// The name shown to the user.
    pub name: &'static str,
}

/// One move a human can choose, as the front end shows it and the server
/// plays it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HumanMove {
    /// The move as the board renderer understands it, for example a cell.
    pub action: serde_json::Value,
    /// The answer lines to send the referee when the move is chosen.
    pub lines: Vec<String>,
}

/// Why [`StudioGame::preview`] gave no preview.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PreviewError {
    /// The turns played break the rules: a broken record, with the index of
    /// the turn.
    Broken(ReplayError),
    /// The position does not allow the request: not this seat's turn, the game
    /// is over, or the game has no preview. A conflict with the game, not a
    /// malformed request.
    NotAllowed(String),
    /// The answer cannot be read, so the game would be lost for it.
    BadAnswer(String),
}

impl fmt::Display for PreviewError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PreviewError::Broken(error) => write!(f, "{error}"),
            PreviewError::NotAllowed(message) | PreviewError::BadAnswer(message) => {
                write!(f, "{message}")
            }
        }
    }
}

impl std::error::Error for PreviewError {}

/// What a game gives the studio.
pub trait StudioGame: Send + Sync {
    /// Which game this is.
    fn info(&self) -> GameInfo;

    /// A fresh referee for this setup.
    fn new_referee(&self, setup: &GameSetup) -> Box<dyn Referee>;

    /// How many leading turns the referee imposes (an opening). The server
    /// plays them itself, and no human is asked for them. 0 for a game
    /// without one.
    fn opening_turns(&self, setup: &GameSetup) -> usize;

    /// What the board renderer draws: frame 0 is the start, then one frame
    /// per step. Turn-based games have one step per turn; a game whose turn
    /// has several steps returns several frames for it.
    ///
    /// The imposed turns ([`opening_turns`](StudioGame::opening_turns)) are
    /// part of the start: frame 0 is the position after them, and frame `i`
    /// shows `turns[..opening + i]`. The frames of a game with fewer turns
    /// than its opening are just frame 0.
    ///
    /// Fails, with the index of the turn, when the turns break the rules.
    /// `ReplayError::turn` counts all the turns, the opening's included.
    /// There is no frame for a turn inside the opening: a caller shows
    /// frame 0 of a fresh game (`frames(setup, &[])`) in that case.
    fn frames(
        &self,
        setup: &GameSetup,
        turns: &[Vec<RecordedAnswer>],
    ) -> Result<Vec<serde_json::Value>, ReplayError>;

    /// The [`frames`](StudioGame::frames) from frame `from` on, for a caller
    /// that holds the earlier ones: they do not change as turns are added.
    /// Every turn is still judged. A game whose frames are costly to make
    /// makes only those asked for.
    fn frames_from(
        &self,
        setup: &GameSetup,
        turns: &[Vec<RecordedAnswer>],
        from: usize,
    ) -> Result<Vec<serde_json::Value>, ReplayError> {
        let mut frames = self.frames(setup, turns)?;
        Ok(frames.split_off(from.min(frames.len())))
    }

    /// The [`frames`](StudioGame::frames) of a game that is over: as many, in the
    /// same order, which may also tell what nobody is told while it is played,
    /// such as who is ahead.
    fn frames_once_over(
        &self,
        setup: &GameSetup,
        turns: &[Vec<RecordedAnswer>],
    ) -> Result<Vec<serde_json::Value>, ReplayError> {
        self.frames(setup, turns)
    }

    /// The moves a human in `seat` may play after `turns`, built from the
    /// referee's turn input for that seat. Empty when `seat` does not act
    /// now, and while the opening is not over.
    ///
    /// Fails, with the index of the turn, when the turns break the rules.
    fn human_moves(
        &self,
        setup: &GameSetup,
        turns: &[Vec<RecordedAnswer>],
        seat: usize,
    ) -> Result<Vec<HumanMove>, ReplayError>;

    /// Whether a human can take a seat in this game. When false, both seats
    /// must be bots: the server and the browser's rules program refuse a
    /// request with a human seat, and the front end offers only two bots
    /// (ADR 0039, decision 4).
    fn human_play(&self) -> bool {
        true
    }

    /// Whether a human gives a free answer line, not one of the listed moves.
    /// When true, a human's turn is any answer the referee reads (a turn of A
    /// Code of Ice and Fire is any combination of commands, which cannot be
    /// listed): the move route takes `{"seat", "answer"}` instead of an index,
    /// [`human_moves`](StudioGame::human_moves) may stay empty, and
    /// [`preview`](StudioGame::preview) shows what an answer would do. When
    /// false (the default), a human picks one of the listed moves by its
    /// index.
    fn free_turns(&self) -> bool {
        false
    }

    /// The position after `seat`'s commands of `answer`, carried out in order
    /// on the position after `turns`, **before the turn ends**, and one
    /// verdict per command. The JSON is the game's own; the studio only
    /// passes it on. Nothing is recorded: the answer is not played.
    ///
    /// Fails with [`PreviewError::Broken`] when the turns break the rules,
    /// [`PreviewError::NotAllowed`] when it is not `seat`'s turn or the game
    /// is over, and [`PreviewError::BadAnswer`] when the answer cannot be
    /// read at all. The default refuses: a game with no free turns has no
    /// preview.
    fn preview(
        &self,
        setup: &GameSetup,
        turns: &[Vec<RecordedAnswer>],
        seat: usize,
        answer: &str,
    ) -> Result<serde_json::Value, PreviewError> {
        let _ = (setup, turns, seat, answer);
        Err(PreviewError::NotAllowed(
            "this game has no preview".to_string(),
        ))
    }

    /// The game's baseline bots (ADR 0040): folder names under
    /// `games/<game>/bots/`, in the order the studio lists them, strongest
    /// first. A bot's name for the studio is `<game>-<folder>`
    /// ([`baseline_names`]). None for a game that offers no baseline.
    fn baseline_bots(&self) -> &'static [&'static str] {
        &[]
    }

    /// Whether the game has an analysis program (ADR 0032).
    fn has_analysis(&self) -> bool {
        false
    }

    /// Answers one request of the analysis protocol (`studio/guides/analysis.md`): calls `emit` with each line, without its newline,
    /// and stops after the line for which `emit` returns false. `stop` is
    /// asked between steps of the search, much more often than `emit` is
    /// called: when it says true the search ends at once, with no more
    /// lines. A game whose program cannot be interrupted may ignore it.
    fn analyse(&self, request: &str, emit: &mut dyn FnMut(&str) -> bool, stop: &dyn Fn() -> bool) {
        let _ = (request, stop);
        emit(r#"{"error":"this game has no analysis"}"#);
    }
}

/// The studio names of `game`'s baseline bots, in the order of
/// [`StudioGame::baseline_bots`]: `<game>-<folder>`, the name of the bot's
/// bundle.
pub fn baseline_names(game: &dyn StudioGame) -> Vec<String> {
    let id = game.info().id;
    game.baseline_bots()
        .iter()
        .map(|folder| format!("{id}-{folder}"))
        .collect()
}

/// The game at the position after `turns`, replayed with a fresh referee.
pub fn live_game(
    game: &dyn StudioGame,
    setup: GameSetup,
    turns: &[Vec<RecordedAnswer>],
) -> Result<LiveGame, ReplayError> {
    LiveGame::replay(game.new_referee(&setup), setup, turns)
}
