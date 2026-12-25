//! The bot's hand-made evaluation of a state, from the point of view of
//! `seat`: [`eval_beside`], a part of the score beside the networks of
//! [`crate::net`]. The searches, the actions and the networks use the counts
//! made here ([`reach`], [`threatened`], [`exposed_cut`]).
//!
//! It starts as the shared static evaluation
//! (`ice_and_fire_tactics::eval::evaluate`: what each side has, the threat to
//! the HQ and how far each side is from affording the chain to the other's
//! HQ). Terms of the bot's own go here, each documented. Those that earned
//! nothing beside the networks (E222) are in `whole`, with the evaluation as a
//! whole, for the analysis tools:
//!
//! - **Level-2 units** (E020): a level-2 unit costs 4 gold of upkeep a turn
//!   against 1 for a level-1 one, and in v008's games a side with more of
//!   them than the score said won less often: each counts [`LEVEL2_DISCOUNT`]
//!   less than its training cost, 5 in all.
//! - **Threatened cells** (E023): in v009's games a cut the enemy could
//!   first afford with one more income was made within one turn about a
//!   quarter of the time, so a cell it can take at its next turn counts 0.75
//!   of a cell's value (4 as a cell, 3 as its income): [`threatened`] cells
//!   cost a side `7 / 4` each (`5 / 4` since E037).
//! - **Units' moves** (E037): the threatened cells of E023 were those the
//!   enemy's chains of trainings reach, so a unit at the front threatened
//!   nothing, though a move costs no gold. The enemy's units on its active
//!   cells of at least level [`MOVER_LEVEL`] now step first onto every
//!   neighbour they may enter, as `ice_and_fire_tactics::chain::Reach` lets
//!   units do, and the chains go on from there; a threatened cell costs
//!   [`THREAT_QUARTERS`] quarters.
//! - **Moves toward the HQ** (E043): the chain to the enemy HQ behind the
//!   pressure term and [`standing`] left moves out; with
//!   [`MARGIN_MOVER_LEVEL`], a side's units of that level or more on its
//!   active cells step first, at no cost, as in E037's reach.
//! - **Upkeep of strong units** (E036): the shared evaluation counts income
//!   three times, and income is net of upkeep, so a level-3 unit (upkeep 20)
//!   costs 60 there and a level-2 unit (upkeep 4) 12, beyond their training
//!   cost: a level-3 training scores about -50 before what it takes. Each
//!   level-2 and level-3 unit on an active cell gives back the upkeep of
//!   the turns beyond [`UPKEEP_TURNS`].
//! - **Tower wall** (E068): in its CodinGame games against us, zasmu guards
//!   75 to 85% of its frontier cells with towers (the other top players and
//!   we about 50%) and keeps its upkeep low. Each active cell of a side next
//!   to an enemy cell that is one of its active towers or next to one counts
//!   [`WALL`] more ([`wall`]).
//! - **The opening's goal** (E073): the planned opening, which played the
//!   first turns up to v049, chose its plans by the share of the contested
//!   band they claim (cells within [`GOAL_BAND`] rings of the frontline,
//!   `ice_and_fire_opening::solo::rings`); this keeps it in the search. Until game turn
//!   [`GOAL_UNTIL`], band cells near a side's land, held by it, guarded by
//!   its towers, and the middle chokes it holds count for it ([`goal`]).
//! - **Level 3s at the front** (E163): each level-3 unit of a side on its
//!   active cells next to the enemy's land counts [`L3_FRONT`] for it
//!   ([`front_threes`]), so that an enemy level 3 at our front is killed
//!   sooner and ours are used to break the enemy's tower walls; each part
//!   only once the free cells of the map are few enough ([`L3_OWN_FROM`],
//!   [`L3_ENEMY_FROM`]).

use ice_and_fire_engine::{Bits, Outcome, State};
use ice_and_fire_tactics::chain::reach_within_moving;
use ice_and_fire_tactics::eval::{level_counts, pressure, side_parts_with};

#[cfg(test)]
mod tests;
#[cfg(feature = "analysis")]
pub mod whole;

/// E141: the game turn from which the switches that curb the level-1
/// trainings count ([`CROWD`], [`CROWD_BACK`], [`L1_OVER`], and the generator's
/// `DEAD_END`): 9 before E189. E189: 8, with the rest of E188's low corner.
pub const SPAWN_FROM: u32 = 8;

