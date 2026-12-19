//! The cheapest chain of trainings that takes a cell, aware of towers.
//!
//! A chain is a list of trainings, each on a cell next to the territory the
//! ones before it made (RULES.md, "Training"). Each cell costs the lowest
//! level that may enter it, 10 gold per level (RULES.md, "Capture"). The
//! costs of [`Reach`] are those of the state it is built from. They do not
//! change while a chain is planned on that state, except that a capture can
//! cut off an enemy tower from its HQ, whose protection then lapses; so
//! [`chain_to`] plans one training at a time and replans after each, and
//! also tries to take a nearby tower first.

use ice_and_fire_engine::map::NONE;
use ice_and_fire_engine::{Bits, Command, Outcome, State, CELLS, SIZE};

/// Cost of a cell that cannot be reached.
pub const UNREACHABLE: i64 = i64::MAX;

/// Most enemy towers [`chain_to`] tries to take on the way.
const MAX_TOWER_VARIANTS: usize = 8;

/// The cheapest cost, in gold, for a seat to take each cell by a chain of
/// trainings, on the costs of the state it was built from.
pub struct Reach {
    /// `cost[cell]`: gold to take `cell`; 0 on the sources; UNREACHABLE when no chain reaches it.
    pub cost: [i64; CELLS],
    /// `before[cell]`: the previous cell of the cheapest chain, `u8::MAX` (map::NONE) on sources and unreached cells.
    pub before: [u8; CELLS],
}

/// The cost of [`Reach::new`]`(state, seat, moves).cost[target]`: the same
/// number, found on bitboards (E015). Every cost is a multiple of 10, so the
/// cells are reached one step of 10 gold at a time, in four buckets of the
/// cells first reached at each of the next costs, and the search stops at
/// `target`.
pub fn cost_to(state: &State, seat: usize, moves: bool, target: usize) -> i64 {
    cost_to_moving(state, seat, movers(state, seat, moves), target)
}

/// [`cost_to`] where the units of `seat` on the cells `movers` (whether or
/// not `seat` is to act) each step first onto every neighbour their level
/// may enter, at no cost, as in [`reach_within_moving`].
pub fn cost_to_moving(state: &State, seat: usize, movers: Bits, target: usize) -> i64 {
    let mut cost = UNREACHABLE;
    flood_from(state, seat, movers, |step, new| {
        if new.test(target) {
            cost = 10 * step as i64;
        }
        cost != UNREACHABLE
    });
    cost
}

/// [`cost_to_moving`] when it is at most `limit`, else [`UNREACHABLE`]: the
/// search stops once the cost passes `limit` (E124), so a caller that only
/// tells costs apart up to `limit` gets the same answer for less.
pub fn cost_to_moving_within(
    state: &State,
    seat: usize,
    movers: Bits,
    target: usize,
    limit: i64,
) -> i64 {
    let mut cost = UNREACHABLE;
    flood_from(state, seat, movers, |step, new| {
        if 10 * step as i64 > limit {
            return true;
        }
        if new.test(target) {
            cost = 10 * step as i64;
        }
        cost != UNREACHABLE
    });
    cost
}

/// [`reach_within_moving`]`(state, seat, movers, budget)` and
/// [`cost_to_moving_within`]`(state, seat, movers, target, limit)` from one
/// search (E124): the same two answers.
pub fn reach_and_cost(
    state: &State,
    seat: usize,
    movers: Bits,
    budget: i64,
    target: usize,
    limit: i64,
) -> (Bits, i64) {
    let mut reached = Bits::EMPTY;
    let mut cost = UNREACHABLE;
    flood_from(state, seat, movers, |step, new| {
        let at = 10 * step as i64;
        if at > budget && (at > limit || cost != UNREACHABLE) {
            return true;
        }
        if at <= budget {
            reached |= new;
        }
        if at <= limit && cost == UNREACHABLE && new.test(target) {
            cost = at;
        }
        cost != UNREACHABLE && at + 10 > budget
    });
    (reached.and_not(state.active(seat)), cost)
}

/// [`cost_to`] when it is at most `limit`, else [`UNREACHABLE`], as
/// [`cost_to_moving_within`].
pub fn cost_to_within(state: &State, seat: usize, moves: bool, target: usize, limit: i64) -> i64 {
    cost_to_moving_within(state, seat, movers(state, seat, moves), target, limit)
}

