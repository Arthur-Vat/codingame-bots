//! The judge's view of a search (analysis build only): how the search
//! scores a plan it did not find, so that the plan a top player played can
//! be compared with the plan the search chose.
//!
//! A plan's score for the final choice is `Search::final_score`: the worst
//! evaluation over the search's memory of replies and the plan's own replies
//! (E027). In the search that score is made of what came before it: a first
//! network's guess may stand for the evaluation of a reply far from the worst,
//! and the guesses change with the positions seen, so that the replies found
//! for the same plan can differ and its score by a few points (E225). The two
//! plans compared here, the one the search chose and the played one, are
//! therefore judged in the same way ([`Replies`]): from no position seen, the
//! opponent's replies to the plan's end state are searched
//! (`Search::answers`, which has no deadline here), and every network is asked
//! for the score against the final memory and those replies. The played plan is
//! its commands applied in order (those the rules accept) to the root.

use std::cell::{Cell, RefCell};

use ice_and_fire_engine::{Command, Outcome, State};
use ice_and_fire_tactics::eval::WIN;

use super::{Plan, Reply, Search};
use crate::net;

thread_local! {
    /// The plan to score on this thread's next search, if any.
    static PLAYED: RefCell<Option<Vec<Command>>> = const { RefCell::new(None) };
    /// Whether the next search is judged: judging takes time and forgets the
    /// positions seen, which would change the searches of every other mode.
    static ASKED: Cell<bool> = const { Cell::new(false) };
    /// What the last search scored.
    static JUDGED: RefCell<Option<Judged>> = const { RefCell::new(None) };
}

/// The scores of one search.
#[derive(Clone, Debug)]
pub struct Judged {
    /// The score of the plan the search chose.
    pub ours: i64,
    /// The score of the played plan, if one was given.
    pub played: Option<i64>,
    /// The state after the played plan's commands that the rules accept.
    pub played_end: Option<State>,
    /// The replies the played plan's score is the worst of (the final
    /// memory, then the plan's own replies, each once; with an empty memory
    /// first the end of our turn with no reply, as `rate` scores it), each
    /// with the evaluation after it from the searching side: what the search
    /// expects the opponent may do.
    pub modeled: Vec<(Vec<Command>, i64)>,
}

/// Has the next search on this thread judged, with this played plan if any.
pub fn set_played(commands: Option<Vec<Command>>) {
    ASKED.with(|asked| asked.set(true));
    PLAYED.with(|p| *p.borrow_mut() = commands);
    JUDGED.with(|j| *j.borrow_mut() = None);
}

/// What the last search on this thread scored, `None` if it did not get to
/// the final choice (a lethal plan).
pub fn take() -> Option<Judged> {
    ASKED.with(|asked| asked.set(false));
    JUDGED.with(|j| j.borrow_mut().take())
}

/// What the opponent may answer to a plan, each reply once, with the evaluation
/// after it, and the plan's score: the worst of them, and the credit for the
/// prey it removed.
struct Replies {
    modeled: Vec<(Vec<Command>, i64)>,
    score: i64,
}

impl Replies {
    /// Those to the plan whose state is `end`, which depend on `end` and
    /// `memory` alone.
    fn to(search: &Search, end: &State, memory: &[Reply]) -> Replies {
        net::start();
        let own = search.answers(end, memory);
        let turn = super::after_turn(end);
        let mut modeled: Vec<(Vec<Command>, i64)> = Vec::new();
        if memory.is_empty() {
            modeled.push((Vec::new(), net::score(&turn, search.me)));
        }
        for reply in memory.iter().chain(&own) {
            if modeled.iter().any(|(known, _)| *known == reply.commands) {
                continue;
            }
            let after = super::then_reply(&turn, &reply.commands);
            modeled.push((reply.commands.clone(), net::score(&after, search.me)));
        }
        let worst = modeled.iter().map(|&(_, score)| score).min();
        let score = if end.outcome() == Some(Outcome::Win(search.me)) {
            WIN
        } else {
            (worst.unwrap_or(i64::MAX)).saturating_add(search.credit(end))
        };
        Replies { modeled, score }
    }
}

/// The score of the plan whose state is `end` against `memory` and the replies
/// searched to it now.
pub(super) fn fresh(search: &Search, end: &State, memory: &[Reply]) -> i64 {
    Replies::to(search, end, memory).score
}

/// Called by `think` at the final choice: `best` is the chosen plan, and `play`
/// says that the search is the turn's own, not one of its short games.
pub(super) fn observe(
    search: &Search,
    root: &State,
    memory: &[Reply],
    best: Option<&Plan>,
    play: bool,
) {
    let Some(best) = best.filter(|_| play && ASKED.with(Cell::get)) else {
        return;
    };
    let ours = Replies::to(search, &best.end, memory).score;
    let mut played_end = None;
    let mut modeled = Vec::new();
    let played = PLAYED.with(|p| p.borrow().clone()).map(|commands| {
        let mut end = root.clone();
        for command in commands {
            end.apply(command);
        }
        let replies = Replies::to(search, &end, memory);
        modeled = replies.modeled;
        played_end = Some(end);
        replies.score
    });
    JUDGED.with(|j| {
        *j.borrow_mut() = Some(Judged {
            ours,
            played,
            played_end,
            modeled,
        })
    });
}
