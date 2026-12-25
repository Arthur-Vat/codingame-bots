//! A wall finder: a line of trainings across the opponent's land, from the
//! player's land to the map's edge, a void or the player's land again, that
//! cuts the opponent's land beyond it off from its HQ (the study of v036's
//! missed cuts, 2026-11-29).
//!
//! [`ice_and_fire_tactics::cut::cuts`] grows chains depth-first and keeps
//! every prefix that takes something, so it finds short cuts; a wall takes
//! nothing until its last cell closes it, and is often 6 to 10 trainings
//! long. [`walls`] finds instead the cheapest chain of trainings from the
//! player's land to every cell it can reach (each next cell next to the one
//! before, as trainings must be), plays each and keeps those that remove the
//! opponent's cells. A chain may start after one move of one of the
//! player's units, or after a level-3 training on one of the opponent's
//! towers next to the player's land, which frees the cells the tower
//! guarded.

use ice_and_fire_engine::{Bits, Command, Outcome, State, CELLS, SIZE};
use ice_and_fire_tactics::cut::Cut;
use ice_and_fire_tactics::eval::unit_cost;

/// Which of the player's units may move once before a chain of trainings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moves {
    /// None: trainings only.
    None,
    /// The units next to the opponent's land.
    Front,
    /// Any movable unit.
    All,
}

/// What a chain of trainings may start from, before its trainings.
struct Start {
    state: State,
    commands: Vec<Command>,
    cost: i64,
}

/// The cheapest chains of trainings, from the land of the player to act, to
/// each cell they reach for at most `budget` gold, found with a bucket queue
/// (every price is a multiple of 10): `cost[cell]` and `before[cell]`, the
/// chain's previous cell (`usize::MAX` at its first). A cell costs 10 times
/// the lowest level that may enter it; the player's own cells cut off from
/// its HQ cost nothing, a training next to them joining them back.
fn cheapest(state: &State, budget: i64) -> ([i64; CELLS], [usize; CELLS], [u8; CELLS]) {
    let me = state.to_act();
    let max = state.league().max_level();
    let mut level = [u8::MAX; CELLS];
    let mut open = state.owned(me).and_not(state.active(me));
    for cell in open.iter() {
        level[cell] = 0;
    }
    for l in (1..=max).rev() {
        for cell in state.enterable(me, l).and_not(state.owned(me)).iter() {
            level[cell] = l;
            open.set(cell);
        }
    }
    let mut cost = [i64::MAX; CELLS];
    let mut before = [usize::MAX; CELLS];
    let steps = (budget.max(0) / 10) as usize;
    let mut buckets = vec![Bits::EMPTY; steps + 1];
    for cell in (state.active(me).neighbours() & open).iter() {
        let c = 10 * i64::from(level[cell]);
        if c <= budget {
            cost[cell] = c;
            buckets[(c / 10) as usize].set(cell);
        }
    }
    let mut done = Bits::EMPTY;
    for step in 0..=steps {
        // A cell of price 0 joins the bucket being read: read it again
        // until it holds nothing new.
        loop {
            let here = buckets[step].and_not(done);
            if here == Bits::EMPTY {
                break;
            }
            for cell in here.iter() {
                if cost[cell] != 10 * step as i64 {
                    done.set(cell);
                    continue;
                }
                done.set(cell);
                for next in (Bits::cell(cell).neighbours() & open).and_not(done).iter() {
                    let c = cost[cell] + 10 * i64::from(level[next]);
                    if c < cost[next] && c <= budget {
                        cost[next] = c;
                        before[next] = cell;
                        buckets[(c / 10) as usize].set(next);
                    }
                }
            }
        }
    }
    (cost, before, level)
}