/// The cells, other than its active cells, that `seat` can take with chains
/// of trainings costing at most `budget`: those whose
/// [`Reach::new`]`(state, seat, moves).cost` is at most `budget`, found on
/// bitboards as [`cost_to`] does.
pub fn reach_within(state: &State, seat: usize, moves: bool, budget: i64) -> Bits {
    reach_within_moving(state, seat, movers(state, seat, moves), budget)
}

/// [`reach_within`] where the units of `seat` on the cells `movers` (of any
/// seat to act) each step first onto every neighbour their level may enter,
/// at no cost, as [`Reach::new`] lets the movable units of the player to act
/// do.
pub fn reach_within_moving(state: &State, seat: usize, movers: Bits, budget: i64) -> Bits {
    let mut reached = Bits::EMPTY;
    flood_from(state, seat, movers, |step, new| {
        if 10 * step as i64 > budget {
            return true;
        }
        reached |= new;
        false
    });
    reached.and_not(state.active(seat))
}

/// The least gold for `seat` to take each cell by a chain of trainings
/// (E141), on bitboards, from one search: 10 gold a step as [`cost_to`], the
/// units of `seat` on the cells `movers` stepping first at no cost. A cell
/// no chain reaches costs [`UNREACHABLE`]; the active cells of `seat`, 0.
pub fn costs_moving(state: &State, seat: usize, movers: Bits) -> [i64; CELLS] {
    let mut costs = [UNREACHABLE; CELLS];
    flood_from(state, seat, movers, |step, new| {
        for cell in new.iter() {
            costs[cell] = 10 * step as i64;
        }
        false
    });
    costs
}

/// The first cell trained on the cheapest chain to `goal` that
/// [`Reach::new`]`(state, seat, false)` finds, when it costs at most `limit`
/// gold: `Reach::new(..).path(goal).first()`, found on bitboards. The cells
/// are reached a layer of one step of 10 gold at a time, as in [`cost_to`];
/// the chain is then walked back from `goal`, each cell's predecessor being
/// the neighbour of the layer a step of its price back with the lowest
/// index, which is the first one `Reach::new` settles.
fn first_step(state: &State, seat: usize, goal: usize, limit: i64) -> Option<usize> {
    const LAYERS: usize = 40;
    if limit / 10 >= LAYERS as i64 {
        let reach = Reach::new(state, seat, false);
        if reach.cost[goal] == UNREACHABLE || reach.cost[goal] > limit {
            return None;
        }
        return reach.path(goal).first().copied();
    }
    let mut layers = [Bits::EMPTY; LAYERS];
    let mut found = None;
    flood_from(state, seat, Bits::EMPTY, |step, new| {
        if 10 * step as i64 > limit {
            return true;
        }
        layers[step] = new;
        if new.test(goal) {
            found = Some(step);
        }
        found.is_some()
    });
    let mut steps = found?;
    let mut cell = goal;
    while steps > 0 {
        let price = usize::from(lowest_level(state, seat, cell)?);
        let before = steps.checked_sub(price)?;
        if before == 0 {
            return Some(cell);
        }
        cell = (Bits::cell(cell).neighbours() & layers[before])
            .iter()
            .next()?;
        steps = before;
    }
    None
}

/// The units that step first in a search with `moves`: the movable units of
/// `seat` when it is to act, else none.
fn movers(state: &State, seat: usize, moves: bool) -> Bits {
    if moves && seat == state.to_act() {
        state.movable_units()
    } else {
        Bits::EMPTY
    }
}

/// The bitboard search of [`cost_to`]: calls `visit(step, cells)` with the
/// cells first reached at the cost of `step` steps of 10 gold, cheapest
/// first, until `visit` returns true or no cell is left. The units of
/// `seat` on the cells `movers` step first, at no cost.
fn flood_from(
    state: &State,
    seat: usize,
    movers: Bits,
    mut visit: impl FnMut(usize, Bits) -> bool,
) {
    let max = state.league().max_level();
    // `entry[l - 1]`: the cells whose cheapest level to enter is `l`.
    let mut entry = [Bits::EMPTY; 3];
    let mut enterable = [Bits::EMPTY; 3];
    let mut seen = Bits::EMPTY;
    let by_level = state.enterable_by_level(seat);
    for level in 1..=max {
        let bits = by_level[usize::from(level) - 1];
        enterable[usize::from(level) - 1] = bits;
        entry[usize::from(level) - 1] = bits.and_not(seen);
        seen |= bits;
    }
    // `open[c]`: cells first reached at the cost of `step + c` steps; each
    // step moves them one place down.
    let mut open = [state.active(seat), Bits::EMPTY, Bits::EMPTY, Bits::EMPTY];
    let moving = movers & state.units(seat);
    for level in 1..=max {
        let these = moving & state.units_of_level(level);
        open[0] |= these.neighbours() & enterable[usize::from(level) - 1];
    }
    let [mut now, mut one, mut two, mut three] = open;
    let mut done = Bits::EMPTY;
    for step in 0.. {
        let new = now.and_not(done);
        if visit(step, new) {
            return;
        }
        done |= new;
        let next = new.neighbours().and_not(done);
        one |= next & entry[0];
        two |= next & entry[1];
        three |= next & entry[2];
        (now, one, two, three) = (one, two, three, Bits::EMPTY);
        // The cells left are looked for only when a step finds none: one
        // more empty `visit` at the end is harmless, and the check is not.
        if new.is_empty()
            && now.and_not(done).is_empty()
            && one.and_not(done).is_empty()
            && two.and_not(done).is_empty()
        {
            break;
        }
    }
}

