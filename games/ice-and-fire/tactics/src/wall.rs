//! A wall finder: a line of trainings across the opponent's land, from the
//! player's land to the map's edge, a void or the player's land again, that
//! cuts the opponent's land beyond it off from its HQ (the study of v036's
//! missed cuts, 2026-11-29).
//!
//! [`crate::cut::cuts`] grows chains depth-first and keeps every prefix that
//! takes something, so it finds short cuts; a wall takes nothing until its
//! last cell closes it, and is often 6 to 10 trainings long. [`walls`] finds
//! instead the cheapest chain of trainings from the player's land to every
//! cell it can reach (each next cell next to the one before, as trainings
//! must be), plays each of those chains and keeps those that remove the
//! opponent's cells; optionally first one move of one of the player's units,
//! which can make a cell next to the opponent's land the chain's start.

use ice_and_fire_engine::{Bits, Command, Outcome, State, CELLS, SIZE};

use crate::cut::{holdings, Cut};

/// The cheapest chains of trainings from the land of the player to act, in
/// gold at most `budget`, as the trainings (lowest level that may enter each
/// cell; 0 for its own cells cut off from its HQ, which the chain crosses
/// for free) in order; one per cell reached, the chain that reaches it.
fn cheapest_chains(state: &State, budget: i64) -> Vec<Vec<(usize, u8)>> {
    let me = state.to_act();
    let max = state.league().max_level();
    let mut price = [0i64; CELLS];
    let mut level = [0u8; CELLS];
    let mut open = Bits::EMPTY;
    // The player's own cells cut off from its HQ cost nothing: a training
    // next to them joins them back.
    open |= state.owned(me).and_not(state.active(me));
    for l in (1..=max).rev() {
        for cell in state.enterable(me, l).and_not(state.owned(me)).iter() {
            price[cell] = 10 * i64::from(l);
            level[cell] = l;
            open.set(cell);
        }
    }
    let mut cost = [i64::MAX; CELLS];
    let mut before = [usize::MAX; CELLS];
    let mut done = Bits::EMPTY;
    for cell in (state.active(me).neighbours() & open).iter() {
        cost[cell] = price[cell];
    }
    loop {
        // Dijkstra on 144 cells: the cheapest open cell not done, lowest index on a tie.
        let mut best: Option<usize> = None;
        for cell in open.and_not(done).iter() {
            if cost[cell] <= budget && best.is_none_or(|b| cost[cell] < cost[b]) {
                best = Some(cell);
            }
        }
        let Some(cell) = best else { break };
        done.set(cell);
        for next in (Bits::cell(cell).neighbours() & open).and_not(done).iter() {
            let c = cost[cell] + price[next];
            if c < cost[next] {
                cost[next] = c;
                before[next] = cell;
            }
        }
    }
    let mut chains = Vec::new();
    for end in done.iter() {
        let mut chain = Vec::new();
        let mut cell = end;
        while cell != usize::MAX {
            chain.push((cell, level[cell]));
            cell = before[cell];
        }
        chain.reverse();
        chains.push(chain);
    }
    chains
}

/// The walls for the player to act: at most `limit` cuts, best score first,
/// each the cheapest chain of trainings to some cell (after one move of one
/// of its units first when `moves`), for at most `budget` gold, that removes
/// opponent cells or units. Scored as [`crate::cut::cuts`] scores its cuts.
pub fn walls(state: &State, budget: i64, limit: usize, moves: bool) -> Vec<Cut> {
    walls_spending(state, budget, limit, moves, 0)
}

/// [`walls`] whose chains cost `min_cost` gold or more: only the cuts that
/// spend most of a budget, as the opponent's devastating cuts do (v036's 57
/// missed cuts spent a median 83% of the opponent's gold), for less time.
pub fn walls_spending(
    state: &State,
    budget: i64,
    limit: usize,
    moves: bool,
    min_cost: i64,
) -> Vec<Cut> {
    if state.outcome().is_some() || limit == 0 {
        return Vec::new();
    }
    let me = state.to_act();
    let opp = 1 - me;
    let before = holdings(state, opp);
    let income = state.income(me);
    let mut starts = vec![(state.clone(), Vec::new())];
    if moves {
        for unit in state.movable_units().iter() {
            let Some(id) = state.unit_id(unit) else {
                continue;
            };
            for to in (Bits::cell(unit).neighbours() & state.map().valid).iter() {
                let command = Command::Move {
                    id,
                    x: (to % SIZE) as u8,
                    y: (to / SIZE) as u8,
                };
                let mut next = state.clone();
                if next.apply(command) && next.owned(me).test(to) && !state.owned(me).test(to) {
                    starts.push((next, vec![command]));
                }
            }
        }
    }
    let mut found: Vec<Cut> = Vec::new();
    for (start, prefix) in &starts {
        for chain in cheapest_chains(start, budget) {
            let price: i64 = chain.iter().map(|&(_, level)| 10 * i64::from(level)).sum();
            if price < min_cost {
                continue;
            }
            let mut after = start.clone();
            let mut commands = prefix.clone();
            let mut cost = 0;
            for &(cell, level) in &chain {
                if level == 0 {
                    continue;
                }
                let command = Command::Train {
                    level,
                    x: (cell % SIZE) as u8,
                    y: (cell / SIZE) as u8,
                };
                if !after.apply(command) {
                    break;
                }
                commands.push(command);
                cost += 10 * i64::from(level);
            }
            let now = holdings(&after, opp);
            let cells = before.cells - now.cells;
            let units = before.units - now.units;
            if cells <= 0 && units <= 0 {
                continue;
            }
            let buildings = before.buildings - now.buildings;
            let gain = after.income(me) - income;
            let score = if after.outcome() == Some(Outcome::Win(me)) {
                i64::MAX / 2
            } else {
                3 * cells + units + 10 * buildings + 2 * gain - cost
            };
            found.push(Cut {
                commands,
                cost,
                cells,
                units,
                buildings,
                income: gain,
                score,
            });
        }
    }
    found.sort_by(|a, b| b.score.cmp(&a.score).then(a.cost.cmp(&b.cost)));
    found.truncate(limit);
    found
}
