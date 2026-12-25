//! The bot's hand-made evaluation of a state, from the point of view of
//! `seat`. The network of [`crate::net`] scores the search's leaves in its
//! place since E218; it still scores finished games, and the analysis modes
//! read its terms. The searches, the actions and the network use the counts
//! made here ([`reach`], [`threatened`], [`exposed_cut`]).
//!
//! It starts as the shared static evaluation
//! (`ice_and_fire_tactics::eval::evaluate`: what each side has, the threat to
//! the HQ and how far each side is from affording the chain to the other's
//! HQ). Terms of the bot's own go here, each documented:
//!
//! - **Debt** (E003): a side whose gold plus income is below 0 loses all its
//!   units at its next start of turn (RULES.md), so twice the training cost
//!   of its units on active cells is taken from its score: once for the
//!   units the shared evaluation counts, once for the loss.
//! - **Shape** (E010): a side's territory is weak where one capture cuts
//!   cells off from its HQ. For each side, [`SHAPE`] times the number of its
//!   joints (active cells whose loss cuts others off) and the most cells
//!   one loss cuts off (`ice_and_fire_opening::solo::severed`) is taken from
//!   its score, as the opening's plans do.
//! - **Level-2 units** (E020): a level-2 unit costs 4 gold of upkeep a turn
//!   against 1 for a level-1 one, and in v008's games a side with more of
//!   them than the score said won less often: each counts [`LEVEL2_DISCOUNT`]
//!   less than its training cost, 5 in all.
//! - **Threatened cells** (E023): in v009's games a cut the enemy could
//!   first afford with one more income was made within one turn about a
//!   quarter of the time, so a cell it can take at its next turn counts 0.75
//!   of a cell's value (4 as a cell, 3 as its income): [`threatened`] cells
//!   cost a side `7 / 4` each (`5 / 4` since E037).
//! - **Mines** (E033): the shared evaluation counts a mine as its income of
//!   4, three times, 12 against the 15 gold it costs, so a climb rarely
//!   gained by building one, while the top 10 of CodinGame build one in a
//!   fifth of their games at every turn from turn 9, once their territory
//!   is large. A mine on an active cell that the enemy cannot take at its
//!   next turn counts one more for every [`MINE_PER_CELLS`] active cells of
//!   its side ([`mine_bonus`]): little on a small territory, 9 at 36 cells.
//!   Since E142, a mine the enemy can take counts it too
//!   ([`MINE_EXPOSED_SHARE`] percent).
//! - **Units' moves** (E037): the threatened cells of E023 were those the
//!   enemy's chains of trainings reach, so a unit at the front threatened
//!   nothing, though a move costs no gold. The enemy's units on its active
//!   cells of at least level [`MOVER_LEVEL`] now step first onto every
//!   neighbour they may enter, as `ice_and_fire_tactics::chain::Reach` lets
//!   units do, and the chains go on from there; a threatened cell costs
//!   [`THREAT_QUARTERS`] quarters.
//! - **Standing threat** (E042): in v014's CodinGame games the top 10 could
//!   pay, after 28% of their long chains, for a chain of trainings to our
//!   HQ at their next turn (we after 4% of ours), so that punishing their
//!   chain would leave our HQ open; the pressure term stops counting once a
//!   side can pay. A side that can pays counts [`standing`] more.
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
//! - **The opening's goal** (E073): the opening chooses its plans by the
//!   share of the contested band they claim (cells within [`GOAL_BAND`]
//!   rings of the frontline, `ice_and_fire_opening::solo::rings`), and the
//!   search takes over at game turn 7 without it. Until game turn
//!   [`GOAL_UNTIL`], band cells near a side's land, held by it, guarded by
//!   its towers, and the middle chokes it holds count for it ([`goal`]).
//! - **Both flanks** (E095): in v032's CodinGame games we hold as much land
//!   as the top players to game turn 10, but on one flank: both flanks by
//!   game turn 8 in 12 to 14% of our games against 33 to 41% of theirs.
//!   Until game turn [`FLANK_UNTIL`], a side's active cells on its weaker
//!   flank, up to [`FLANK_CAP`], count [`FLANK`] each for it ([`flank`]):
//!   off, since it lost the screening at every weight tried (4, 8, 16);
//!   E095's opening order holds both flanks instead.
//! - **Crowded units** (E141): v038 trains about 2 more level-1 units a game
//!   than zasmu from game turn [`SPAWN_FROM`]. [`crowd`] charges each level-1
//!   unit of a side on its active cells [`CROWD`] for each of the side's units
//!   next to it, and [`over`] charges each beyond [`L1_FREE`] of them
//!   [`L1_OVER`], and [`crowd_back`] charges each level-1 unit at the back
//!   of its land, next to a unit and with nothing to take or fear near it,
//!   [`CROWD_BACK`]. [`over`] is on since E141 ([`L1_FREE`] 5, [`L1_OVER`]
//!   6); [`crowd`] and [`crowd_back`] are off, as all three are in v038.
//! - **Claimed spots** (E141): from game turn [`SPAWN_FROM`] to
//!   [`SPOT_UNTIL`], each mine spot on a side's active cells that the
//!   enemy cannot take at its next turn counts [`SPOT_CLAIM`] for it
//!   ([`spot_claim`]), so that units are trained to take unclaimed spots
//!   (offered as chains by `actions::SPOT_REACH`); off (v038).
//! - **Level 3s at the front** (E163): each level-3 unit of a side on its
//!   active cells next to the enemy's land counts [`L3_FRONT`] for it
//!   ([`front_threes`]), so that an enemy level 3 at our front is killed
//!   sooner and ours are used to break the enemy's tower walls; each part
//!   only once the free cells of the map are few enough ([`L3_OWN_FROM`],
//!   [`L3_ENEMY_FROM`]).

use ice_and_fire_engine::{Bits, Outcome, State, CELLS, HQ, SIZE};
use ice_and_fire_tactics::chain::reach_within_moving;
use ice_and_fire_tactics::eval::{
    can_take_hq_now, evaluate_with_movers, evaluate_with_parts, level_counts, margin_and_reach,
    pressure, side_parts_with, WIN,
};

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

/// The active cells of a side for which each of its mines counts one more
/// than its income (E033): 4 before E189. E189: 3, with the rest of
/// E188's low corner.
pub const MINE_PER_CELLS: i64 = 3;

/// What each mine of a side with `cells` active cells counts beyond its
/// income.
pub fn mine_bonus(cells: i64) -> i64 {
    cells / MINE_PER_CELLS
}

/// E142: the share, in percent, of the bonus of [`mines`] that a mine the
/// enemy can take at its next turn counts, so that the spots nearer the
/// front are worth a mine too: 100 since E142 (screened 50 and 100), 0 in
/// v039. E189: 60, with the rest of E190's step.
pub const MINE_EXPOSED_SHARE: i64 = 60;