impl Reach {
    /// Dijkstra from the seat's active cells. Entering a cell costs 10 × the
    /// lowest level L in 1..=league.max_level() with `state.enterable(seat, L)`
    /// containing it; a cell no level may enter is a wall. Moving between cells
    /// uses the 4-neighbourhood `state.map().neighbours[0]`. Own active cells are
    /// sources and are never entered. With `moves` and `seat == state.to_act()`,
    /// each cell that a movable unit of the seat (level L) may step onto
    /// (a neighbour in `enterable(seat, L)`) is also a source, at cost 0: an
    /// estimate that lets every unit go everywhere next to it at once.
    ///
    /// The cells are settled in order of (cost, index); a step costs 10, 20
    /// or 30, so the open cells are kept in four buckets of cost, as
    /// [`flood_from`] does.
    pub fn new(state: &State, seat: usize, moves: bool) -> Reach {
        let max = usize::from(state.league().max_level());
        let mut enter = [Bits::EMPTY; 3];
        let by_level = state.enterable_by_level(seat);
        enter[..max].copy_from_slice(&by_level[..max]);
        let active = state.active(seat);
        let neighbours = &state.map().neighbours[0];
        let mut cost = [UNREACHABLE; CELLS];
        let mut before = [NONE; CELLS];
        // `open[c % 4]`: the cells with a cost of `10 * c` not settled yet.
        let mut open = [Bits::EMPTY; 4];
        for cell in active.iter() {
            cost[cell] = 0;
        }
        open[0] = active;
        if moves && seat == state.to_act() {
            for from in state.movable_units().iter() {
                let Some(level) = state.unit_level(from) else {
                    continue;
                };
                let steps = Bits::cell(from).neighbours() & enter[usize::from(level) - 1];
                for cell in steps.iter() {
                    cost[cell] = 0;
                }
                open[0] |= steps;
            }
        }
        let mut settled = Bits::EMPTY;
        let mut left = open[0].count();
        let mut step = 0;
        while left > 0 {
            let here = open[step % 4];
            open[step % 4] = Bits::EMPTY;
            for cell in here.iter() {
                left -= 1;
                settled.set(cell);
                for &next in &neighbours[cell] {
                    if next == NONE {
                        break;
                    }
                    let next = usize::from(next);
                    if settled.test(next) || active.test(next) {
                        continue;
                    }
                    let Some(level) = enter[..max].iter().position(|bits| bits.test(next)) else {
                        continue;
                    };
                    let through = cost[cell] + 10 * (level as i64 + 1);
                    if through < cost[next] {
                        if cost[next] == UNREACHABLE {
                            left += 1;
                        } else {
                            open[(cost[next] / 10) as usize % 4].clear(next);
                        }
                        open[(through / 10) as usize % 4].set(next);
                        cost[next] = through;
                        before[next] = cell as u8;
                    }
                }
            }
            step += 1;
        }
        Reach { cost, before }
    }

    /// The cells of the cheapest chain to `target`, first entered first,
    /// `target` last; empty when `target` is a source or unreachable.
    pub fn path(&self, target: usize) -> Vec<usize> {
        let mut path = Vec::new();
        if target >= CELLS || self.cost[target] == UNREACHABLE {
            return path;
        }
        let mut cell = target;
        while self.before[cell] != NONE {
            path.push(cell);
            cell = usize::from(self.before[cell]);
        }
        path.reverse();
        path
    }
}

/// A chain of trainings for the player to act.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chain {
    pub commands: Vec<Command>,
    /// Gold the trainings cost.
    pub cost: i64,
}

