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

use ice_and_fire_engine::state::possibly_cut;
use ice_and_fire_engine::{Bits, Outcome, State, HQ};
use ice_and_fire_tactics::chain::reach_within_moving;
use ice_and_fire_tactics::eval::{level_counts, pressure, side_parts_with};

#[cfg(test)]
mod tests;
#[cfg(feature = "analysis")]
pub mod whole;

/// The lowest level of a unit whose moves count in [`exposed`] (E037): 1 to
/// 3, or 4 for none (v016). Level 2 won the screening.
pub const MOVER_LEVEL: u8 = 2;

/// What a threatened cell costs its side, in quarters: 7 in E023 (a quarter
/// of a cell's value of 7), 5 since E037, which finds more of them. E189: 6,
/// with the rest of E190's step.
pub const THREAT_QUARTERS: i64 = 6;

/// The threats term: [`THREAT_QUARTERS`] for each active cell of the enemy
/// that a side can take at its next turn (`theirs`), less as much for each of
/// its own the enemy can take (`ours`).
pub(crate) fn threat_points(ours: Bits, theirs: Bits) -> i64 {
    THREAT_QUARTERS * (i64::from(theirs.count()) - i64::from(ours.count())) / 4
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

/// E196: what a cell that one capture of the enemy's next turn would cut
/// off costs its side, in quarters ([`exposed_cut`]): 0 for none (v045), 4
/// since E199. In the CodinGame games, a side's units next to the enemy's
/// land that the enemy cannot kill or cut off, by the cells one of their
/// steps would cut off, went with that side's land four turns later (+1.1 to
/// +1.5 cells for each such cell, beyond the land and gold it held), while
/// the threatened cells' term counts only the cells taken, not those cut off.
pub const CUT_THREAT_QUARTERS: i64 = 4;
/// The most that a capture of one cell of `exposed` cuts off from `root`
/// in `active` (the land of the side whose HQ is `root`), the captured cell
/// left out, in quarters of a point: [`CUT_THREAT_QUARTERS`] a cell; each
/// territory and set of joints flooded once ([`CUTS`]).
pub fn exposed_cut(active: Bits, root: usize, exposed: Bits) -> i64 {
    if !active.test(root) {
        return 0;
    }
    let left = (possibly_cut(active) & exposed).and_not(Bits::cell(root));
    if left.is_empty() {
        return 0;
    }
    let index = slot_of(active, left, root.min(1), CUT_SLOTS);
    let hit = CUTS.with(|cache| {
        let slot = &cache.borrow()[index];
        (slot.0 == active && slot.1 == left).then_some(slot.2)
    });
    if let Some(value) = hit {
        return value;
    }
    let value = most_cut(active, root, left);
    CUTS.with(|cache| cache.borrow_mut()[index] = (active, left, value));
    value
}

/// Slots of the cache of [`exposed_cut`], a power of two.
const CUT_SLOTS: usize = 1 << 12;

/// An empty place of [`CUTS`]: no territory has a cut of -1.
const NO_CUT: (Bits, Bits, i64) = (Bits::EMPTY, Bits::EMPTY, -1);

thread_local! {
    /// [`exposed_cut`] by territory, joints looked at and units (the HQ is
    /// the one the territory holds).
    static CUTS: std::cell::RefCell<Vec<(Bits, Bits, i64)>> =
        std::cell::RefCell::new(vec![NO_CUT; CUT_SLOTS]);
}

/// The most that taking one cell of `left` away from `active` cuts off from
/// `root`, priced as [`exposed_cut`] says, with the layered floods of
/// [`weakness_joints`].
fn most_cut(active: Bits, root: usize, mut left: Bits) -> i64 {
    let mut most = 0;
    let mut seen = Bits::cell(root);
    while !left.is_empty() {
        let beyond = active.and_not(seen);
        // One of the cells beyond is the one taken.
        if beyond.count() <= most + 1 {
            break;
        }
        let layer = seen.neighbours() & beyond;
        if layer.is_empty() {
            for v in left.iter() {
                most = most.max(beyond.and_not(Bits::cell(v)).count());
            }
            break;
        }
        for v in (layer & left).iter() {
            let rest = active.and_not(Bits::cell(v));
            // Nothing is cut off once every cell next to `v` is reached.
            let next_to = Bits::around(v) & rest;
            let mut region = seen;
            while !next_to.and_not(region).is_empty() {
                let next = (region | region.neighbours()) & rest;
                if next == region {
                    most = most.max(rest.and_not(region).count());
                    break;
                }
                region = next;
            }
        }
        left = left.and_not(layer);
        seen |= layer;
    }
    CUT_THREAT_QUARTERS * i64::from(most)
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

/// What the level 1 units of `seat` on its active cells cost it for standing
/// away from a cell they could take (E121), by the switches above.
pub(crate) fn stuck(state: &State, seat: usize) -> i64 {
    stuck_with(state, seat, (STUCK_STEP, STUCK_FROM, STUCK_CAP))
}

/// [`stuck`] with the switches `(step, from, cap)`: from game turn
/// `from`, each level 1 unit of `seat` on its active cells costs `step` for
/// every step of its distance, beyond the first, to the nearest cell that a
/// level 1 unit of `seat` may enter and that is not its own (a free neutral
/// cell, or an enemy cell with no unit, no tower and no tower beside it),
/// counted over its side's land and those cells, up to `cap`.
pub(crate) fn stuck_with(state: &State, seat: usize, (step, from, cap): (i64, u32, i64)) -> i64 {
    if state.game_turn() < from {
        return 0;
    }
    let units = state.units(seat) & state.active(seat) & state.units_of_level(1);
    if units.is_empty() {
        return 0;
    }
    let takeable = state.enterable(seat, 1).and_not(state.owned(seat));
    let road = state.owned(seat) | takeable;
    let mut within = takeable;
    let mut counted = Bits::EMPTY;
    let mut steps = 0;
    for distance in 1..cap {
        within = (within | within.neighbours()) & road;
        let here = (units & within).and_not(counted);
        steps += (distance - 1) * i64::from(here.count());
        counted |= here;
        if counted == units {
            break;
        }
    }
    steps += (cap - 1) * i64::from(units.and_not(counted).count());
    step * steps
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
    if (state.towers() & state.active(seat)).is_empty() {
        return 0;
    }
    WALL * i64::from(frontier(state, seat).1.count())
}

/// The opening's goal kept in the search (E073): what each band cell that a
/// side holds actively counts for it, until [`GOAL_UNTIL`]. Band cells are
/// those within [`GOAL_BAND`] rings of the frontline.
pub const GOAL_OWNED: i64 = 4;
/// The last game turn at which the goal counts: 14 since E076 (10 in v030).
pub const GOAL_UNTIL: u32 = 14;
/// The band's width: cells within this many rings of the frontline.
pub const GOAL_BAND: u8 = 2;

thread_local! {
    /// The valid cells of the last map seen, and its band cells.
    static BAND: std::cell::Cell<(Bits, Bits)> = const { std::cell::Cell::new((Bits::EMPTY, Bits::EMPTY)) };
}

/// The band cells of `state`'s map, those whose ring
/// (`ice_and_fire_opening::solo::rings`) is at most [`GOAL_BAND`].
pub fn band(state: &State) -> Bits {
    let map = state.map();
    let (valid, mut band) = BAND.get();
    if valid != map.valid {
        band = Bits::EMPTY;
        for cell in map.valid.iter() {
            let [a, b] = HQ.map(|hq| map.distance(hq, cell));
            if a.abs_diff(b) / 2 <= GOAL_BAND {
                band.set(cell);
            }
        }
        BAND.set((map.valid, band));
    }
    band
}

/// The opening's goal for `seat` (E073), see [`GOAL_OWNED`]; 0 after
/// [`GOAL_UNTIL`].
pub fn goal(state: &State, seat: usize) -> i64 {
    if state.game_turn() > GOAL_UNTIL {
        return 0;
    }
    let band = band(state);
    let held = |seat: usize| i64::from((state.active(seat) & band).count());
    GOAL_OWNED * (held(seat) - held(1 - seat))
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
pub const L3_OWN_FROM: u32 = 45;
/// See [`L3_FRONT`]: the enemy's level 3s at the side's front count against
/// it once the free cells are at most this many, as [`L3_OWN_FROM`].
pub const L3_ENEMY_FROM: u32 = 30;

/// The level-3 units of `seat` on its active cells next to the enemy's
/// active land (E163, [`L3_FRONT`]).
pub(crate) fn front_threes(state: &State, seat: usize) -> i64 {
    let threes = state.units(seat) & state.active(seat) & state.units_of_level(3);
    i64::from((threes & state.active(1 - seat).neighbours()).count())
}

/// [`L3_FRONT`] for `seat`: its level 3s at the front less the enemy's, each
/// while its gate is open.
fn l3_front(state: &State, seat: usize) -> i64 {
    let taken = state.owned(0) | state.owned(1);
    let free = state.map().valid.and_not(taken).count();
    let mut net = 0;
    if free <= L3_OWN_FROM {
        net += front_threes(state, seat);
    }
    if free <= L3_ENEMY_FROM {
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

/// Scratch (E227, seed 4467): shares of the terms, up to turn 8 then after: gold,
/// income, cells, units, pressure, strong units, threatened cells, goal and the level-3
/// front, as a surface with the terms' products fits studies 4459, 4460 and 4464, within
/// 50 points of the bot's then within 100.
const FORMS: [[[i64; 9]; 2]; 2] = [
    [
        [50, 50, 50, 120, 90, 150, 150, 150, 100],
        [0, 30, 0, 120, 90, 200, 200, 150, 100],
    ],
    [
        [150, 140, 150, 80, 100, 150, 100, 50, 150],
        [130, 130, 130, 70, 100, 130, 90, 100, 130],
    ],
];

/// The place of a term in [`FORMS`].
const fn term_of(name: &str) -> usize {
    match name.as_bytes() {
        b"e_gold" => 0,
        b"e_income" => 1,
        b"e_cells" => 2,
        b"e_units" => 3,
        b"e_press" => 4,
        b"e_strong" => 5,
        b"e_threat" => 6,
        b"l_three" => 8,
        _ => 7,
    }
}

/// E220: `whole::eval` of a game that goes on, without its two threats on the HQs,
/// from the margins and the reaches of both sides, `seat`'s first, found by
/// [`crate::net::score_between`], which adds the threats itself.
pub(crate) fn eval_beside(
    state: &State,
    seat: usize,
    margins: [i64; 2],
    reaches: [Bits; 2],
) -> i64 {
    // The terms that earned something beside the network (E222's round 7):
    // not the towers, the standing threat, the debt, the shape, the idle
    // units, the mines, the level-1 units over the limit, the threats of cuts
    // and of kills.
    let sides = [seat, 1 - seat];
    let counts = sides.map(|side| on_active(state, side));
    let parts = [0, 1].map(|i| side_parts_with(state, sides[i], counts[i]));
    let (ours, theirs) = (
        reaches[1] & state.active(seat),
        reaches[0] & state.active(1 - seat),
    );
    let w = &WEIGHTS;
    let late = state.game_turn() > 8;
    let form = if late {
        crate::knob!("late_form")
    } else {
        crate::knob!("early_form")
    } as usize;
    macro_rules! by {
        ($early:literal, $late:literal) => {
            if form > 0 {
                FORMS[usize::from(late)][form - 1][term_of($early)]
            } else if late {
                crate::knob!($late)
            } else {
                crate::knob!($early)
            }
        };
    }
    let shares = [
        by!("e_gold", "l_gold"),
        by!("e_income", "l_income"),
        by!("e_cells", "l_cells"),
        by!("e_units", "l_units"),
    ];
    let of = |term: i64, share: i64| {
        if share == 100 {
            term
        } else {
            term * share / 100
        }
    };
    let shared: i64 = (0..4)
        .map(|i| of(scaled(parts[0][i] - parts[1][i], w[i]), shares[i]))
        .sum();
    let strong = strong_units_of(counts[0]) - strong_units_of(counts[1]);
    shared
        + of(
            scaled(pressure(margins[0]) - pressure(margins[1]), w[5]),
            by!("e_press", "l_press"),
        )
        + of(scaled(strong, w[9]), by!("e_strong", "l_strong"))
        + of(
            scaled(threat_points(ours, theirs), w[11]),
            by!("e_threat", "l_threat"),
        )
        + of(scaled(goal(state, seat), w[14]), by!("e_goal", "l_goal"))
        + of(
            l3_front(state, seat),
            if form > 0 {
                FORMS[usize::from(late)][form - 1][term_of("l_three")]
            } else {
                crate::knob!("l_three")
            },
        )
}
