//! The judge's view of a search (analysis build only): how the search
//! scores a plan it did not find, so that the plan a top player played can
//! be compared with the plan the search chose.
//!
//! A plan's score for the final choice is `Search::final_score`: the worst
//! evaluation over the search's memory of replies and the plan's own replies
//! (E027). The plan the search chose gets that score as it stands. A played
//! plan is scored as a candidate would be: its commands applied in order
//! (those the rules accept) to the root, the opponent's replies to its end
//! state searched (`Search::answers`, which has no deadline here), and the
//! score taken against the final memory and those replies.

use std::cell::{Cell, RefCell};

use ice_and_fire_engine::{Command, State};

use super::{Limit, Plan, Reply, Search};
use crate::eval::eval;

thread_local! {
    /// The plan to score on this thread's next search, if any.
    static PLAYED: RefCell<Option<Vec<Command>>> = const { RefCell::new(None) };
    /// What the last search scored.
    static JUDGED: RefCell<Option<Judged>> = const { RefCell::new(None) };
    /// The tries of each leaf search of the deep step on this thread, in
    /// place of an even share of the turn's (the teacher, E155).
    static LEAF_TRIES: Cell<Option<u64>> = const { Cell::new(None) };
    /// What the last deep step on this thread found.
    static DEEPENED: Cell<Option<Deepened>> = const { Cell::new(None) };
}

/// What a deep step (E118) found, from the searching side: the teacher's
/// value of the root (E155).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Deepened {
    /// The final score of today's choice, before the deep step.
    pub today: i64,
    /// Today's choice's deep score: its worst leaf.
    pub today_deep: i64,
    /// The deep score of the candidate played: the best of the candidates'.
    pub deep: i64,
    /// Whether the candidate played is not today's choice.
    pub differs: bool,
    /// The candidates and their leaves.
    pub candidates: usize,
    pub leaves: usize,
}

/// Sets the tries of each leaf search of the deep steps on this thread
/// (`None`: an even share of the turn's tries, as the bot has it).
pub fn set_leaf_tries(tries: Option<u64>) {
    LEAF_TRIES.with(|t| t.set(tries));
}

/// A leaf search's `limit`, with the tries set by [`set_leaf_tries`] if
/// any.
pub(super) fn leaf_limit(limit: Limit) -> Limit {
    match LEAF_TRIES.with(Cell::get) {
        Some(max_evals) => Limit { max_evals, ..limit },
        None => limit,
    }
}

/// Called by the deep step for each candidate, `today` whether it is today's
/// choice, then at its end with the choice: records what it found.
pub(super) fn deep_candidate(today: bool, deep: i64) {
    if today {
        DEEPENED.with(|d| {
            let mut found = d.get().unwrap_or_default();
            found.today_deep = deep;
            d.set(Some(found));
        });
    }
}

/// Called by the deep step at its end: today's score, the candidates (by
/// index among the plans), the best (its deep score, whether it is today's,
/// its rank among the candidates) and today's index, and the candidates and
/// their leaves.
pub(super) fn deep_end(
    today_score: i64,
    candidates: &[usize],
    (best, today): (Option<(i64, bool, usize)>, usize),
    (count, leaves): (usize, usize),
) {
    DEEPENED.with(|d| {
        let mut found = d.get().unwrap_or_default();
        found.today = today_score;
        if let Some((deep, _, rank)) = best {
            found.deep = deep;
            found.differs = candidates[rank] != today;
        }
        found.candidates = count;
        found.leaves = leaves;
        d.set(Some(found));
    });
}

/// Clears what the deep step on this thread found.
pub fn clear_deepened() {
    DEEPENED.with(|d| d.set(None));
}

/// What the last deep step on this thread found, if one ran.
pub fn take_deepened() -> Option<Deepened> {
    DEEPENED.with(|d| d.take())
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

/// Sets the played plan the next search on this thread scores.
pub fn set_played(commands: Option<Vec<Command>>) {
    PLAYED.with(|p| *p.borrow_mut() = commands);
    JUDGED.with(|j| *j.borrow_mut() = None);
}

/// What the last search on this thread scored, `None` if it did not get to
/// the final choice (a lethal plan, or an opening).
pub fn take() -> Option<Judged> {
    JUDGED.with(|j| j.borrow_mut().take())
}

/// Called by `think` at the final choice: `best` is the chosen plan's score
/// and index.
pub(super) fn observe(search: &Search, root: &State, memory: &[Reply], best: Option<(i64, usize)>) {
    let Some((ours, _)) = best else {
        return;
    };
    let mut played_end = None;
    let mut modeled = Vec::new();
    let played = PLAYED.with(|p| p.borrow().clone()).map(|commands| {
        let mut end = root.clone();
        let accepted: Vec<Command> = commands.into_iter().filter(|&c| end.apply(c)).collect();
        let own = search.answers(&end);
        // What `final_score` takes the minimum of: with an empty memory,
        // `rate` scores the end of our turn itself (no reply); then each
        // reply of the memory and of the plan's own, counted once.
        if memory.is_empty() {
            modeled.push((Vec::new(), eval(&end, search.me)));
        }
        for reply in memory.iter().chain(own.iter()) {
            if modeled.iter().any(|(c, _)| *c == reply.commands) {
                continue;
            }
            let damage = eval(&super::after_reply(&end, &reply.commands), search.me);
            modeled.push((reply.commands.clone(), damage));
        }
        played_end = Some(end.clone());
        let plan = Plan {
            commands: accepted,
            end,
            first: None,
            own: Some(own),
        };
        search.final_score(&plan, memory)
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
