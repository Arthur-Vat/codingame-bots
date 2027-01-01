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

use ice_and_fire_engine::bits::{COLUMN_0, COLUMN_11, LIMB};
use ice_and_fire_engine::map::NONE;
use ice_and_fire_engine::{Bits, Command, Outcome, State, CELLS, HQ, SIZE};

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
    /// `by[cell]`: for the seat's land cut off from its HQ, the cell of the chain that joins it again; `u8::MAX` elsewhere.
    by: [u8; CELLS],
}

/// The cost of [`Reach::new`]`(state, seat, moves).cost[target]`: the same
/// number, found on bitboards (E015). Every cost is a multiple of 10, so the
/// cells are reached one step of 10 gold at a time, in four buckets of the
/// cells first reached at each of the next costs, and the search stops at
/// `target`.
pub fn cost_to(state: &State, seat: usize, moves: bool, target: usize) -> i64 {
    cost_to_within(state, seat, moves, target, UNREACHABLE)
}

/// [`cost_to`] where the units of `seat` on the cells `movers` (whether or
/// not `seat` is to act) each step first onto every neighbour their level
/// may enter, at no cost, as in [`reach_within_moving`].
pub fn cost_to_moving(state: &State, seat: usize, movers: Bits, target: usize) -> i64 {
    cost_to_moving_within(state, seat, movers, target, UNREACHABLE)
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
    reach_and_cost(state, seat, movers, -1, target, limit).1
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
    reach_and_cost(state, seat, movers, budget, 0, -1).0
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
    let mut layers = Vec::new();
    let mut found = None;
    flood_from(state, seat, Bits::EMPTY, |step, new| {
        if 10 * step as i64 > limit {
            return true;
        }
        layers.push(new);
        if new.test(goal) {
            found = Some(step);
        }
        found.is_some()
    });
    let mut steps = found?;
    let mut cell = goal;
    let asleep = state.owned(seat).and_not(state.active(seat));
    while steps > 0 {
        if asleep.test(cell) {
            // Land that came back: the cell trained next to it is the one.
            let part = joined(Bits::cell(cell), asleep);
            cell = (part.neighbours() & layers[steps])
                .and_not(asleep)
                .iter()
                .next()?;
        }
        let price = usize::from(lowest_level(state, seat, cell)?);
        let before = steps.checked_sub(price)?;
        if before == 0 {
            return Some(cell);
        }
        cell = (Bits::around(cell) & layers[before]).iter().next()?;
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

/// The words of a set of each side, side by side so that the compiler works on
/// both at once.
type Two = [[u64; 2]; 3];

/// The searches of [`reaches_and_costs`]: the cells first reached at each of four
/// costs in turn, those new at this one, those reached so far, those that the gold
/// pays, the cells to enter for each price, and each side's land that is cut off.
#[derive(Default)]
struct Floods {
    at: [Two; 4],
    new: Two,
    done: Two,
    paid: Two,
    entry: [Two; 3],
    asleep: Two,
}

impl Floods {
    /// Goes on from the cells reached at this cost, in `at[K]`, which the gold of the
    /// side `i` pays when `pays[i]` is all ones. What is left there is the land cut
    /// off next to them, which comes back at no cost.
    #[inline(never)]
    fn spread<const K: usize>(&mut self, pays: [u64; 2]) {
        let mut next = [[0; 2]; 3];
        for l in 0..3 {
            for s in 0..2 {
                self.new[l][s] = self.at[K][l][s] & !self.done[l][s];
            }
        }
        for l in 0..3 {
            for s in 0..2 {
                self.paid[l][s] |= self.new[l][s] & pays[s];
                self.done[l][s] |= self.new[l][s];
            }
        }
        for s in 0..2 {
            let [a, b, c] = [self.new[0][s], self.new[1][s], self.new[2][s]];
            let beside =
                |a: u64| a >> SIZE | a << SIZE | (a >> 1) & !COLUMN_11 | (a + a) & !COLUMN_0;
            next[0][s] = (beside(a) | b << (LIMB - SIZE)) & !self.done[0][s];
            next[1][s] = (beside(b) | c << (LIMB - SIZE) | a >> (LIMB - SIZE)) & !self.done[1][s];
            next[2][s] = (beside(c) | b >> (LIMB - SIZE)) & !self.done[2][s];
        }
        for l in 0..3 {
            for s in 0..2 {
                self.at[K][l][s] = next[l][s] & self.asleep[l][s];
                self.at[(K + 1) % 4][l][s] |= next[l][s] & self.entry[0][l][s];
                self.at[(K + 2) % 4][l][s] |= next[l][s] & self.entry[1][l][s];
                self.at[(K + 3) % 4][l][s] |= next[l][s] & self.entry[2][l][s];
            }
        }
    }
}

/// [`reach_and_cost`] for both sides at once: of `seats[i]`, whose units on
/// `movers[i]` step first, the cells that it can take for `budgets[i]` and the cost of
/// its cheapest chain to the other's HQ, when that is at most `limits[i]`.
pub fn reaches_and_costs(
    state: &State,
    seats: [usize; 2],
    movers: [Bits; 2],
    budgets: [i64; 2],
    limits: [i64; 2],
) -> [(Bits, i64); 2] {
    let sides = [0, 1].map(|i| {
        let seat = seats[i];
        let enterable = state.trainable_by_level(seat);
        let mut now = state.active(seat);
        let asleep = state.owned(seat).and_not(now);
        if !movers[i].is_empty() {
            for (level, cells) in (1..).zip(enterable) {
                let these = movers[i] & state.units(seat) & state.units_of_level(level);
                now |= these.neighbours() & cells;
            }
        }
        let [one, two, three] = enterable;
        [
            now.words(),
            asleep.words(),
            one.words(),
            two.and_not(one).words(),
            three.and_not(one | two).words(),
        ]
    });
    let two = |k: usize| [0, 1, 2].map(|limb| [sides[0][k][limb], sides[1][k][limb]]);
    let empty = Two::default();
    let mut floods = Floods {
        at: [two(0), empty, empty, empty],
        new: empty,
        done: empty,
        paid: empty,
        entry: [two(2), two(3), two(4)],
        asleep: two(1),
    };
    let none = |set: &Two| set.as_flattened().iter().fold(0, |all, word| all | word) == 0;
    let sleepers = !none(&floods.asleep);
    let goals = seats.map(|seat| {
        let goal = HQ[1 - seat];
        (goal / LIMB, 1u64 << (goal % LIMB))
    });
    let mut costs = [UNREACHABLE; 2];
    let mut ends = [0, 1].map(|i| budgets[i].max(limits[i]));
    let mut at = 0;
    for step in 0.. {
        let pays = budgets.map(|budget| u64::from(at <= budget).wrapping_neg());
        loop {
            match step % 4 {
                0 => floods.spread::<0>(pays),
                1 => floods.spread::<1>(pays),
                2 => floods.spread::<2>(pays),
                _ => floods.spread::<3>(pays),
            }
            if !sleepers || none(&floods.at[step % 4]) {
                break;
            }
        }
        for (i, (limb, bit)) in goals.into_iter().enumerate() {
            if floods.done[limb][i] & bit != 0 && costs[i] == UNREACHABLE {
                costs[i] = at;
                ends[i] = budgets[i];
            }
        }
        at += 10;
        if at > ends[0] && at > ends[1] {
            break;
        }
        // The cells left are looked for only when a step finds none.
        if none(&floods.new) {
            let left = |set: &Two| {
                let done = floods.done.as_flattened();
                set.as_flattened()
                    .iter()
                    .zip(done)
                    .any(|(set, done)| set & !done != 0)
            };
            if !floods.at.iter().any(left) {
                break;
            }
        }
    }
    [0, 1].map(|i| {
        let paid = Bits::of([0, 1, 2].map(|limb| floods.paid[limb][i]));
        let cost = if costs[i] > limits[i] {
            UNREACHABLE
        } else {
            costs[i]
        };
        (paid.and_not(state.active(seats[i])), cost)
    })
}

/// `cells`, and the parts of `asleep` that touch them or one another from there.
fn joined(mut cells: Bits, asleep: Bits) -> Bits {
    loop {
        let more = (cells.neighbours() & asleep).and_not(cells);
        if more.is_empty() {
            return cells;
        }
        cells |= more;
    }
}

/// The bitboard search of [`cost_to`]: calls `visit(step, cells)` with the
/// cells first reached at the cost of `step` steps of 10 gold, cheapest
/// first, until `visit` returns true or no cell is left. The units of
/// `seat` on the cells `movers` step first, at no cost, and the land of `seat`
/// that is cut off from its HQ comes back at no cost with the first cell next to
/// it (E229).
fn flood_from(
    state: &State,
    seat: usize,
    movers: Bits,
    mut visit: impl FnMut(usize, Bits) -> bool,
) {
    let enterable = state.trainable_by_level(seat);
    // The cells first reached at the cost of `step` steps, one more, two more
    // and three more; each step moves them one place down.
    let (mut now, mut one, mut two, mut three) =
        (state.active(seat), Bits::EMPTY, Bits::EMPTY, Bits::EMPTY);
    for (level, cells) in (1..).zip(enterable) {
        let these = movers & state.units(seat) & state.units_of_level(level);
        now |= these.neighbours() & cells;
    }
    // `entry[l - 1]`: the cells whose cheapest level to enter is `l`.
    let mut seen = Bits::EMPTY;
    let entry = enterable.map(|cells| {
        let new = cells.and_not(seen);
        seen |= cells;
        new
    });
    let asleep = state.owned(seat).and_not(state.active(seat));
    let mut done = Bits::EMPTY;
    for step in 0.. {
        let mut new = now.and_not(done);
        if !asleep.is_empty() {
            new = joined(new, asleep.and_not(done));
        }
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
        let asleep = state.owned(seat).and_not(active);
        // The land cut off from the HQ costs nothing more than the first cell
        // next to it, and leads on from that cell.
        let mut by = [NONE; CELLS];
        let mut settled = Bits::EMPTY;
        let mut left = open[0].count();
        let mut step = 0;
        while left > 0 {
            let mut here = open[step % 4];
            open[step % 4] = Bits::EMPTY;
            for cell in here.iter() {
                let part = joined(Bits::cell(cell), asleep.and_not(settled | here));
                for other in part.and_not(here).iter() {
                    if cost[other] == UNREACHABLE {
                        left += 1;
                    } else {
                        open[(cost[other] / 10) as usize % 4].clear(other);
                    }
                    cost[other] = 10 * step as i64;
                    (before[other], by[other]) = (NONE, cell as u8);
                }
                here |= part;
            }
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
                        let by = if asleep.test(cell) {
                            by[cell]
                        } else {
                            cell as u8
                        };
                        before[next] = by;
                    }
                }
            }
            step += 1;
        }
        Reach { cost, before, by }
    }

    /// The cells of the cheapest chain to `target`, first entered first,
    /// `target` last, or the cell that joins it again when it is the seat's own;
    /// empty when `target` is a source or unreachable.
    pub fn path(&self, target: usize) -> Vec<usize> {
        let mut path = Vec::new();
        if target >= CELLS || self.cost[target] == UNREACHABLE {
            return path;
        }
        let mut cell = match self.by[target] {
            NONE => target,
            by => usize::from(by),
        };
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
    let mut levels = (1..).zip(state.trainable_by_level(seat));
    levels
        .find(|(_, cells)| cells.test(cell))
        .map(|(level, _)| level)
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
    let first = costs_moving(state, me, Bits::EMPTY);
    let mut towers: Vec<usize> = (state.towers() & state.owned(1 - me))
        .iter()
        .filter(|&tower| tower != target && first[tower] != UNREACHABLE)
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
