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
use crate::net::score;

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
}

/// Sets the played plan the next search on this thread scores.
pub fn set_played(commands: Option<Vec<Command>>) {
    PLAYED.with(|p| *p.borrow_mut() = commands);
    JUDGED.with(|j| *j.borrow_mut() = None);
}

/// What the last search on this thread scored, `None` if it did not get to
/// the final choice (a lethal plan).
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
        let mut own = search.answers(&end);
        let doubles = super::doubles(&super::after_turn(&end), i64::MIN);
        own.extend(doubles.into_iter().map(|commands| Reply {
            hash: super::key(&commands),
            commands,
            damage: 0,
        }));
        // What `final_score` takes the minimum of: with an empty memory,
        // `rate` scores the end of our turn with no reply; then each reply
        // of the memory and of the plan's own, counted once.
        if memory.is_empty() {
            modeled.push((Vec::new(), score(&super::after_turn(&end), search.me)));
        }
        for reply in memory.iter().chain(own.iter()) {
            if modeled.iter().any(|(c, _)| *c == reply.commands) {
                continue;
            }
            let damage = score(&super::after_reply(&end, &reply.commands), search.me);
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