/// The lowest level of a unit whose moves count in [`exposed`] (E037): 1 to
/// 3, or 4 for none (v016). Level 2 won the screening.
pub const MOVER_LEVEL: u8 = 2;

/// What a threatened cell costs its side, in quarters: 7 in E023 (a quarter
/// of a cell's value of 7), 5 since E037, which finds more of them. E189: 6,
/// with the rest of E190's step.
pub const THREAT_QUARTERS: i64 = 6;

/// E199: the share, in percent, of the threats term ([`THREAT_QUARTERS`])
/// that counts for the side not to act, whose threats wait a turn while the
/// side to act can meet them; 100 counts both sides alike (v045 and v046,
/// E199 screened 25 and 50).
pub const THREAT_IDLE_PCT: i64 = 100;

/// The threats term: [`THREAT_QUARTERS`] for each active cell of the enemy
/// that `seat` can take at its next turn (`theirs`), less as much for each of
/// its own the enemy can take (`ours`), the side not to act counting
/// [`THREAT_IDLE_PCT`] of it.
pub(crate) fn threat_points(state: &State, seat: usize, ours: Bits, theirs: Bits) -> i64 {
    let (theirs, ours) = (i64::from(theirs.count()), i64::from(ours.count()));
    if THREAT_IDLE_PCT == 100 {
        return THREAT_QUARTERS * (theirs - ours) / 4;
    }
    let share = |side: usize| {
        if side == state.to_act() {
            100
        } else {
            THREAT_IDLE_PCT
        }
    };
    THREAT_QUARTERS * (theirs * share(seat) - ours * share(1 - seat)) / 400
}

/// E204: the share, in percent, of the threats term ([`THREAT_QUARTERS`])
/// for each active cell of the side to act that the other side reaches only
/// through its movers the side to act can take first: 100 before E204, 50
/// since E211.
pub const KILLABLE_MOVER_PCT: i64 = 50;

/// The threats term given back for the cells of the side to act that the
/// other side reaches only through [`movers`] on cells the side to act can
/// take (E204), for `seat` or against it: `movers` and `reaches` are each
/// side's movers and next turn's reach, `seat`'s first.
pub(crate) fn killable_relief(
    state: &State,
    seat: usize,
    movers: &[Bits; 2],
    reaches: &[Bits; 2],
) -> i64 {
    if KILLABLE_MOVER_PCT == 100 {
        return 0;
    }
    let acting = state.to_act();
    let (idle_at, acting_at) = if acting == seat { (1, 0) } else { (0, 1) };
    let killable = movers[idle_at] & reaches[acting_at];
    if killable.is_empty() {
        return 0;
    }
    let idle = 1 - acting;
    let budget = state.gold(idle) + state.income(idle);
    let all = reaches[idle_at];
    let safe = reach_within_moving(state, idle, movers[idle_at].and_not(killable), budget);
    let lost = i64::from((all.and_not(safe) & state.active(acting)).count());
    let relief = THREAT_QUARTERS * (100 - KILLABLE_MOVER_PCT) * lost / 400;
    if acting == seat {
        relief
    } else {
        -relief
    }
}

/// The units of `seat` whose moves count in [`exposed`]: those on its active
/// cells of at least [`MOVER_LEVEL`], all of which may move at its next turn.
pub(crate) fn movers(state: &State, seat: usize) -> Bits {
    movers_from(state, seat, MOVER_LEVEL)
}

/// The units of `seat` on its active cells of at least level `from` (none
/// when `from` is above 3).
pub(crate) fn movers_from(state: &State, seat: usize, from: u8) -> Bits {
    let mut movers = Bits::EMPTY;
    if from > 3 {
        return movers;
    }
    for level in from.max(1)..=3 {
        movers |= state.units_of_level(level);
    }
    movers & state.units(seat) & state.active(seat)
}

/// The cells, other than its active cells, that `side` can take at its next
/// turn: those its chains of trainings reach for its gold plus its income,
/// after its [`movers`] step (E037; the pressure term leaves moves out).
pub fn reach(state: &State, side: usize) -> Bits {
    let budget = state.gold(side) + state.income(side);
    reach_within_moving(state, side, movers(state, side), budget)
}