/// The lowest level at which `seat` may enter `cell` in `state`.
fn lowest_level(state: &State, seat: usize, cell: usize) -> Option<u8> {
    (1..=state.league().max_level()).find(|&level| state.can_enter(seat, level, cell))
}

/// Trains, one cell at a time with the costs replanned after each training,
/// until `scratch` has `goal` among the active cells of `me` (or `me` has
/// won). Adds to `commands` and `spent`. False when no chain within `budget`
/// is found or a training is refused.
fn replan(
    scratch: &mut State,
    me: usize,
    goal: usize,
    budget: i64,
    commands: &mut Vec<Command>,
    spent: &mut i64,
) -> bool {
    loop {
        if scratch.outcome() == Some(Outcome::Win(me)) {
            return true;
        }
        if scratch.owned(me).test(goal) && scratch.active(me).test(goal) {
            return true;
        }
        let Some(cell) = first_step(scratch, me, goal, budget - *spent) else {
            return false;
        };
        let Some(level) = lowest_level(scratch, me, cell) else {
            return false;
        };
        let command = Command::Train {
            level,
            x: (cell % SIZE) as u8,
            y: (cell / SIZE) as u8,
        };
        if !scratch.apply(command) {
            return false;
        }
        *spent += 10 * i64::from(level);
        commands.push(command);
    }
}

/// The chain that takes each of `goals` in turn, within `budget` in all.
fn attempt(state: &State, me: usize, goals: &[usize], budget: i64) -> Option<Chain> {
    let mut scratch = state.clone();
    let mut commands = Vec::new();
    let mut spent = 0;
    for &goal in goals {
        if !replan(&mut scratch, me, goal, budget, &mut commands, &mut spent) {
            return None;
        }
    }
    (spent <= budget).then_some(Chain {
        commands,
        cost: spent,
    })
}

/// The cheapest chain of trainings found by which the player to act takes
/// `target`, costing at most `budget` gold, or None.
///
/// The plain attempt trains along the cheapest path of [`Reach`], replanned
/// after each training. Up to 8 enemy towers (the nearest to `target` that
/// the first [`Reach`] can reach) are also tried as a stop on the way, since
/// taking a tower, or cutting it off, can make the cells it protected
/// cheaper. The cheapest successful attempt wins, the plain one on a tie.
/// Applying its commands in order to `state` succeeds, and then `target` is
/// the player's (or the player has won).
/// The fewest cells not owned by `me` on a path from its active cells to
/// `target`: each is one training of at least 10 gold in any chain, so
/// that 10 times this bounds the cost of every chain from below.
/// `i64::MAX / 20` when no path reaches it.
pub fn trainings_needed(state: &State, me: usize, target: usize) -> i64 {
    let valid = state.map().valid;
    let owned = state.owned(me) & valid;
    let close = |mut cur: Bits| loop {
        let next = cur | (cur.neighbours() & owned);
        if next == cur {
            return cur;
        }
        cur = next;
    };
    let mut cur = close(state.active(me));
    let mut steps = 0;
    while !cur.test(target) {
        let new = cur.neighbours().and_not(cur) & valid;
        if new.is_empty() {
            return i64::MAX / 20;
        }
        cur = close(cur | new);
        steps += 1;
    }
    steps
}

pub fn chain_to(state: &State, target: usize, budget: i64) -> Option<Chain> {
    if budget < 0 || state.outcome().is_some() || target >= CELLS || state.map().void.test(target) {
        return None;
    }
    let me = state.to_act();
    if state.owned(me).test(target) && state.active(me).test(target) {
        return Some(Chain {
            commands: Vec::new(),
            cost: 0,
        });
    }
    // Every chain trains each cell not ours on its path, 10 gold at least
    // each: when the gold cannot pay for the shortest path, no chain can,
    // and the search of `Reach` and of the tower variants is skipped.
    if 10 * trainings_needed(state, me, target) > budget {
        return None;
    }
    let mut best = attempt(state, me, &[target], budget);
    let first = Reach::new(state, me, false);
    let mut towers: Vec<usize> = (state.towers() & state.owned(1 - me))
        .iter()
        .filter(|&tower| tower != target && first.cost[tower] != UNREACHABLE)
        .collect();
    towers.sort_by_key(|&tower| (state.map().distance(tower, target), tower));
    towers.truncate(MAX_TOWER_VARIANTS);
    for tower in towers {
        if let Some(chain) = attempt(state, me, &[tower, target], budget) {
            if best.as_ref().is_none_or(|top| chain.cost < top.cost) {
                best = Some(chain);
            }
        }
    }
    best
}

#[cfg(test)]
mod tests;
