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
use ice_and_fire_tactics::cut::cuts;

use super::{after_reply, think_in, Limit, Plan, Planned, Reply, Search};
use crate::actions::CUT_LENGTH;
use crate::eval::eval;

/// A plan that cuts this many cells or more of the opponent's land is a cut
/// for the `no_cut` label and the `swing_cut` of `teach`.
pub const CUT_CELLS: u32 = 6;

thread_local! {
    /// The plan to score on this thread's next search, if any.
    static PLAYED: RefCell<Option<Vec<Command>>> = const { RefCell::new(None) };
    /// What the last search scored.
    static JUDGED: RefCell<Option<Judged>> = const { RefCell::new(None) };
    /// The teacher's request for this thread's next search, if any.
    static TEACH: RefCell<Option<Teach>> = const { RefCell::new(None) };
    /// What the last search taught.
    static TAUGHT: RefCell<Option<Taught>> = const { RefCell::new(None) };
}

/// What the `teach` mode asks of the next search on this thread.
#[derive(Clone, Debug)]
pub struct Teach {
    /// The candidates by final score (E118's width).
    pub width: usize,
    /// The tries of each leaf search.
    pub leaf_tries: u64,
    /// The plan a player played, a candidate too.
    pub played: Option<Vec<Command>>,
}

/// A plan the teacher scored deeply.
#[derive(Clone, Debug)]
pub struct Rated {
    /// The commands the rules accept, in order.
    pub commands: Vec<Command>,
    /// The deep value.
    pub deep: i64,
    /// The final score.
    pub final_score: i64,
    /// Cells of the opponent's active land the plan cuts off.
    pub cut: u32,
    /// The cells of the best cut open to the opponent at its next turn after
    /// the plan, 0 if none.
    pub opp_cut: i64,
}

/// The teacher's labels of one search.
#[derive(Clone, Debug)]
pub struct Taught {
    /// The game turn of the root the labels are for.
    pub turn: u32,
    /// The seat of the root's side.
    pub me: usize,
    pub teacher: Rated,
    pub today: Rated,
    pub played: Option<Rated>,
    /// The best candidate (by deep value) whose own cut is below `CUT_CELLS`.
    pub no_cut: Option<Rated>,
    /// Each command of the teacher's plan with the drop of the deep value
    /// when it is removed, the largest drop first.
    pub key: Vec<(Command, i64)>,
    /// The cells the root's best cut takes, 0 if none.
    pub cut_open: i64,
    /// The leaves searched.
    pub leaves: usize,
}

/// Sets the request of the next search on this thread.
pub fn set_teach(request: Option<Teach>) {
    TEACH.with(|t| *t.borrow_mut() = request);
    TAUGHT.with(|t| *t.borrow_mut() = None);
}

