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

use std::cell::RefCell;

use ice_and_fire_engine::{Command, State};

use super::{Plan, Reply, Search};
use crate::eval::eval;

thread_local! {
    /// The plan to score on this thread's next search, if any.
    static PLAYED: RefCell<Option<Vec<Command>>> = const { RefCell::new(None) };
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
    /// For each of `modeled`, its kind (`Reply::kind`, 255 for no reply)
    /// and whether it came from the memory (found for another plan).
    pub kinds: Vec<(u8, bool)>,
    /// The scored plans within [`ALT_MARGIN`] points of the best score, the
    /// best first, [`ALT_COUNT`] at most: their commands, their score, their
    /// end state and whether the search chose it (the veto study).
    pub alternatives: Vec<(Vec<Command>, i64, State, bool)>,
}

/// How far below the best score a plan is kept among the alternatives.
pub const ALT_MARGIN: i64 = 60;
/// How many alternatives are kept.
pub const ALT_COUNT: usize = 6;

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
pub(super) fn observe(
    search: &Search,
    root: &State,
    memory: &[Reply],
    best: Option<(i64, usize)>,
    (plans, scores): (&[Plan], &[Option<i64>]),
) {
    let Some((ours, chosen)) = best else {
        return;
    };
    let top = scores.iter().flatten().copied().max().unwrap_or(ours);
    let mut ranked: Vec<(i64, usize)> = scores
        .iter()
        .enumerate()
        .filter_map(|(i, s)| s.map(|s| (s, i)))
        .filter(|&(s, i)| s >= top.saturating_sub(ALT_MARGIN) || i == chosen)
        .collect();
    ranked.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    ranked.truncate(ALT_COUNT);
    if !ranked.iter().any(|&(_, i)| i == chosen) {
        ranked.push((ours, chosen));
    }
    let alternatives = ranked
        .iter()
        .map(|&(s, i)| {
            (
                plans[i].commands.clone(),
                s,
                plans[i].end.clone(),
                i == chosen,
            )
        })
        .collect();
    let mut played_end = None;
    let mut modeled = Vec::new();
    let mut kinds = Vec::new();
    let played = PLAYED.with(|p| p.borrow().clone()).map(|commands| {
        let mut end = root.clone();
        let accepted: Vec<Command> = commands.into_iter().filter(|&c| end.apply(c)).collect();
        let own = search.answers(&end);
        // What `final_score` takes the minimum of: with an empty memory,
        // `rate` scores the end of our turn itself (no reply); then each
        // reply of the memory and of the plan's own, counted once.
        if memory.is_empty() {
            modeled.push((Vec::new(), eval(&end, search.me)));
            kinds.push((255, false));
        }
        let from_memory = memory.len();
        for (i, reply) in memory.iter().chain(own.iter()).enumerate() {
            if modeled.iter().any(|(c, _)| *c == reply.commands) {
                continue;
            }
            let damage = eval(&super::after_reply(&end, &reply.commands), search.me);
            modeled.push((reply.commands.clone(), damage));
            kinds.push((reply.kind, i < from_memory));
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
            kinds,
            alternatives,
        })
    });
}