/// The active cells of `seat` that the enemy can take at its next turn
/// ([`reach`]).
pub(crate) fn exposed(state: &State, seat: usize) -> Bits {
    reach(state, 1 - seat) & state.active(seat)
}

/// The number of active cells of `seat` that the enemy can take at its next
/// turn ([`exposed`]).
pub fn threatened(state: &State, seat: usize) -> i64 {
    i64::from(exposed(state, seat).count())
}

/// The slot of a cache of [`weakness`] of the territory `active` for the
/// enemy's `other` (its land or its joints) and `seat`.
fn slot_of(active: Bits, other: Bits, seat: usize, slots: usize) -> usize {
    let [a, b, c] = active.words();
    let [e, f, g] = other.words();
    let mut hash = (a
        ^ b.rotate_left(21)
        ^ c.rotate_left(42)
        ^ (e ^ f.rotate_left(13) ^ g.rotate_left(37)).wrapping_mul(0x2545_f491_4f6c_dd1d)
        ^ seat as u64)
        .wrapping_mul(0x9e37_79b9_7f4a_7c15);
    hash ^= hash >> 29;
    (hash as usize) & (slots - 1)
}

/// The cells of `active` whose removal might cut off others, for all cells
/// at once, with bitwise operations only. Around a cell, its held
/// neighbours (north, east, south, west) and the 4 corners between them
/// form a ring; two neighbours a quarter-turn apart are joined on the ring
/// when the corner between them is held. If the held neighbours make one
/// piece on the ring (or none), taking the cell away cuts nothing off: a
/// path through it can go round it (digital topology's test of a cell that
/// can be removed without changing the connectivity). The held neighbours
/// make one piece or none exactly when their number less the number of
/// joined pairs is at most 1 (a ring held all round: 4 less 4). Both
/// numbers are added on bit planes, three bits each, and subtracted the
/// same way; the cells left are those where the difference is 2 or more.
fn possibly_cut(active: Bits) -> Bits {
    // The planes: `n` holds the cells whose northern neighbour is held.
    let n = active.shift_down();
    let s = active.shift_up();
    let e = active.shift_left();
    let w = active.shift_right();
    let ne = e.shift_down();
    let nw = w.shift_down();
    let se = e.shift_up();
    let sw = w.shift_up();
    let joined = [n & ne & e, e & se & s, s & sw & w, w & nw & n];
    let xor = |a: Bits, b: Bits| (a | b).and_not(a & b);
    // Three-bit sums of four one-bit planes.
    let add4 = |[a, b, c, d]: [Bits; 4]| {
        let (s1, c1) = (xor(a, b), a & b);
        let (s2, c2) = (xor(c, d), c & d);
        let t = s1 & s2;
        let c12 = xor(c1, c2);
        (xor(s1, s2), xor(c12, t), (c1 & c2) | (t & c12))
    };
    let (h0, h1, h2) = add4([n, e, s, w]);
    let (e0, e1, e2) = add4(joined);
    // h - e, which is never negative: at least 2 when bit 1 or bit 2 is set.
    let b0 = e0.and_not(h0);
    let x1 = xor(h1, e1);
    let d1 = xor(x1, b0);
    let b1 = e1.and_not(h1) | b0.and_not(x1);
    let d2 = xor(xor(h2, e2), b1);
    active & (d1 | d2)
}

/// E196: what a cell that one capture of the enemy's next turn would cut
/// off costs its side, in quarters ([`exposed_cut`]): 0 for none (v045), 4
/// since E199. In the CodinGame games, a side's units next to the enemy's
/// land that the enemy cannot kill or cut off, by the cells one of their
/// steps would cut off, went with that side's land four turns later (+1.1 to
/// +1.5 cells for each such cell, beyond the land and gold it held), while
/// the threatened cells' term counts only the cells taken, not those cut off.
pub const CUT_THREAT_QUARTERS: i64 = 4;
/// E196: the share, in percent, of the training cost of the units on the
/// cells a cut threat would cut off that counts with them, in points.
pub const CUT_THREAT_UNIT_PCT: i64 = 0;

/// The units on cut-off cells that [`exposed_cut`] prices: the side's
/// units, those of level 2 or 3, and those of level 3 (all empty when
/// [`CUT_THREAT_UNIT_PCT`] is 0).
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct CutUnits {
    pub all: Bits,
    pub strong: Bits,
    pub threes: Bits,
}