/// What the last search taught, `None` if it did not get to the final
/// choice. Clears the request.
pub fn take_taught() -> Option<Taught> {
    TEACH.with(|t| *t.borrow_mut() = None);
    TAUGHT.with(|t| t.borrow_mut().take())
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

/// The commands of `commands` the rules accept in order from `root`, and
/// the state after them.
fn accepted(root: &State, commands: &[Command]) -> (Vec<Command>, State) {
    let mut end = root.clone();
    let kept = commands.iter().copied().filter(|&c| end.apply(c)).collect();
    (kept, end)
}

/// The deep value of `plan` (E118's, with `tries` tries in each leaf), and
/// the leaves it searched.
fn deep_value(
    search: &Search,
    plan: &Plan,
    memory: &[Reply],
    (tries, opening): (u64, &mut Planned),
    leaves: &mut usize,
) -> i64 {
    let mut states = Vec::new();
    if plan.end.outcome().is_none() {
        let mut seen: Vec<&[Command]> = Vec::new();
        for reply in memory.iter().chain(plan.own.iter().flatten()) {
            if !seen.contains(&reply.commands.as_slice()) {
                seen.push(&reply.commands);
                states.push(after_reply(&plan.end, &reply.commands));
            }
        }
    }
    if states.is_empty() {
        return search.final_score(plan, memory);
    }
    let limit = Limit {
        soft: None,
        hard: None,
        deep: None,
        max_evals: tries,
    };
    let mut deep = i64::MAX;
    for leaf in &states {
        *leaves += 1;
        let value = if leaf.outcome().is_some() {
            search.value(leaf)
        } else {
            let thought = think_in(leaf, limit, opening, None, (None, None));
            thought.score.unwrap_or_else(|| search.value(leaf))
        };
        deep = deep.min(value);
    }
    deep
}

/// Takes the teacher's request, at the top of a search. Only the root's
/// search calls it first: the lean step's and the deep step's leaf searches
/// start after it and find nothing, so they cannot answer.
pub(super) fn take_request() -> Option<Teach> {
    TEACH.with(|t| t.borrow_mut().take())
}

/// Called by `think` at the final choice, after `observe`: when the teacher
/// asked (`request`, taken by the root's search before any leaf search),
/// scores the candidates deeply and finds the key moves. Every plan it
/// scores, a candidate's own replies missing for want of tries included,
/// gets its replies searched with `Search::answers`, so that all use the
/// same leaves.
pub(super) fn teach(
    request: Option<Teach>,
    search: &Search,
    root: &State,
    (plans, scores, memory): (&[Plan], &[Option<i64>], &[Reply]),
    best: Option<(i64, usize)>,
    opening: &mut Planned,
) {
    let Some(request) = request else {
        return;
    };
    let Some((_, today)) = best else {
        return;
    };
    let tries = request.leaf_tries;
    let opp = 1 - search.me;
    let before = root.active(opp);
    let cut_of = |end: &State| (before & !end.active(opp)).count();
    let mut leaves = 0;
    let score_of = |index: usize| scores[index].unwrap_or(i64::MIN);
    let mut order: Vec<usize> = (0..plans.len()).collect();
    order.sort_by_key(|&index| std::cmp::Reverse(score_of(index)));
    let mut picks: Vec<usize> = order.into_iter().take(request.width).collect();
    if !picks.contains(&today) {
        picks.push(today);
    }
    // The candidates: (plan, is today's, is the played one).
    let mut candidates: Vec<(Plan, bool, bool)> = picks
        .iter()
        .map(|&index| {
            let plan = &plans[index];
            let own = plan
                .own
                .clone()
                .unwrap_or_else(|| search.answers(&plan.end));
            let copy = Plan {
                commands: plan.commands.clone(),
                end: plan.end.clone(),
                first: None,
                own: Some(own),
            };
            (copy, index == today, false)
        })
        .collect();
    if let Some(commands) = &request.played {
        let (kept, end) = accepted(root, commands);
        let own = search.answers(&end);
        let plan = Plan {
            commands: kept,
            end,
            first: None,
            own: Some(own),
        };
        candidates.push((plan, false, true));
    }
    let mut deeps = Vec::new();
    let mut best_rank: Option<(i64, bool, usize)> = None;
    for (rank, (plan, is_today, _)) in candidates.iter().enumerate() {
        let deep = deep_value(search, plan, memory, (tries, opening), &mut leaves);
        deeps.push(deep);
        let better = best_rank.is_none_or(|(d, t, r)| {
            (deep, *is_today, std::cmp::Reverse(rank)) > (d, t, std::cmp::Reverse(r))
        });
        if better {
            best_rank = Some((deep, *is_today, rank));
        }
    }
    let Some((_, _, teacher_rank)) = best_rank else {
        return;
    };
    let rated = |rank: usize| {
        let (plan, _, _) = &candidates[rank];
        let (kept, end) = accepted(root, &plan.commands);
        // The turn ends as the engine ends it: the opponent's start of turn.
        let mut next = end.clone();
        next.end_turn();
        let opp_cut = cuts(&next, CUT_LENGTH, next.gold(next.to_act()), 1)
            .first()
            .map_or(0, |cut| cut.cells);
        Rated {
            commands: kept,
            deep: deeps[rank],
            final_score: search.final_score(plan, memory),
            cut: cut_of(&end),
            opp_cut,
        }
    };
    let teacher = rated(teacher_rank);
    let today_rank = candidates.iter().position(|c| c.1).unwrap_or(0);
    let played_rank = candidates.iter().position(|c| c.2);
    let (today, played) = (rated(today_rank), played_rank.map(rated));
    // The best candidate that cuts fewer than `CUT_CELLS` cells, ranked as the teacher.
    let mut no_cut_rank: Option<(i64, bool, usize)> = None;
    for (rank, (_, is_today, _)) in candidates.iter().enumerate() {
        if rated(rank).cut >= CUT_CELLS {
            continue;
        }
        let deep = deeps[rank];
        let better = no_cut_rank.is_none_or(|(d, t, r)| {
            (deep, *is_today, std::cmp::Reverse(rank)) > (d, t, std::cmp::Reverse(r))
        });
        if better {
            no_cut_rank = Some((deep, *is_today, rank));
        }
    }
    let no_cut = no_cut_rank.map(|(_, _, rank)| rated(rank));
    let mut key = Vec::new();
    for (i, &command) in teacher.commands.iter().enumerate() {
        let others: Vec<Command> = teacher
            .commands
            .iter()
            .enumerate()
            .filter(|&(j, _)| j != i)
            .map(|(_, &c)| c)
            .collect();
        let (kept, end) = accepted(root, &others);
        let own = search.answers(&end);
        let plan = Plan {
            commands: kept,
            end,
            first: None,
            own: Some(own),
        };
        let deep = deep_value(search, &plan, memory, (tries, opening), &mut leaves);
        key.push((command, teacher.deep - deep));
    }
    // Stable: the largest drop first, ties in the plan's order.
    key.sort_by_key(|&(_, drop)| std::cmp::Reverse(drop));
    let gold = root.gold(root.to_act());
    let cut_open = cuts(root, CUT_LENGTH, gold, 1)
        .first()
        .map_or(0, |cut| cut.cells);
    TAUGHT.with(|t| {
        *t.borrow_mut() = Some(Taught {
            turn: root.game_turn(),
            me: search.me,
            teacher,
            today,
            played,
            no_cut,
            key,
            cut_open,
            leaves,
        })
    });
}