/// What the mines of `seat` count beyond their income: [`mine_bonus`] for
/// each on its active cells that the enemy cannot take at its next turn,
/// and [`MINE_EXPOSED_SHARE`] percent of it for each the enemy can take.
/// `exposed` is `exposed(state, seat)`.
pub(crate) fn mines(state: &State, seat: usize, exposed: Bits) -> i64 {
    let active = state.active(seat);
    let all = state.mines() & active;
    let safe = i64::from(all.and_not(exposed).count());
    let open = i64::from((all & exposed).count());
    let cells = i64::from(active.count());
    let bonus = if state.game_turn() <= EARLY_MINE_TURN {
        cells / EARLY_MINE_PER_CELLS + EARLY_MINE_BONUS
    } else {
        mine_bonus(cells)
    };
    bonus * safe + bonus * MINE_EXPOSED_SHARE * open / 100
}

/// E142: the game turn from which a side's gold above [`SURPLUS_GOLD`]
/// costs it [`SURPLUS_SHARE`] percent of the excess, so that the search
/// spends rather than keeps it.
pub const SURPLUS_FROM: u32 = 10;

/// E142: the gold a side keeps at no cost from [`SURPLUS_FROM`].
pub const SURPLUS_GOLD: i64 = 30;

/// E142: the percent of the gold above [`SURPLUS_GOLD`] that it costs: 0
/// for nothing (v039).
pub const SURPLUS_SHARE: i64 = 0;

/// What the gold of `seat` above [`SURPLUS_GOLD`] costs it (E142).
pub(crate) fn surplus(state: &State, seat: usize) -> i64 {
    if SURPLUS_SHARE == 0 || state.game_turn() < SURPLUS_FROM {
        return 0;
    }
    (state.gold(seat) - SURPLUS_GOLD).max(0) * SURPLUS_SHARE / 100
}

/// The last game turn on which a safe mine counts [`EARLY_MINE_BONUS`] more
/// and one more per [`EARLY_MINE_PER_CELLS`] active cells (E058): 0 for
/// none (v024); 15 won the screening (12 and 18 did less).
pub const EARLY_MINE_TURN: u32 = 15;

/// What a safe mine counts more until [`EARLY_MINE_TURN`] (E058): 6 won the
/// screening (4 and 8 did less). E189: 4, with the rest of E188's low corner.
pub const EARLY_MINE_BONUS: i64 = 4;

/// The active cells for which a safe mine counts one more until
/// [`EARLY_MINE_TURN`] (E058): [`MINE_PER_CELLS`] in v024.
pub const EARLY_MINE_PER_CELLS: i64 = MINE_PER_CELLS;

/// The weight of a joint and of a cell that one capture cuts off.
const SHAPE: i64 = 2;

/// Which joints the shape term counts (E081, after the diagnosis of E080:
/// a joint deep in our land, beside the HQ, made the search train units
/// behind its own lines): 0, all of them (v031); 1, only those at most
/// [`SHAPE_NEAR`] steps from the enemy's active land; 2, each weighted by
/// its distance from it, fully up to [`SHAPE_NEAR`] steps, then less and
/// less to nothing at [`SHAPE_FAR`]. 1 with 3 steps (k3) is
/// ice-and-fire-v032: +75.4 and +67.7 in screening on two seeds.
pub const SHAPE_REACH: u8 = 1;
/// See [`SHAPE_REACH`]: 3 before E189. E189: 2, with the rest of E190's step.
pub const SHAPE_NEAR: u8 = 2;
/// See [`SHAPE_REACH`].
pub const SHAPE_FAR: u8 = 6;

/// The weight in quarters of a joint `d` steps from the enemy's active land
/// by [`SHAPE_REACH`]'s rule `mode`.
pub fn joint_weight(mode: u8, near: u8, far: u8, d: u8) -> u8 {
    match mode {
        0 => 4,
        1 if d <= near => 4,
        1 => 0,
        _ if d <= near => 4,
        _ if d >= far => 0,
        _ => (4 * u32::from(far - d) / u32::from(far - near)) as u8,
    }
}