impl CutUnits {
    /// The units of `side` that [`exposed_cut`] prices.
    pub fn of(state: &State, side: usize) -> CutUnits {
        if CUT_THREAT_UNIT_PCT == 0 {
            return CutUnits {
                all: Bits::EMPTY,
                strong: Bits::EMPTY,
                threes: Bits::EMPTY,
            };
        }
        let all = state.units(side) & state.active(side);
        let threes = all & state.units_of_level(3);
        CutUnits {
            all,
            strong: all & state.units_of_level(2) | threes,
            threes,
        }
    }

    /// The training cost of the units on `cells`.
    fn cost(&self, cells: Bits) -> i64 {
        10 * i64::from((self.all & cells).count())
            + 10 * i64::from((self.strong & cells).count())
            + 10 * i64::from((self.threes & cells).count())
    }
}

/// The most that a capture of one cell of `exposed` cuts off from `root`
/// in `active` (the land of the side whose HQ is `root`), the captured cell
/// left out, in quarters of a point: [`CUT_THREAT_QUARTERS`] a cell and
/// [`CUT_THREAT_UNIT_PCT`]% of the training cost of `units` on them; by the
/// floods of [`weakness_joints`], each territory, set of joints and units
/// searched once ([`CUTS`]).
pub fn exposed_cut(active: Bits, root: usize, exposed: Bits, units: CutUnits) -> i64 {
    if !active.test(root) {
        return 0;
    }
    let [a, b, c] = active.words();
    let at = (a ^ b.rotate_left(16) ^ c.rotate_left(32)).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 56;
    let joints = JOINTS_OF.with(|cache| {
        let mut cache = cache.borrow_mut();
        let entry = &mut cache[at as usize];
        if entry.0 != active {
            *entry = (active, possibly_cut(active));
        }
        entry.1
    });
    let left = (joints & exposed).and_not(Bits::cell(root));
    if left.is_empty() {
        return 0;
    }
    let index = slot_of(active, left | units.all, root.min(1), CUT_SLOTS);
    let hit = CUTS.with(|cache| {
        let slot = &cache.borrow()[index];
        (slot.0 == active && slot.1 == left && slot.2 == units).then_some(slot.3)
    });
    if let Some(value) = hit {
        return value;
    }
    let value = most_cut(active, root, left, units);
    CUTS.with(|cache| cache.borrow_mut()[index] = (active, left, units, value));
    value
}

/// Slots of the cache of [`exposed_cut`], a power of two.
const CUT_SLOTS: usize = 1 << 12;

/// An empty slot of [`CUTS`].
const NO_CUT: (Bits, Bits, CutUnits, i64) = (
    Bits::EMPTY,
    Bits::EMPTY,
    CutUnits {
        all: Bits::EMPTY,
        strong: Bits::EMPTY,
        threes: Bits::EMPTY,
    },
    -1,
);

thread_local! {
    /// [`possibly_cut`] by territory: a side's is often the one of the
    /// position scored before. No cell of an empty one is a joint.
    static JOINTS_OF: std::cell::RefCell<[(Bits, Bits); 256]> =
        const { std::cell::RefCell::new([(Bits::EMPTY, Bits::EMPTY); 256]) };
    /// [`exposed_cut`] by territory, joints looked at and units (the HQ is
    /// the one the territory holds).
    static CUTS: std::cell::RefCell<Vec<(Bits, Bits, CutUnits, i64)>> =
        std::cell::RefCell::new(vec![NO_CUT; CUT_SLOTS]);
}

/// The most that taking one cell of `left` away from `active` cuts off from
/// `root`, priced as [`exposed_cut`] says, with the layered floods of
/// [`weakness_joints`].
fn most_cut(active: Bits, root: usize, mut left: Bits, units: CutUnits) -> i64 {
    let price = |lost: Bits| {
        CUT_THREAT_QUARTERS * i64::from(lost.count())
            + 4 * CUT_THREAT_UNIT_PCT * units.cost(lost) / 100
    };
    let mut most = 0i64;
    let mut seen = Bits::cell(root);
    while !left.is_empty() {
        let layer = (seen.neighbours() & active).and_not(seen);
        if layer.is_empty() {
            for v in left.iter() {
                most = most.max(price(active.and_not(seen | Bits::cell(v))));
            }
            break;
        }
        for v in (layer & left).iter() {
            let rest = active.and_not(Bits::cell(v));
            let mut region = seen;
            loop {
                let next = (region | region.neighbours()) & rest;
                if next == region {
                    break;
                }
                region = next;
            }
            most = most.max(price(rest.and_not(region)));
        }
        left = left.and_not(layer);
        seen |= layer;
    }
    most
}

