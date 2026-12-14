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
use crate::eval::{eval, TERMS, WEIGHTS};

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
    /// The candidates of the last deep step on this thread, in its order.
    static CANDIDATES: RefCell<Vec<Candidate>> = const { RefCell::new(Vec::new()) };
    /// The weights of the evaluation on this thread in place of the bot's,
    /// outside the deep step's leaves: E155's gate values the choice of a
    /// search with other weights by the teacher with the bot's.
    static ROOT_WEIGHTS: Cell<Option<[i64; TERMS]>> = const { Cell::new(None) };
    /// Whether this thread is in a leaf search of the deep step.
    static IN_LEAF: Cell<bool> = const { Cell::new(false) };
}

/// One candidate of a deep step (E155), from the searching side.
#[derive(Clone, Debug)]
pub struct Candidate {
    /// The plan's commands.
    pub commands: Vec<Command>,
    /// Whether it is today's choice.
    pub today: bool,
    /// Whether the deep step plays it: the teacher's choice.
    pub teacher: bool,
    /// Its final score, today's (its worst modeled reply).
    pub score: i64,
    /// Its deep score (its worst leaf after our next turn's search).
    pub deep: i64,
    /// The state after its worst reply by the evaluation, the leaf its final
    /// score takes, if it has replies.
    pub worst: Option<State>,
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
    IN_LEAF.with(|leaf| leaf.set(true));
    match LEAF_TRIES.with(Cell::get) {
        Some(max_evals) => Limit { max_evals, ..limit },
        None => limit,
    }
}

/// Called when a leaf search of the deep step ends.
pub(super) fn leaf_done() {
    IN_LEAF.with(|leaf| leaf.set(false));
}

/// Sets the weights of the evaluation on this thread outside the deep
/// step's leaves, in place of [`WEIGHTS`] (`None`: the bot's).
pub fn set_root_weights(weights: Option<[i64; TERMS]>) {
    ROOT_WEIGHTS.with(|root| root.set(weights));
}

/// The weights the evaluation uses in place of `w`: those set by
/// [`set_root_weights`] when `w` is the bot's and this thread is not in a
/// leaf of the deep step, else `w` (other weights, such as the terms'
/// check at 100, are kept).
pub(crate) fn weights(w: &[i64; TERMS]) -> [i64; TERMS] {
    match ROOT_WEIGHTS.with(Cell::get) {
        Some(root) if *w == WEIGHTS && !IN_LEAF.with(Cell::get) => root,
        _ => *w,
    }
}

/// Called by the deep step for each candidate, in its order: the plan, its
/// leaves (the states after its replies), its index among the plans, today's
/// choice's and its deep score, and the plans' final scores. Records it.
pub(super) fn candidate(
    plan: &Plan,
    leaves: &[State],
    (index, today, deep): (usize, usize, i64),
    scores: &[Option<i64>],
) {
    let (today, score) = (index == today, scores[index]);
    if today {
        DEEPENED.with(|d| {
            let mut found = d.get().unwrap_or_default();
            found.today_deep = deep;
            d.set(Some(found));
        });
    }
    let worst = leaves
        .iter()
        .min_by_key(|leaf| eval(leaf, leaf.to_act()))
        .cloned();
    CANDIDATES.with(|c| {
        c.borrow_mut().push(Candidate {
            commands: plan.commands.clone(),
            today,
            teacher: false,
            score: score.unwrap_or(i64::MIN),
            deep,
            worst,
        })
    });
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
            CANDIDATES.with(|c| {
                if let Some(chosen) = c.borrow_mut().get_mut(rank) {
                    chosen.teacher = true;
                }
            });
        }
        found.candidates = count;
        found.leaves = leaves;
        d.set(Some(found));
    });
}

/// Clears what the deep step on this thread found.
pub fn clear_deepened() {
    DEEPENED.with(|d| d.set(None));
    CANDIDATES.with(|c| c.borrow_mut().clear());
}

/// The candidates of the last deep step on this thread.
pub fn take_candidates() -> Vec<Candidate> {
    CANDIDATES.with(|c| std::mem::take(&mut *c.borrow_mut()))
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