/// The weakness of `seat`'s shape: its joints plus the most cells that one
/// capture cuts off, as `ice_and_fire_opening::solo::severed` counts them,
/// each joint weighted by [`SHAPE_REACH`]. The same depth-first search,
/// with arrays of bytes and only these two numbers kept, since it runs
/// twice in every evaluation: the cells one capture cuts off do not depend
/// on the order of the search.
fn weakness(state: &State, seat: usize) -> i64 {
    let active = state.active(seat);
    // With SHAPE_REACH, the weakness also depends on the enemy's land.
    let enemy = if SHAPE_REACH == 0 {
        Bits::EMPTY
    } else {
        state.active(1 - seat)
    };
    let index = slot_of(active, enemy, seat, WEAKNESS_SLOTS);
    let hit = WEAKNESS.with(|cache| {
        let slot = &cache.borrow()[index];
        (slot.0 == active && slot.1 == enemy && slot.2 == seat as u8 + 1).then_some(slot.3)
    });
    if let Some(value) = hit {
        return value;
    }
    let value = if SHAPE_REACH == 0 {
        weakness_of(active, HQ[seat])
    } else if SHAPE_REACH == 1 {
        weakness_by_joints(state, seat, active, enemy)
    } else {
        let d = ice_and_fire_opening::econ::distances(state, enemy);
        let mut weights = [0u8; CELLS];
        for (w, &steps) in weights.iter_mut().zip(d.iter()) {
            *w = joint_weight(SHAPE_REACH, SHAPE_NEAR, SHAPE_FAR, steps);
        }
        weakness_weighted(active, HQ[seat], &weights)
    };
    WEAKNESS.with(|cache| cache.borrow_mut()[index] = (active, enemy, seat as u8 + 1, value));
    value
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

/// [`weakness`] with [`SHAPE_REACH`] 1, which is a function of the
/// territory and of its joints near the enemy's land, the cells of `near`
/// (within [`SHAPE_NEAR`] steps of the enemy's active land, as
/// `econ::distances` counts steps, through cells of the map) that
/// [`possibly_cut`] leaves: no joint, no weakness; else a second cache is
/// keyed by them, so that two enemy lands with the same joints near them
/// share a value.
fn weakness_by_joints(state: &State, seat: usize, active: Bits, enemy: Bits) -> i64 {
    let root = HQ[seat];
    if !active.test(root) {
        return 0;
    }
    let cut = possibly_cut(active).and_not(Bits::cell(root));
    if cut.is_empty() {
        return 0;
    }
    let valid = state.map().valid;
    let mut near = enemy & valid;
    for _ in 0..SHAPE_NEAR {
        near = (near | near.neighbours()) & valid;
    }
    let joints = cut & near;
    if joints.is_empty() {
        return 0;
    }
    let index = slot_of(active, joints, seat, JOINT_SLOTS);
    let hit = JOINTS.with(|cache| {
        let slot = &cache.borrow()[index];
        (slot.0 == active && slot.1 == joints && slot.2 == seat as u8 + 1).then_some(slot.3)
    });
    if let Some(value) = hit {
        return value;
    }
    let value = weakness_joints(active, root, joints);
    debug_assert_eq!(value, weakness_near(active, root, near));
    JOINTS.with(|cache| cache.borrow_mut()[index] = (active, joints, seat as u8 + 1, value));
    value
}

/// Slots of the caches of [`weakness`], powers of two: the second, of
/// [`weakness_by_joints`], holds fewer values.
const WEAKNESS_SLOTS: usize = 1 << 15;
const JOINT_SLOTS: usize = 1 << 12;

thread_local! {
    /// [`weakness`] by territory, the enemy's active land (empty when
    /// [`SHAPE_REACH`] is 0) and seat (the seat plus one, 0 for an empty
    /// slot), so that a territory a search meets again is not searched
    /// again: most actions leave one side's territory as it was. The map is
    /// not in the key: a bot plays one map, but the analysis modes, which
    /// read positions of many games in one thread, could reuse a value of
    /// another map with the same two lands.
    static WEAKNESS: std::cell::RefCell<Vec<(Bits, Bits, u8, i64)>> =
        std::cell::RefCell::new(vec![(Bits::EMPTY, Bits::EMPTY, 0, 0); WEAKNESS_SLOTS]);
    /// [`weakness_by_joints`] by territory, joints and seat, as above.
    static JOINTS: std::cell::RefCell<Vec<(Bits, Bits, u8, i64)>> =
        std::cell::RefCell::new(vec![(Bits::EMPTY, Bits::EMPTY, 0, 0); JOINT_SLOTS]);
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

/// [`weakness_weighted`] when every joint near the enemy weighs 4 quarters
/// and the others nothing ([`SHAPE_REACH`] 1), with bitwise operations:
/// the joints are looked for only among the cells of `near` that
/// [`possibly_cut`] leaves (about 4 of the 17 cells of our land near the
/// enemy's in v033's CodinGame games); each one left is taken away and the
/// land flooded again from the HQ, the cells it no longer reaches being
/// those the joint cuts off. The same value as the depth-first search.
///
/// The floods start not from the HQ alone but from every cell fewer steps
/// from it than the joint: a shortest path to such a cell holds only cells
/// nearer still, so it never passes the joint, and the flood without the
/// joint reaches it. The land is walked out from the HQ one step at a time,
/// and each joint is taken away when its step comes.
pub fn weakness_near(active: Bits, root: usize, near: Bits) -> i64 {
    if !active.test(root) {
        return 0;
    }
    let left = (possibly_cut(active) & near).and_not(Bits::cell(root));
    let value = weakness_joints(active, root, left);
    debug_assert_eq!(value, weakness_near_from_hq(active, root, near));
    value
}

/// [`weakness_near`] given its joints, the cells of `near` that
/// [`possibly_cut`] leaves, but the HQ: the value depends on `near` only
/// through them.
fn weakness_joints(active: Bits, root: usize, mut left: Bits) -> i64 {
    if !active.test(root) {
        return 0;
    }
    let total = active.count();
    let mut joints = 0i64;
    let mut most = 0i64;
    let mut add = |region: Bits| {
        let cut = i64::from(total - 1 - region.count());
        if cut > 0 {
            joints += 4;
            most = most.max(4 * cut);
        }
    };
    // `seen`: the cells fewer steps from the HQ than those of `layer`.
    let mut seen = Bits::cell(root);
    while !left.is_empty() {
        let layer = (seen.neighbours() & active).and_not(seen);
        if layer.is_empty() {
            // Joints the HQ does not reach cut off what it does not reach.
            for _ in left.iter() {
                add(seen);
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
            add(region);
        }
        left = left.and_not(layer);
        seen |= layer;
    }
    (joints + most) / 4
}

/// [`weakness_near`] with each flood from the HQ alone, as first written:
/// the check of debug builds.
fn weakness_near_from_hq(active: Bits, root: usize, near: Bits) -> i64 {
    if !active.test(root) {
        return 0;
    }
    let total = active.count();
    let mut joints = 0i64;
    let mut most = 0i64;
    for v in (possibly_cut(active) & near).iter() {
        if v == root {
            continue;
        }
        let rest = active.and_not(Bits::cell(v));
        let mut region = Bits::cell(root);
        loop {
            let next = (region | region.neighbours()) & rest;
            if next == region {
                break;
            }
            region = next;
        }
        let cut = i64::from(total - 1 - region.count());
        if cut > 0 {
            joints += 4;
            most = most.max(4 * cut);
        }
    }
    (joints + most) / 4
}

/// [`weakness`] of the territory `active` whose HQ is `root`, every joint
/// counted.
pub fn weakness_of(active: Bits, root: usize) -> i64 {
    weakness_weighted(active, root, &[4; CELLS])
}

/// [`weakness_of`] with each joint `v` weighted by `weights[v]` quarters:
/// its count and the cells it cuts off, rounded down once at the end.
pub fn weakness_weighted(active: Bits, root: usize, weights: &[u8; CELLS]) -> i64 {
    struct Dfs<'a> {
        weights: &'a [u8; CELLS],
        active: Bits,
        disc: [u8; CELLS],
        low: [u8; CELLS],
        size: [u8; CELLS],
        time: u8,
        joints: i64,
        most: i64,
    }
    fn visit(d: &mut Dfs<'_>, v: usize) -> u8 {
        d.time += 1;
        let disc = d.time;
        d.disc[v] = disc;
        let mut low = disc;
        let mut size = 1u8;
        let mut cut = 0u8;
        for w in (Bits::cell(v).neighbours() & d.active).iter() {
            if d.disc[w] == 0 {
                let sub = visit(d, w);
                size += sub;
                low = low.min(d.low[w]);
                if d.low[w] >= disc {
                    cut += sub;
                }
            } else {
                low = low.min(d.disc[w]);
            }
        }
        d.low[v] = low;
        d.size[v] = size;
        if cut > 0 && d.disc[v] > 1 {
            let w = i64::from(d.weights[v]);
            d.joints += w;
            d.most = d.most.max(w * i64::from(cut));
        }
        size
    }
    if !active.test(root) {
        return 0;
    }
    let mut d = Dfs {
        weights,
        active,
        disc: [0; CELLS],
        low: [0; CELLS],
        size: [0; CELLS],
        time: 0,
        joints: 0,
        most: 0,
    };
    visit(&mut d, root);
    (d.joints + d.most) / 4
}

/// The shape term of `seat`'s score: [`SHAPE`] times the other side's
/// weakness less its own.
pub fn shape(state: &State, seat: usize) -> i64 {
    SHAPE * (weakness(state, 1 - seat) - weakness(state, seat))
}

/// E196: what a cell that one capture of the enemy's next turn would cut
/// off costs its side, in quarters ([`exposed_cut`]): 0 for none (v045), 4
/// since E199. In the CodinGame games, a side's units next to the enemy's
/// land that the enemy cannot kill or cut off, by the cells one of their
/// steps would cut off, went with that side's land four turns later (+1.1 to
/// +1.5 cells for each such cell, beyond the land and gold it held), while
/// the threatened cells' term counts only the cells taken, not those cut off.
pub const CUT_THREAT_QUARTERS: i64 = 4;
/// E196: the share, in percent, of [`CUT_THREAT_QUARTERS`] for the side
/// that does not act next, whose cut can be met first: 0 since E199.
pub const CUT_THREAT_IDLE_PCT: i64 = 0;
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

/// E196: the cut threat term for `seat`: what one capture of ours at our
/// next turn would cut off of the enemy's land ([`exposed_cut`]), less the
/// same for ours, the side not to act counting [`CUT_THREAT_IDLE_PCT`]%.
/// `ours` and `theirs` are the active cells of each side that the other can
/// take at its next turn.
pub(crate) fn cut_threat(state: &State, seat: usize, ours: Bits, theirs: Bits) -> i64 {
    if CUT_THREAT_QUARTERS == 0 && CUT_THREAT_UNIT_PCT == 0 {
        return 0;
    }
    let share = |side: usize| {
        if side == state.to_act() {
            100
        } else {
            CUT_THREAT_IDLE_PCT
        }
    };
    let enemy = 1 - seat;
    // A side whose share is 0 needs no search.
    let gain = if share(seat) == 0 {
        0
    } else {
        exposed_cut(
            state.active(enemy),
            HQ[enemy],
            theirs,
            CutUnits::of(state, enemy),
        )
    };
    let loss = if share(enemy) == 0 {
        0
    } else {
        exposed_cut(
            state.active(seat),
            HQ[seat],
            ours,
            CutUnits::of(state, seat),
        )
    };
    (gain * share(seat) - loss * share(enemy)) / 400
}

/// E199: the share, in percent, of the training cost of the strongest enemy
/// unit that the side to act can kill at its next turn (one on an active
/// cell of the enemy in its reach), which it gains and the enemy loses: 25
/// since E199, 0 before. The side not to act counts none, as for
/// [`CUT_THREAT_IDLE_PCT`] at 0: the side to act moves first.
pub const KILL_THREAT_PCT: i64 = 25;

/// [`KILL_THREAT_PCT`] of the training cost of the strongest unit of the
/// side not to act on the cells the side to act can take (`theirs` when
/// `seat` is to act, `ours` otherwise), for `seat` or against it.
pub(crate) fn kill_threat(state: &State, seat: usize, ours: Bits, theirs: Bits) -> i64 {
    if KILL_THREAT_PCT == 0 {
        return 0;
    }
    let acting = state.to_act();
    let (cells, victim) = if acting == seat {
        (theirs, 1 - seat)
    } else {
        (ours, seat)
    };
    let prey = state.units(victim) & cells;
    let level = (1..=3u8)
        .rev()
        .find(|&level| !(prey & state.units_of_level(level)).is_empty());
    let value = level.map_or(0, |level| KILL_THREAT_PCT * 10 * i64::from(level) / 100);
    if acting == seat {
        value
    } else {
        -value
    }
}

/// E203: points for each active cell of the side not to act with two
/// neighbours or more owned by the side to act (a salient into its land)
/// that no single capture of the side to act cuts off from its HQ, until
/// game turn [`SALIENT_UNTIL`]; 0 before E203. In the CodinGame games, each
/// such cell went with about 0.4 to 1.0 more active cells four turns later
/// at game turns 8 to 12, beyond the land, gold and units held, and with
/// none after; the salients one capture cuts off went with 1.6 to 2.6 fewer.
pub const SALIENT_POINTS: i64 = 0;
/// E203: the last game turn that counts [`SALIENT_POINTS`].
pub const SALIENT_UNTIL: u32 = 12;

/// The cells of `cells` with two neighbours or more in `around`.
fn two_or_more(cells: Bits, around: Bits) -> Bits {
    let (n, s) = (around.shift_up(), around.shift_down());
    let (e, w) = (around.shift_left(), around.shift_right());
    cells & ((n & (s | e | w)) | (s & (e | w)) | (e & w))
}

/// The cells of `active` that a capture of one cell of `exposed` cuts off
/// from `root`, the captured cell left out.
fn cut_union(active: Bits, root: usize, exposed: Bits) -> Bits {
    if !active.test(root) {
        return Bits::EMPTY;
    }
    let mut out = Bits::EMPTY;
    for v in (possibly_cut(active) & exposed)
        .and_not(Bits::cell(root))
        .iter()
    {
        let rest = active.and_not(Bits::cell(v));
        let mut region = Bits::cell(root);
        loop {
            let next = (region | region.neighbours()) & rest;
            if next == region {
                break;
            }
            region = next;
        }
        out |= rest.and_not(region);
    }
    out
}

/// The active cells of `side` with two neighbours or more owned by the other
/// side that no capture of one cell of `exposed` cuts off from its HQ.
pub(crate) fn safe_salients(state: &State, side: usize, exposed: Bits) -> Bits {
    let active = state.active(side);
    let salients = two_or_more(active, state.owned(1 - side));
    if salients.is_empty() {
        return salients;
    }
    salients.and_not(cut_union(active, HQ[side], exposed))
}

/// E203: points for each salient of the side to act that no single capture
/// of the other side, were it to act, would cut off; 0 before E203. The
/// search's leaves follow the opponent's reply, so [`SALIENT_POINTS`] counts
/// the opponent's salients there, and this term ours.
pub const SALIENT_ACTING: i64 = 0;

/// [`SALIENT_POINTS`] for each safe salient of the side not to act, and
/// [`SALIENT_ACTING`] for each of the side to act, for `seat` or against
/// it; `ours` and `theirs` are the active cells of each side that the other
/// can take at its next turn.
pub(crate) fn salient(state: &State, seat: usize, ours: Bits, theirs: Bits) -> i64 {
    if (SALIENT_POINTS == 0 && SALIENT_ACTING == 0) || state.game_turn() > SALIENT_UNTIL {
        return 0;
    }
    let acting = state.to_act();
    let mut total = 0;
    for (side, points) in [(1 - acting, SALIENT_POINTS), (acting, SALIENT_ACTING)] {
        if points == 0 {
            continue;
        }
        let exposed = if side == seat { ours } else { theirs };
        let value = points * i64::from(safe_salients(state, side, exposed).count());
        total += if side == seat { value } else { -value };
    }
    total
}

/// The training cost of the units of `seat` on active cells, if it cannot
/// pay its upkeep, else 0.
pub(crate) fn debt(state: &State, seat: usize) -> i64 {
    if state.gold(seat) + state.income(seat) >= 0 {
        return 0;
    }
    ice_and_fire_tactics::eval::unit_cost(state, state.units(seat) & state.active(seat))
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

/// What the level-2 and level-3 units of `seat` count beyond the shared
/// evaluation: less [`LEVEL2_DISCOUNT`] each level 2 (E020), plus the
/// upkeep of the turns beyond [`UPKEEP_TURNS`] (E036). The evaluation counts
/// it from the counts it shares ([`strong_units_of`]); this is for the tests
/// and the analysis.
#[cfg(any(test, feature = "analysis"))]
pub fn strong_units(state: &State, seat: usize) -> i64 {
    strong_units_of(on_active(state, seat))
}

/// [`strong_units`] given the units on active cells by level.
fn strong_units_of([_, twos, threes]: [i64; 3]) -> i64 {
    let back = |level: usize| (3 - UPKEEP_TURNS[level]) * UPKEEP[level];
    -LEVEL2_DISCOUNT * twos + back(0) * twos + back(1) * threes
}

/// What a side that can pay, at its next turn, for its chain of trainings to
/// the enemy HQ counts more (E042): the enemy must keep defending. 0 for
/// nothing (v018).
pub const HQ_BONUS: i64 = 0;
/// Halves of the gold left after paying for that chain that count too (2,
/// all of it, won the screening), up
/// to [`HQ_MARGIN_CAP`] (E042). E189: 3, with the rest of E190's step.
pub const HQ_MARGIN_HALVES: i64 = 3;
/// The most of that gold counted.
pub const HQ_MARGIN_CAP: i64 = 100;

/// What a side whose margin (`ice_and_fire_tactics::eval::margin`) is
/// `margin` counts for its standing threat on the enemy HQ (E042).
pub fn standing(margin: i64) -> i64 {
    if margin < 0 {
        return 0;
    }
    HQ_BONUS + HQ_MARGIN_HALVES * margin.min(HQ_MARGIN_CAP) / 2
}

/// The lowest level of a unit whose moves count in the chain to the enemy
/// HQ of the pressure term and of [`standing`] (E043): 1 to 3, or 4 for
/// none (v019). Level 2 won the screening.
pub const MARGIN_MOVER_LEVEL: u8 = 2;

/// What each step of a unit's distance to the nearest cell that is not its
/// side's costs that side, beyond the first (E060): 0 for nothing (v025).
/// A walk through our own land toward free or enemy cells then raises the
/// score at each step, as the top bots' units walk for several turns; 2 won
/// the screening (1, 3 and 4 did a little less). E189: 1, with the rest of
/// E188's low corner.
pub const IDLE_STEP: i64 = 1;

/// The farthest distance counted (E060): 4 before E189. E189: 3, with the rest
/// of E190's step.
pub const IDLE_CAP: i64 = 3;

/// The highest level of a unit counted (E060).
pub const IDLE_LEVEL: u8 = 3;

/// What the units of `seat` on its active cells cost it for standing away
/// from the cells that are not its own (E060).
pub(crate) fn idle(state: &State, seat: usize) -> i64 {
    if IDLE_STEP == 0 {
        return 0;
    }
    let valid = state.map().valid;
    let mut units = Bits::EMPTY;
    for level in 1..=IDLE_LEVEL.min(3) {
        units |= state.units_of_level(level);
    }
    let units = units & state.units(seat) & state.active(seat);
    if units.is_empty() {
        return 0;
    }
    let mut within = valid.and_not(state.owned(seat));
    let mut counted = Bits::EMPTY;
    let mut steps = 0;
    for distance in 1..=IDLE_CAP {
        within = (within | within.neighbours()) & valid;
        let here = (units & within).and_not(counted);
        steps += (distance - 1) * i64::from(here.count());
        counted |= here;
        if counted == units {
            return IDLE_STEP * steps;
        }
    }
    steps += IDLE_CAP * i64::from(units.and_not(counted).count());
    IDLE_STEP * steps
}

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

/// E141: what each level-1 unit of a side on its active cells costs it for
/// each of the side's units on the cells next to it, from game turn
/// [`SPAWN_FROM`]; 0 for nothing (v038).
pub const CROWD: i64 = 0;

/// The crowd of `seat`'s level-1 units (E141): [`CROWD`] for each pair of a
/// level-1 unit on an active cell and a unit of `seat` on a cell next to it.
pub(crate) fn crowd(state: &State, seat: usize) -> i64 {
    if CROWD == 0 || state.game_turn() < SPAWN_FROM {
        return 0;
    }
    let units = state.units(seat);
    let ones = units & state.active(seat) & state.units_of_level(1);
    let pairs: u32 = ones
        .iter()
        .map(|cell| (Bits::cell(cell).neighbours() & units).count())
        .sum();
    CROWD * i64::from(pairs)
}

/// E141: what each level-1 unit of a side crowded at the back costs it,
/// once, from game turn [`SPAWN_FROM`]; 0 for nothing (v038). See
/// [`crowd_back`].
pub const CROWD_BACK: i64 = 0;

/// The level-1 units of `seat` on its active cells crowded at the back
/// (E141): no enemy active cell and no enemy unit within 2 steps of it over
/// valid cells, no cell next to it that a level-1 unit of `seat` could take
/// (not its own), and a unit of `seat`, of any level, on a cell next to it.
pub(crate) fn crowded_back(state: &State, seat: usize) -> Bits {
    let units = state.units(seat);
    let ones = units & state.active(seat) & state.units_of_level(1);
    if ones == Bits::EMPTY {
        return Bits::EMPTY;
    }
    let valid = state.map().valid;
    let mut near = state.active(1 - seat) | state.units(1 - seat);
    for _ in 0..2 {
        near = (near | near.neighbours()) & valid;
    }
    let takeable = state.enterable(seat, 1).and_not(state.owned(seat));
    let calm = ones.and_not(near).and_not(takeable.neighbours());
    let mut crowded = Bits::EMPTY;
    for cell in calm.iter() {
        if (Bits::cell(cell).neighbours() & units) != Bits::EMPTY {
            crowded |= Bits::cell(cell);
        }
    }
    crowded
}

/// What the units crowded at the back of `seat` cost it (E141):
/// [`CROWD_BACK`] for each, once.
pub(crate) fn crowd_back(state: &State, seat: usize) -> i64 {
    if CROWD_BACK == 0 || state.game_turn() < SPAWN_FROM {
        return 0;
    }
    CROWD_BACK * i64::from(crowded_back(state, seat).count())
}

/// E141: what each mine spot of a side counts, from game turn
/// [`SPAWN_FROM`] to [`SPOT_UNTIL`]: a mine spot on its active cells, with
/// or without a mine, that the enemy cannot take at its next turn. A
/// training that takes an unclaimed spot then scores, and building a mine
/// on a spot changes nothing here (the owner, 2026-12-04: "training units
/// to reach unclaimed mine spots that could be reached easily", with
/// [`crate::actions::SPOT_REACH`]); 0 for nothing (v038). E111 counted free
/// spots until game turn 14 (level).
pub const SPOT_CLAIM: i64 = 0;

/// E141: the last game turn on which [`SPOT_CLAIM`] counts.
pub const SPOT_UNTIL: u32 = 20;

/// What the free safe mine spots of `seat` count (E141's [`SPOT_CLAIM`]);
/// `exposed` is the side's cells the enemy can take at its next turn.
pub(crate) fn spot_claim(state: &State, seat: usize, exposed: Bits) -> i64 {
    if SPOT_CLAIM == 0 || !(SPAWN_FROM..=SPOT_UNTIL).contains(&state.game_turn()) {
        return 0;
    }
    SPOT_CLAIM * i64::from(claimed_spots(state, seat, exposed).count())
}

/// The mine spots of `seat` that [`spot_claim`] counts: on its active
/// cells and not in `exposed`.
pub(crate) fn claimed_spots(state: &State, seat: usize, exposed: Bits) -> Bits {
    (state.active(seat) & state.map().spots).and_not(exposed)
}

/// E141: the level-1 units of a side on its active cells that cost nothing,
/// from game turn [`SPAWN_FROM`]; each beyond them costs [`L1_OVER`]. 5
/// since E141 (screened 4 and 5). E189: 4, with the rest of E188's low corner.
pub const L1_FREE: i64 = 4;

/// E141: what each level-1 unit of a side on its active cells beyond
/// [`L1_FREE`] costs it, from game turn [`SPAWN_FROM`]: 6 since E141
/// (screened 4, 6 and 10); 0 for nothing (v038). E189: 4, with the rest of
/// E188's low corner.
pub const L1_OVER: i64 = 4;

/// What the level-1 units of `seat` beyond [`L1_FREE`] cost it (E141). The
/// evaluation counts it from the counts it shares ([`over_if_late`]); this is
/// for the tests and the analysis.
#[cfg(any(test, feature = "analysis"))]
pub(crate) fn over(state: &State, seat: usize) -> i64 {
    if L1_OVER == 0 || state.game_turn() < SPAWN_FROM {
        return 0;
    }
    over_of(on_active(state, seat))
}

/// [`over`] given the units on active cells by level: 0 before game turn
/// [`SPAWN_FROM`].
fn over_if_late(state: &State, counts: [i64; 3]) -> i64 {
    if L1_OVER == 0 || state.game_turn() < SPAWN_FROM {
        return 0;
    }
    over_of(counts)
}

/// [`over`] given the units on active cells by level.
fn over_of([ones, _, _]: [i64; 3]) -> i64 {
    L1_OVER * (ones - L1_FREE).max(0)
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

/// The land a side's position decides (E076, the owner, 2026-11-20: a
/// centre cell the enemy takes is lost to it and shrinks the land behind
/// it): each cell of the map nearer to a side's active land than to the
/// enemy's (in steps over valid cells, as `econ::distances`) counts this
/// much for it, until game turn [`VORONOI_UNTIL`]; 0 for nothing (v030).
pub const VORONOI: i64 = 0;
/// See [`VORONOI`].
pub const VORONOI_UNTIL: u32 = 14;

/// [`VORONOI`] for `seat`: its weight times the cells nearer to `seat`'s
/// active land less those nearer to the enemy's.
pub fn voronoi(state: &State, seat: usize) -> i64 {
    if VORONOI == 0 || state.game_turn() > VORONOI_UNTIL {
        return 0;
    }
    let ours = ice_and_fire_opening::econ::distances(state, state.active(seat));
    let theirs = ice_and_fire_opening::econ::distances(state, state.active(1 - seat));
    let mut net = 0;
    for c in state.map().valid.iter() {
        match ours[c].cmp(&theirs[c]) {
            std::cmp::Ordering::Less => net += 1,
            std::cmp::Ordering::Greater => net -= 1,
            std::cmp::Ordering::Equal => {}
        }
    }
    VORONOI * net
}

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

/// The flanks (E095): the cells this many columns or more off the diagonal
/// between the HQs, (0, 0) to (11, 11), on either side of it: toward
/// (11, 0) for the first flank, toward (0, 11) for the second.
pub const FLANK_OFF: i64 = 4;
/// Each active cell of a side on its weaker flank (the flank where it holds
/// fewer), up to [`FLANK_CAP`], counts this much for it, net of the enemy's,
/// until game turn [`FLANK_UNTIL`]; 0 for nothing (v032, v033: E095's
/// screening, 4 −5.6, 8 −15.6 and 16 −37.1 Elo).
pub const FLANK: i64 = 0;
/// See [`FLANK`].
pub const FLANK_CAP: i64 = 4;
/// See [`FLANK`].
pub const FLANK_UNTIL: u32 = 12;

/// The two flanks of [`FLANK_OFF`], as cells of the board, computed once.
pub fn flanks() -> [Bits; 2] {
    static FLANKS: std::sync::OnceLock<[Bits; 2]> = std::sync::OnceLock::new();
    *FLANKS.get_or_init(flanks_of)
}

/// [`flanks`], computed.
fn flanks_of() -> [Bits; 2] {
    let mut out = [Bits::EMPTY; 2];
    for c in 0..CELLS {
        let (x, y) = ((c % SIZE) as i64, (c / SIZE) as i64);
        if x - y >= FLANK_OFF {
            out[0].set(c);
        } else if y - x >= FLANK_OFF {
            out[1].set(c);
        }
    }
    out
}

/// The active cells of `seat` on its weaker flank, at most [`FLANK_CAP`].
pub fn weaker_flank(state: &State, seat: usize) -> i64 {
    let [a, b] = flanks();
    let active = state.active(seat);
    i64::from((active & a).count().min((active & b).count())).min(FLANK_CAP)
}

/// [`FLANK`] for `seat`: its weight times our [`weaker_flank`] less the
/// enemy's; 0 after [`FLANK_UNTIL`].
pub fn flank(state: &State, seat: usize) -> i64 {
    if FLANK == 0 || state.game_turn() > FLANK_UNTIL {
        return 0;
    }
    FLANK * (weaker_flank(state, seat) - weaker_flank(state, 1 - seat))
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

/// E185: the side to act that can pay now for its chain of trainings to the
/// other's HQ (`ice_and_fire_tactics::eval::can_take_hq_now`) wins this turn,
/// so it counts this many points more, and the shared evaluation's threat on
/// its own HQ (`WIN / 2`, which assumes it passes) is left out. `None`: v044,
/// which counts such a chance only as a standing threat ([`standing`]).
pub const WIN_FIRST: Option<i64> = Some(1000);

/// The weight of each term of the score, in percent (E116): 100 is the
/// evaluation as it was, `term * weight / 100` what a term counts. In order,
/// each term being ours less theirs: the shared evaluation's five parts of
/// material (`ice_and_fire_tactics::eval::side_parts`): gold, 3 × income,
/// 4 × active cells, units by training cost, 10 × active towers; its
/// pressure term; the standing threat ([`standing`]); the debt of a side
/// that cannot pay its upkeep, twice; [`shape`]; [`strong_units`]; the idle
/// units ([`idle`]); the threatened cells (`THREAT_QUARTERS * threats / 4`);
/// the [`mines`]; the [`wall`]; the [`goal`]; the [`voronoi`] term; the
/// [`flank`] term. The threat of losing the HQ (`-WIN / 2`) and the finished
/// games are not weighed. A quarter of the way from 100 to the weights
/// fitted on the outcomes of 4,798 games of v034 against itself (E116): the
/// fit itself lost, a quarter, a half and three quarters of the way won.
pub const WEIGHTS: [i64; TERMS] = [
    82, 110, 124, 86, 81, 97, 123, 92, 96, 107, 126, 121, 109, 88, 100, 100, 100,
];

/// E176: the game turns, first and last, in which [`PHASE_WEIGHTS`] replace
/// [`WEIGHTS`].
pub const PHASE: (u32, u32) = (5, 15);
/// E176: the weights of the game turns of [`PHASE`]; [`WEIGHTS`] in v044.
pub const PHASE_WEIGHTS: [i64; TERMS] = [
    82, 110, 124, 86, 81, 97, 123, 92, 96, 107, 126, 121, 109, 88, 100, 100, 100,
];
/// Whether [`PHASE_WEIGHTS`] differ from [`WEIGHTS`].
const PHASED: bool = {
    let mut i = 0;
    let mut differ = false;
    while i < TERMS {
        differ |= PHASE_WEIGHTS[i] != WEIGHTS[i];
        i += 1;
    }
    differ
};

/// `term` at `weight` percent.
fn scaled(term: i64, weight: i64) -> i64 {
    if weight == 100 {
        term
    } else {
        term * weight / 100
    }
}

/// The score of `state` for `seat`, higher is better for it.
pub fn eval(state: &State, seat: usize) -> i64 {
    let (key, hash) = eval_key(state, seat);
    let slot = (hash as usize) & (EVAL_SLOTS - 1);
    let hit = EVAL_CACHE.with(|cache| {
        let cache = cache.borrow();
        let (k, v) = &cache[slot];
        (*k == key).then_some(*v)
    });
    if let Some(value) = hit {
        return value;
    }
    let turn = state.game_turn();
    let weights = if PHASED && (PHASE.0..=PHASE.1).contains(&turn) {
        &PHASE_WEIGHTS
    } else {
        &WEIGHTS
    };
    let value = eval_with(state, seat, weights);
    EVAL_CACHE.with(|cache| cache.borrow_mut()[slot] = (key, value));
    value
}

/// Slots of the cache of [`eval`], a power of two.
pub(crate) const EVAL_SLOTS: usize = 1 << 12;
/// Words of an [`eval`] key.
pub(crate) const KEY_WORDS: usize = 45;

thread_local! {
    /// [`eval`] by everything it reads of the position (an exact key, so a
    /// hit is the value the evaluation would compute), one entry a slot.
    static EVAL_CACHE: std::cell::RefCell<Vec<([u64; KEY_WORDS], i64)>> =
        std::cell::RefCell::new(vec![([u64::MAX; KEY_WORDS], 0); EVAL_SLOTS]);
}

/// The exact key of `state` seen from `seat`, everything [`eval`] reads of
/// the position.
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

/// [`eval_words`] and its hash, for the slot of [`eval`]'s cache.
pub(crate) fn eval_key(state: &State, seat: usize) -> ([u64; KEY_WORDS], u64) {
    let k = eval_words(state, seat);
    // The slot comes from the words that tell positions apart most (both
    // sides' land and units, the buildings, gold and the rest): the sum of
    // each times a constant of its own, which needs no word to wait for
    // the one before.
    let mut h: u64 = 0;
    for &i in &HASHED {
        h = h.wrapping_add(
            k[i].wrapping_mul((2 * i as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15)),
        );
    }
    h = (h ^ (h >> 31)).wrapping_mul(0x517c_c1b7_2722_0a95);
    (k, h ^ (h >> 29))
}

/// The words of an [`eval`] key that its slot is taken from: each side's
/// owned cells, active cells and units (words 0 to 17), the mines and the
/// towers (27 to 32), the golds, the incomes and the seat (39 to 43).
const HASHED: [usize; 29] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 27, 28, 29, 30, 31, 32, 39, 40,
    41, 42, 43,
];

/// [`eval`] with the term weights `w` rather than [`WEIGHTS`].
#[inline(always)]
pub fn eval_with(state: &State, seat: usize, w: &[i64; TERMS]) -> i64 {
    let movers = [
        movers_from(state, seat, MARGIN_MOVER_LEVEL),
        movers_from(state, 1 - seat, MARGIN_MOVER_LEVEL),
    ];
    // E124: with the same movers, each side's margin and the cells it can
    // take come from one search.
    let fused = MOVER_LEVEL == MARGIN_MOVER_LEVEL;
    let mut reaches = [Bits::EMPTY; 2];
    let counts = [on_active(state, seat), on_active(state, 1 - seat)];
    let parts = [
        side_parts_with(state, seat, counts[0]),
        side_parts_with(state, 1 - seat, counts[1]),
    ];
    let (score, margins) = if fused {
        evaluate_with_parts(state, seat, &parts, || {
            let (ours, ours_reach) = margin_and_reach(state, seat, movers[0]);
            let (theirs, theirs_reach) = margin_and_reach(state, 1 - seat, movers[1]);
            reaches = [ours_reach, theirs_reach];
            [ours, theirs]
        })
    } else {
        evaluate_with_movers(state, seat, movers)
    };
    let standing_diff = standing(margins[0]) - standing(margins[1]);
    if state.outcome().is_some() {
        return score + standing_diff;
    }
    let score = match WIN_FIRST {
        Some(points) if can_take_hq_now(state, state.to_act()) => {
            // Without the threat on the HQ of the side to act, then the win.
            let score = if seat == state.to_act() && score <= -WIN / 4 {
                score + WIN / 2
            } else {
                score
            };
            if seat == state.to_act() {
                score + points
            } else {
                score - points
            }
        }
        _ => score,
    };
    let seen = Seen {
        margins,
        reaches,
        movers,
        counts,
        parts,
    };
    terms(state, seat, w, score, &seen)
}

/// What the evaluation finds once for each side, `seat`'s first.
struct Seen {
    margins: [i64; 2],
    reaches: [Bits; 2],
    movers: [Bits; 2],
    counts: [[i64; 3]; 2],
    parts: [[i64; 5]; 2],
}

/// E220: [`eval`] of a game that goes on, without its two threats on the HQs,
/// from the margins and the reaches of both sides, `seat`'s first, found by
/// the network ([`crate::net::score`], which adds the threats itself).
pub(crate) fn eval_beside(
    state: &State,
    seat: usize,
    margins: [i64; 2],
    reaches: [Bits; 2],
) -> i64 {
    let sides = [seat, 1 - seat];
    let counts = sides.map(|side| on_active(state, side));
    let parts = [0, 1].map(|i| side_parts_with(state, sides[i], counts[i]));
    let seen = Seen {
        margins,
        reaches,
        movers: sides.map(|side| movers_from(state, side, MARGIN_MOVER_LEVEL)),
        counts,
        parts,
    };
    beside_terms(state, seat, &seen)
}

/// [`terms`] with each term's share in percent, knobs 40 to 58 (scratch).
fn beside_terms(state: &State, seat: usize, seen: &Seen) -> i64 {
    let &Seen { margins, reaches, movers, counts, parts } = seen;
    let w = &WEIGHTS;
    // Knob 70: 1 drops the terms that earned nothing (round 3), 2 keeps only gold, income, cells,
    // units, pressure and the middle band.
    let without: &[usize] = match crate::search::knob(70) {
        0 => &[],
        1 => &[4, 6, 7, 8, 10, 12, 15, 16, 18],
        _ => &[4, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18],
    };
    let k = |i: usize| if without.contains(&i) { 0 } else { crate::search::knob(40 + i) };
    let mut score = 0;
    for i in 0..5 {
        score += (parts[0][i] - parts[1][i]) * w[i] * k(i) / 10_000;
    }
    score += (pressure(margins[0]) - pressure(margins[1])) * w[5] * k(5) / 10_000;
    score += (standing(margins[0]) - standing(margins[1])) * w[6] * k(6) / 10_000;
    let (ours, theirs) = (reaches[1] & state.active(seat), reaches[0] & state.active(1 - seat));
    let mut add = |i: usize, weight: i64, term: &dyn Fn() -> i64| {
        let share = k(i);
        if share != 0 {
            score += term() * weight * share / 10_000;
        }
    };
    add(7, w[7], &|| -2 * debt(state, seat) + 2 * debt(state, 1 - seat));
    add(8, w[8], &|| shape(state, seat));
    add(9, w[9], &|| strong_units_of(counts[0]) - strong_units_of(counts[1]));
    add(10, w[10], &|| idle(state, 1 - seat) - idle(state, seat));
    add(11, w[11], &|| threat_points(state, seat, ours, theirs) + killable_relief(state, seat, &movers, &reaches));
    add(12, w[12], &|| mines(state, seat, ours) - mines(state, 1 - seat, theirs));
    add(13, w[13], &|| wall(state, seat) - wall(state, 1 - seat));
    add(14, 100, &|| l3_front(state, seat));
    add(15, 100, &|| cut_threat(state, seat, ours, theirs));
    add(16, 100, &|| kill_threat(state, seat, ours, theirs));
    add(17, 100, &|| stuck(state, 1 - seat) - stuck(state, seat));
    add(18, 100, &|| over_if_late(state, counts[1]) - over_if_late(state, counts[0]));
    add(20, w[14], &|| goal(state, seat));
    score
}

/// `score` with the bot's own terms, weighted by `w`.
fn terms(state: &State, seat: usize, w: &[i64; TERMS], score: i64, seen: &Seen) -> i64 {
    let fused = MOVER_LEVEL == MARGIN_MOVER_LEVEL;
    let &Seen {
        margins,
        reaches,
        movers,
        counts,
        parts,
    } = seen;
    let standing_diff = standing(margins[0]) - standing(margins[1]);
    let mut score = score + scaled(standing_diff, w[6]);
    if w[..6].iter().any(|&x| x != 100) {
        for (i, &weight) in w.iter().enumerate().take(5) {
            let part = parts[0][i] - parts[1][i];
            score += scaled(part, weight) - part;
        }
        let press = pressure(margins[0]) - pressure(margins[1]);
        score += scaled(press, w[5]) - press;
    }
    #[cfg(feature = "analysis")]
    let score = score - crate::analysis::removed(state, seat);
    let (ours, theirs) = if fused {
        (
            reaches[1] & state.active(seat),
            reaches[0] & state.active(1 - seat),
        )
    } else {
        (exposed(state, seat), exposed(state, 1 - seat))
    };
    score - stuck(state, seat) + stuck(state, 1 - seat) - crowd(state, seat)
        + crowd(state, 1 - seat)
        - crowd_back(state, seat)
        + crowd_back(state, 1 - seat)
        - over_if_late(state, counts[0])
        + over_if_late(state, counts[1])
        - surplus(state, seat)
        + surplus(state, 1 - seat)
        + spot_claim(state, seat, ours)
        - spot_claim(state, 1 - seat, theirs)
        + scaled(-2 * debt(state, seat) + 2 * debt(state, 1 - seat), w[7])
        + scaled(shape(state, seat), w[8])
        + scaled(
            strong_units_of(counts[0]) - strong_units_of(counts[1]),
            w[9],
        )
        + scaled(-idle(state, seat) + idle(state, 1 - seat), w[10])
        + scaled(
            threat_points(state, seat, ours, theirs)
                + if fused {
                    killable_relief(state, seat, &movers, &reaches)
                } else {
                    0
                },
            w[11],
        )
        + scaled(
            mines(state, seat, ours) - mines(state, 1 - seat, theirs),
            w[12],
        )
        + scaled(wall(state, seat) - wall(state, 1 - seat), w[13])
        + scaled(goal(state, seat), w[14])
        + scaled(voronoi(state, seat), w[15])
        + scaled(flank(state, seat), w[16])
        + l3_front(state, seat)
        + cut_threat(state, seat, ours, theirs)
        + kill_threat(state, seat, ours, theirs)
        + salient(state, seat, ours, theirs)
}