/// How much less than its training cost a level-2 unit is worth (E020).
pub const LEVEL2_DISCOUNT: i64 = 15;

/// The turns of upkeep the evaluation charges for a level-2 and a level-3
/// unit (E036); the shared evaluation charges 3, its weight of income.
pub const UPKEEP_TURNS: [i64; 2] = [3, 1];

/// The upkeep of a level-2 and a level-3 unit (RULES.md, "Income").
const UPKEEP: [i64; 2] = [4, 20];

/// The units of `seat` on its active cells, by level.
fn on_active(state: &State, seat: usize) -> [i64; 3] {
    level_counts(state, state.units(seat) & state.active(seat))
}

/// What the level-2 and level-3 units of a side on its active cells, whose
/// counts by level are given, count beyond the shared evaluation: less
/// [`LEVEL2_DISCOUNT`] each level 2 (E020), plus the upkeep of the turns
/// beyond [`UPKEEP_TURNS`] (E036).
fn strong_units_of([_, twos, threes]: [i64; 3]) -> i64 {
    let back = |level: usize| (3 - UPKEEP_TURNS[level]) * UPKEEP[level];
    -LEVEL2_DISCOUNT * twos + back(0) * twos + back(1) * threes
}

/// The lowest level of a unit whose moves count in the chain to the enemy
/// HQ of the pressure term and of [`standing`] (E043): 1 to 3, or 4 for
/// none (v019). Level 2 won the screening.
pub const MARGIN_MOVER_LEVEL: u8 = 2;

/// What each step of a level 1 unit's distance to the nearest cell it could
/// take, beyond the first, costs its side (E121): 0 for nothing (v035).
/// [`idle`] counts the distance to the nearest cell that is not the side's,
/// and a unit on the border is next to an enemy cell even when a unit or a
/// tower makes it untakeable, so it pays nothing there; in 1,204 games
/// against zasmu, our level 1 units stood still 7.4 points more often than
/// his, on the border and on a joint above all. 2 before E189. E189: 1, with
/// the rest of E190's step.
pub const STUCK_STEP: i64 = 1;

/// The game turn from which [`stuck`] counts (E121): 9 before E189. E189: 7,
/// with the rest of E190's step.
pub const STUCK_FROM: u32 = 7;

/// The farthest distance [`stuck`] counts (E121): a unit farther, or with no
/// takeable cell over its side's land, is at this distance. 3 before E189.
/// E189: 2, with the rest of E190's step.
pub const STUCK_CAP: i64 = 2;

/// Whether a unit with an enemy unit within 2 steps pays nothing in
/// [`stuck`], since it guards (E121).
pub const STUCK_GUARD: bool = false;

/// What a level-1 unit of the side to act pays when it ends the turn next
/// to a takeable cell while it could still have moved (E121): it waited
/// beside land it could take. 0 for nothing.
pub const STUCK_PARK: i64 = 0;

/// What the level 1 units of `seat` on its active cells cost it for standing
/// away from a cell they could take (E121), by the switches above.
pub(crate) fn stuck(state: &State, seat: usize) -> i64 {
    stuck_with(
        state,
        seat,
        (STUCK_STEP, STUCK_FROM, STUCK_CAP, STUCK_GUARD, STUCK_PARK),
    )
}

