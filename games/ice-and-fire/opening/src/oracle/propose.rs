//! Opening proposals from any position (the area bank's opening theme, rules
//! R1, R2, R4 and R10 of `games/ice-and-fire/capabilities/guidelines.md`): for
//! the side to move at game turns 1 to 5, before any contact, the first turn
//! of the best plan to a horizon under three objectives, with measured facts,
//! so that one can pick among them.
//!
//! The search is the oracle's, from any state, with the enemy's land,
//! buildings and units frozen (`me` never enters an enemy cell, the enemy
//! passes), mines (`BUILD MINE` on a free spot of the active land, 15 gold)
//! and the owner's rule for the unit nearest the centre (R10). The horizon
//! `H` is the end of `me`'s game turn `h`. Gold, income and upkeep are the
//! engine's, which applies every turn.
//!
//! - A, most cells (the oracle's objective, no mines, R10 only reported): the
//!   control. Ties are broken by the fewest centre steps, which does not
//!   change its cells and makes B's reference well defined.
//! - B, centre and mines (R1 adapted): the most cells plus 4 for each mine,
//!   among the plans that end at most one step further from the centre than
//!   A's, with R10. Its bound is sound: see `dfs::bound_mines`.
//! - C, share (R2, R4): the Voronoi count against the enemy's own A plan from
//!   the same position, less 2 for each hole cell, plus 1 for each flank
//!   held, with R10. It has no tight bound: it ends on its node limit, and
//!   its `proven` says whether it did not.
//!
//! - `measures`: the centre set and steps, holes, flanks, Voronoi.
//! - `turns`: the turns, mines and R10 ([`toward_centre`]).
//! - `dfs`: the objectives and the search.
//! - `facts`: the facts, the proposals and their JSON.

mod dfs;
mod facts;
mod measures;
mod turns;

#[cfg(test)]
mod tests;

use std::time::Instant;

use ice_and_fire_engine::{Bits, Command, State};

pub use dfs::Objective;
pub use facts::{Facts, Planned, Proposal, Proposals};
pub use measures::{
    centre_set, centre_steps, flank_cells, flank_steps, flanks_held, holes, voronoi,
};
pub use turns::toward_centre;

use dfs::{play_plan, search, Ctx, Found, Goal};
use facts::{facts_of, plan_lines};

/// The default horizon: the end of game turn 6.
pub const HORIZON: u32 = 6;
/// The default node limit of each search.
pub const LIMIT: u64 = 20_000;

/// What a first turn leaves for `me`: its land, its units (cell, id,
/// level), its gold and the mines.
#[derive(PartialEq, Eq)]
struct TurnKey {
    owned: [u64; 3],
    units: Vec<(usize, Option<(u32, u8)>)>,
    gold: i64,
    mines: [u64; 3],
}

/// The [`TurnKey`] of `turn` played by `me` from `state`.
fn turn_key(state: &State, me: usize, turn: &[Command]) -> TurnKey {
    let mut s = state.clone();
    for &command in turn {
        s.apply(command);
    }
    TurnKey {
        owned: s.owned(me).words(),
        units: s.units(me).iter().map(|c| (c, s.unit_at(c))).collect(),
        gold: s.gold(me),
        mines: s.mines().words(),
    }
}

/// One search, timed.
fn timed(state: &State, ctx: &Ctx, goal: &Goal, turns: u32, limit: u64) -> (Found, u64) {
    let started = Instant::now();
    let found = search(state, ctx, goal, turns, limit);
    (found, started.elapsed().as_millis() as u64)
}

/// The proposals for `me`, the player to act in `state` at game turn
/// `state.game_turn()`, to the end of its game turn `h`, each search limited
/// to `limit` states.
///
/// The enemy's A plan is searched first, from the position after `me`'s turn
/// passes, to the same game turn `h`, with `me`'s land frozen; C and the
/// `contact` fact use its end land. B's centre tolerance is A's centre steps
/// plus one.
pub fn propose(state: &State, me: usize, h: u32, limit: u64) -> Proposals {
    debug_assert_eq!(state.to_act(), me, "`me` must be the player to act");
    let turns = (h + 1).saturating_sub(state.game_turn());
    let cells_goal = Goal {
        objective: Objective::Cells,
        centre_cap: u32::MAX,
        theirs: Bits::EMPTY,
    };

    // The enemy plays its own turns of game turns up to `h`: one fewer when
    // it has already played the game turn of the position.
    let mut passed = state.clone();
    passed.play_turn(&[]);
    let enemy_turns = if me == 0 {
        turns
    } else {
        turns.saturating_sub(1)
    };
    let enemy_ctx = Ctx::new(&passed, 1 - me);
    let (found, ms) = timed(&passed, &enemy_ctx, &cells_goal, enemy_turns, limit);
    let enemy_plan = found.plan.clone().unwrap_or_default();
    let theirs = play_plan(&passed, &enemy_plan).active(1 - me);
    let enemy = Planned {
        plan: plan_lines(&enemy_plan),
        facts: facts_of(
            &enemy_ctx,
            &passed,
            &enemy_plan,
            state.active(me),
            (found.proven, found.nodes, ms),
        ),
    };

    let ctx = Ctx::new(state, me);
    let mut results: Vec<(Objective, Option<(TurnKey, Planned)>)> = Vec::new();
    let mut cap = u32::MAX;
    for objective in [
        Objective::Cells,
        Objective::CentreAndMines,
        Objective::Share,
    ] {
        let goal = Goal {
            objective,
            centre_cap: cap,
            theirs,
        };
        let (found, ms) = timed(state, &ctx, &goal, turns, limit);
        let planned = found.plan.as_ref().map(|plan| {
            if objective == Objective::Cells {
                let end = play_plan(state, plan);
                cap = ctx.centre.land_steps(end.active(me)).saturating_add(1);
            }
            let first = plan.first().map_or(&[][..], |c| &c[..]);
            (
                turn_key(state, me, first),
                Planned {
                    plan: plan_lines(plan),
                    facts: facts_of(&ctx, state, plan, theirs, (found.proven, found.nodes, ms)),
                },
            )
        });
        results.push((objective, planned));
    }

    // Proposals whose first turns leave the same position are one, even when
    // their commands come in another order; the first objective's text stays.
    let mut proposals: Vec<Proposal> = Vec::new();
    let mut keys: Vec<TurnKey> = Vec::new();
    let mut unsolved = Vec::new();
    for (objective, planned) in results {
        let Some((key, planned)) = planned.filter(|p| !p.1.plan.is_empty()) else {
            unsolved.push(objective);
            continue;
        };
        match keys.iter().position(|k| *k == key) {
            Some(i) => {
                let p = &mut proposals[i];
                p.objectives.push(objective);
                p.others.push((objective, planned));
            }
            None => {
                keys.push(key);
                proposals.push(Proposal {
                    objectives: vec![objective],
                    turn: planned.plan[0].clone(),
                    first: planned,
                    others: Vec::new(),
                });
            }
        }
    }
    Proposals {
        proposals,
        unsolved,
        enemy,
    }
}