/// [`walls`] whose chains of trainings cost `min_cost` gold or more: only
/// the cuts that spend most of a budget, as the opponent's devastating cuts
/// do (v036's 57 missed cuts spent a median 83% of the opponent's gold).
pub fn walls_spending(
    state: &State,
    budget: i64,
    limit: usize,
    moves: Moves,
    min_cost: i64,
) -> Vec<Cut> {
    if state.outcome().is_some() || limit == 0 {
        return Vec::new();
    }
    let me = state.to_act();
    let opp = 1 - me;
    let theirs = state.owned(opp);
    let near_theirs = theirs | theirs.neighbours();
    let before = holdings(state, opp);
    let income = state.income(me);
    let mut starts = vec![Start {
        state: state.clone(),
        commands: Vec::new(),
        cost: 0,
    }];
    // A tower of the opponent's next to our land, taken first by a level-3
    // unit, no longer guards its neighbours.
    if state.league().max_level() >= 3 {
        let towers = state.towers() & state.active(opp) & state.active(me).neighbours();
        for tower in towers.iter() {
            let command = Command::Train {
                level: 3,
                x: (tower % SIZE) as u8,
                y: (tower / SIZE) as u8,
            };
            let mut next = state.clone();
            if 30 <= budget && next.apply(command) {
                starts.push(Start {
                    state: next,
                    commands: vec![command],
                    cost: 30,
                });
            }
        }
    }
    // A unit steps onto a cell not ours: the chain can start from it.
    if moves != Moves::None {
        let movers = match moves {
            Moves::Front => state.movable_units() & near_theirs,
            _ => state.movable_units(),
        };
        for unit in movers.iter() {
            let Some(id) = state.unit_id(unit) else {
                continue;
            };
            let targets =
                (Bits::cell(unit).neighbours() & state.map().valid).and_not(state.owned(me));
            for to in targets.iter() {
                let command = Command::Move {
                    id,
                    x: (to % SIZE) as u8,
                    y: (to / SIZE) as u8,
                };
                let mut next = state.clone();
                if next.apply(command) && next.owned(me).test(to) {
                    starts.push(Start {
                        state: next,
                        commands: vec![command],
                        cost: 0,
                    });
                }
            }
        }
    }
    let mut found: Vec<Cut> = Vec::new();
    for start in &starts {
        let left = budget - start.cost;
        let (cost, back, level) = cheapest(&start.state, left);
        for (end, &reach) in cost.iter().enumerate() {
            if reach == i64::MAX || start.cost + reach < min_cost {
                continue;
            }
            let mut chain = Vec::new();
            let mut cell = end;
            while cell != usize::MAX {
                chain.push(cell);
                cell = back[cell];
            }
            chain.reverse();
            let mut after = start.state.clone();
            let mut commands = start.commands.clone();
            let mut spent = start.cost;
            for &cell in &chain {
                if level[cell] == 0 {
                    continue;
                }
                let command = Command::Train {
                    level: level[cell],
                    x: (cell % SIZE) as u8,
                    y: (cell / SIZE) as u8,
                };
                if !after.apply(command) {
                    break;
                }
                commands.push(command);
                spent += 10 * i64::from(level[cell]);
            }
            let now = holdings(&after, opp);
            let cells = before.cells - now.cells;
            let units = before.units - now.units;
            // A training refused on the way (after the HQ falls, say) can
            // leave the wall cheaper than asked.
            if (cells <= 0 && units <= 0) || spent < min_cost {
                continue;
            }
            let buildings = before.buildings - now.buildings;
            let gain = after.income(me) - income;
            let score = if after.outcome() == Some(Outcome::Win(me)) {
                i64::MAX / 2
            } else {
                3 * cells + units + 10 * buildings + 2 * gain - spent
            };
            found.push(Cut {
                commands,
                cost: spent,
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

/// What a side holds that a wall can take from it.
#[derive(Clone, Copy)]
struct Holdings {
    cells: i64,
    units: i64,
    buildings: i64,
}

/// The active cells of `seat`, the training cost of its units on them, and its
/// mines and towers on them.
fn holdings(state: &State, seat: usize) -> Holdings {
    let active = state.active(seat);
    Holdings {
        cells: i64::from(active.count()),
        units: unit_cost(state, state.units(seat) & active),
        buildings: i64::from(((state.mines() | state.towers()) & active).count()),
    }
}

/// The walls for the player to act: at most `limit` cuts, best score first,
/// for at most `budget` gold, with the units `moves` lets move once first
/// ([`walls_spending`] with no least cost). Scored as
/// [`ice_and_fire_tactics::cut::cuts`] scores its cuts.
pub fn walls(state: &State, budget: i64, limit: usize, moves: Moves) -> Vec<Cut> {
    walls_spending(state, budget, limit, moves, 0)
}

#[cfg(test)]
mod tests;