/// [`stuck`] with the switches `(step, from, cap, guard)`: from game turn
/// `from`, each level 1 unit of `seat` on its active cells costs `step` for
/// every step of its distance, beyond the first, to the nearest cell that a
/// level 1 unit of `seat` may enter and that is not its own (a free neutral
/// cell, or an enemy cell with no unit, no tower and no tower beside it),
/// counted over its side's land and those cells, up to `cap`; with `guard`,
/// a unit with an enemy unit within 2 steps costs nothing.
pub(crate) fn stuck_with(
    state: &State,
    seat: usize,
    (step, from, cap, guard, park): (i64, u32, i64, bool, i64),
) -> i64 {
    if step == 0 || state.game_turn() < from {
        return 0;
    }
    let valid = state.map().valid;
    let mut units = state.units(seat) & state.active(seat) & state.units_of_level(1);
    if guard {
        let mut near = state.units(1 - seat);
        for _ in 0..2 {
            near = (near | near.neighbours()) & valid;
        }
        units = units.and_not(near);
    }
    if units == Bits::EMPTY {
        return 0;
    }
    let takeable = state.enterable(seat, 1).and_not(state.owned(seat));
    let road = state.owned(seat) | takeable;
    let mut within = takeable;
    let mut counted = Bits::EMPTY;
    let mut steps = 0;
    let mut parked = 0;
    for distance in 1..cap {
        within = (within | within.neighbours()) & road;
        let here = (units & within).and_not(counted);
        steps += (distance - 1) * i64::from(here.count());
        if distance == 1 && park != 0 && seat == state.to_act() {
            parked = i64::from((here & state.movable_units()).count());
        }
        counted |= here;
        if counted == units {
            break;
        }
    }
    steps += (cap - 1) * i64::from(units.and_not(counted).count());
    step * steps + park * parked
}

/// What each frontier cell of a side guarded by one of its towers counts
/// (E068): 0 for nothing (v027).
pub const WALL: i64 = 8;

/// The active cells of `seat` next to an enemy cell (its frontier), and
/// those of them that are an active tower of `seat`'s or next to one.
pub fn frontier(state: &State, seat: usize) -> (Bits, Bits) {
    let active = state.active(seat);
    let front = active & state.owned(1 - seat).neighbours();
    let towers = state.towers() & active;
    (front, front & (towers | towers.neighbours()))
}

/// What the tower wall of `seat` counts (E068): [`WALL`] for each of its
/// frontier cells guarded by one of its towers.
pub(crate) fn wall(state: &State, seat: usize) -> i64 {
    if WALL == 0 || (state.towers() & state.active(seat)).is_empty() {
        return 0;
    }
    WALL * i64::from(frontier(state, seat).1.count())
}

/// The opening's goal kept in the search (E073), as weights of its parts,
/// each counted for `seat` less for the enemy, until [`GOAL_UNTIL`]; all 0
/// for nothing (v029). Band cells are those within [`GOAL_BAND`] rings of
/// the frontline.
///
/// - [`GOAL`]: each band cell at least [`GOAL_MARGIN`] steps nearer the
///   side's active land than the enemy's (being near: 0 steps is v029's
///   tie rule, a strict nearness);
/// - [`GOAL_OWNED`]: each band cell the side holds actively;
/// - [`GOAL_GUARD`]: each band cell it holds that is one of its active
///   towers or next to one (a tower stops units below level 3);
/// - [`GOAL_CHOKE`]: each middle choke it holds actively.
pub const GOAL: i64 = 0;
/// See [`GOAL`].
pub const GOAL_MARGIN: u8 = 1;
/// See [`GOAL`].
pub const GOAL_OWNED: i64 = 4;
/// See [`GOAL`].
pub const GOAL_GUARD: i64 = 0;
/// See [`GOAL`].
pub const GOAL_CHOKE: i64 = 0;
/// The last game turn at which the goal counts: 14 since E076 (10 in v030).
pub const GOAL_UNTIL: u32 = 14;
/// The band's width: cells within this many rings of the frontline.
pub const GOAL_BAND: i64 = 2;

/// The map's band cells and middle chokes, computed once a map.
struct GoalZones {
    valid: Bits,
    band: Bits,
    chokes: Bits,
}

thread_local! {
    static GOAL_ZONES: std::cell::RefCell<Option<GoalZones>> =
        const { std::cell::RefCell::new(None) };
}

/// The band cells and middle chokes of `state`'s map.
pub fn goal_zones(state: &State) -> (Bits, Bits) {
    GOAL_ZONES.with(|cell| {
        let mut zones = cell.borrow_mut();
        let valid = state.map().valid;
        if zones.as_ref().is_none_or(|z| z.valid != valid) {
            let rings = ice_and_fire_opening::solo::rings(state);
            let mut band = Bits::EMPTY;
            for c in valid.iter() {
                if rings[c] <= GOAL_BAND {
                    band.set(c);
                }
            }
            *zones = Some(GoalZones {
                valid,
                band,
                chokes: ice_and_fire_opening::solo::middle_chokes(state),
            });
        }
        zones
            .as_ref()
            .map_or((Bits::EMPTY, Bits::EMPTY), |z| (z.band, z.chokes))
    })
}

/// The cells of `seat` a tower guards: its active towers and their
/// neighbours among its active cells.
fn guarded(state: &State, seat: usize) -> Bits {
    let active = state.active(seat);
    let towers = state.towers() & active;
    (towers | towers.neighbours()) & active
}

/// The opening's goal for `seat` (E073), see [`GOAL`]; 0 after
/// [`GOAL_UNTIL`].
pub fn goal(state: &State, seat: usize) -> i64 {
    if (GOAL == 0 && GOAL_OWNED == 0 && GOAL_GUARD == 0 && GOAL_CHOKE == 0)
        || state.game_turn() > GOAL_UNTIL
    {
        return 0;
    }
    let (band, chokes) = goal_zones(state);
    let mut total = 0;
    if GOAL != 0 {
        let ours = ice_and_fire_opening::econ::distances(state, state.active(seat));
        let theirs = ice_and_fire_opening::econ::distances(state, state.active(1 - seat));
        let mut net = 0;
        for c in band.iter() {
            let (a, b) = (ours[c], theirs[c]);
            if a != u8::MAX && a.saturating_add(GOAL_MARGIN) <= b {
                net += 1;
            } else if b != u8::MAX && b.saturating_add(GOAL_MARGIN) <= a {
                net -= 1;
            }
        }
        total += GOAL * net;
    }
    let count = |bits: Bits| i64::from(bits.count());
    let (mine, theirs) = (state.active(seat), state.active(1 - seat));
    total += GOAL_OWNED * (count(mine & band) - count(theirs & band));
    if GOAL_GUARD != 0 {
        total += GOAL_GUARD
            * (count(guarded(state, seat) & band) - count(guarded(state, 1 - seat) & band));
    }
    total += GOAL_CHOKE * (count(mine & chokes) - count(theirs & chokes));
    total
}

/// E163: what each level-3 unit of a side on its active cells next to the
/// enemy's active land counts for it: an enemy level 3 at our front can take
/// any cell or unit of ours at its next turn, tower or not, and in v043's
/// CodinGame games we killed zasmu's at our next turn only 34 to 43% of the
/// time though we could pay for a level 3 nearly 9 times in 10. 0 for
/// nothing (v043).
pub const L3_FRONT: i64 = 20;
/// See [`L3_FRONT`]: the side's own level 3s at the front count for it once
/// the free cells of the map (owned by neither side) are at most this many
/// (`u32::MAX`: always; `None`: never). 30 before E189, which takes 45, with
/// the rest of E190's step.
pub const L3_OWN_FROM: Option<u32> = Some(45);
/// See [`L3_FRONT`]: the enemy's level 3s at the side's front count against
/// it once the free cells are at most this many, as [`L3_OWN_FROM`].
pub const L3_ENEMY_FROM: Option<u32> = Some(30);

/// The level-3 units of `seat` on its active cells next to the enemy's
/// active land (E163, [`L3_FRONT`]).
pub(crate) fn front_threes(state: &State, seat: usize) -> i64 {
    let threes = state.units(seat) & state.active(seat) & state.units_of_level(3);
    i64::from((threes & state.active(1 - seat).neighbours()).count())
}

/// [`L3_FRONT`] for `seat`: its level 3s at the front less the enemy's, each
/// while its gate is open.
fn l3_front(state: &State, seat: usize) -> i64 {
    if L3_FRONT == 0 {
        return 0;
    }
    let free = state
        .map()
        .valid
        .and_not(state.owned(0) | state.owned(1))
        .count();
    let open = |gate: Option<u32>| gate.is_some_and(|at_most| free <= at_most);
    let mut net = 0;
    if open(L3_OWN_FROM) {
        net += front_threes(state, seat);
    }
    if open(L3_ENEMY_FROM) {
        net -= front_threes(state, 1 - seat);
    }
    L3_FRONT * net
}

/// The number of terms of the score that [`WEIGHTS`] weighs.
pub const TERMS: usize = 17;

/// The weight of each term of the score, in percent (E116): 100 is the
/// evaluation as it was, `term * weight / 100` what a term counts. In order,
/// each term being ours less theirs: the shared evaluation's five parts of
/// material (`ice_and_fire_tactics::eval::side_parts`): gold, 3 × income,
/// 4 × active cells, units by training cost, 10 × active towers; its
/// pressure term; the standing threat ([`standing`]); the debt of a side
/// that cannot pay its upkeep, twice; [`shape`]; [`strong_units_of`]; the idle
/// units ([`idle`]); the threatened cells (`THREAT_QUARTERS * threats / 4`);
/// the [`mines`]; the [`wall`]; the [`goal`]; the [`voronoi`] term; the
/// [`flank`] term. The threat of losing the HQ (`-WIN / 2`) and the finished
/// games are not weighed. A quarter of the way from 100 to the weights
/// fitted on the outcomes of 4,798 games of v034 against itself (E116): the
/// fit itself lost, a quarter, a half and three quarters of the way won.
pub const WEIGHTS: [i64; TERMS] = [
    82, 110, 124, 86, 81, 97, 123, 92, 96, 107, 126, 121, 109, 88, 100, 100, 100,
];

/// `term` at `weight` percent.
fn scaled(term: i64, weight: i64) -> i64 {
    if weight == 100 {
        term
    } else {
        term * weight / 100
    }
}

/// Words of a position's key ([`eval_words`]).
pub(crate) const KEY_WORDS: usize = 45;

/// The exact key of `state` seen from `seat`: everything a score reads of the
/// position.
#[inline(always)]
pub(crate) fn eval_words(state: &State, seat: usize) -> [u64; KEY_WORDS] {
    let mut k = [0u64; KEY_WORDS];
    let mut i = 0;
    let mut put = |b: Bits| {
        k[i..i + 3].copy_from_slice(&b.words());
        i += 3;
    };
    for s in 0..2 {
        put(state.owned(s));
        put(state.active(s));
        put(state.units(s));
    }
    for level in 1..=3u8 {
        put(state.units_of_level(level));
    }
    put(state.mines());
    put(state.towers());
    put(state.movable_units());
    put(state.map().valid);
    put(state.map().spots);
    k[39] = state.gold(0) as u64;
    k[40] = state.gold(1) as u64;
    k[41] = state.income(0) as u64;
    k[42] = state.income(1) as u64;
    k[43] = (seat as u64)
        | (state.to_act() as u64) << 2
        | (state.league() as u64) << 4
        | u64::from(state.game_turn()) << 8;
    let outcome = match state.outcome() {
        None => 0,
        Some(Outcome::Draw) => 1,
        Some(Outcome::Win(winner)) => 2 + winner as u64,
    };
    #[cfg(feature = "analysis")]
    let outcome = outcome | crate::analysis::variant_code() << 8;
    k[44] = outcome;
    k
}

/// E220: `whole::eval` of a game that goes on, without its two threats on the HQs,
/// from the margins and the reaches of both sides, `seat`'s first, found by
/// the network ([`crate::net::score`], which adds the threats itself).
pub(crate) fn eval_beside(
    state: &State,
    seat: usize,
    margins: [i64; 2],
    reaches: [Bits; 2],
) -> i64 {
    // The terms that earned something beside the network (E221's round 3):
    // not the towers, the standing threat, the debt, the shape, the idle
    // units, the mines, the level-1 units over the limit, the threats of cuts
    // and of kills.
    let sides = [seat, 1 - seat];
    let counts = sides.map(|side| on_active(state, side));
    let parts = [0, 1].map(|i| side_parts_with(state, sides[i], counts[i]));
    let movers = sides.map(|side| movers_from(state, side, MARGIN_MOVER_LEVEL));
    let (ours, theirs) = (
        reaches[1] & state.active(seat),
        reaches[0] & state.active(1 - seat),
    );
    let w = &WEIGHTS;
    let shared: i64 = (0..4)
        .map(|i| scaled(parts[0][i] - parts[1][i], w[i]))
        .sum();
    shared + scaled(pressure(margins[0]) - pressure(margins[1]), w[5]) - stuck(state, seat)
        + stuck(state, 1 - seat)
        + scaled(
            strong_units_of(counts[0]) - strong_units_of(counts[1]),
            w[9],
        )
        + scaled(
            threat_points(state, seat, ours, theirs)
                + killable_relief(state, seat, &movers, &reaches),
            w[11],
        )
        + scaled(wall(state, seat) - wall(state, 1 - seat), w[13])
        + scaled(goal(state, seat), w[14])
        + l3_front(state, seat)
}
