//! Mines at the root of a turn (E141): v038 builds a third to a half fewer
//! mines than zasmu. Four switches, all off (v038), act on the turn the bot
//! plays only, not on the replays of the deep step or the opponent's
//! replies: [`TOWER_TO_MINE`] turns the plan's towers that guard nothing
//! into mines, [`INVEST`] builds mines before the search when both sides
//! protect well, and [`EVEN`] builds them when the land is even and not at
//! risk. All use the safe free spot that the enemy's chains of
//! trainings need the most gold to reach ([`costliest_safe`]). In the same
//! even and safe land, [`SPOT_SEED`] trains a unit that heads for an
//! unclaimed spot before the search.

use ice_and_fire_engine::{Bits, Command, State, CELLS, HQ, SIZE};
use ice_and_fire_tactics::chain::cost_to;
use ice_and_fire_tactics::cut::cuts;

use crate::actions::{costliest, spot_costs, xy, CUT_LENGTH};
use crate::eval::{exposed, reach, threatened, SPAWN_FROM};
use crate::search::strike_within;

/// E141: the last game turn on which the switches below act; they start at
/// [`SPAWN_FROM`].
pub const MID_UNTIL: u32 = 16;

/// E141: whether each tower of the plan the search picked is replaced by a
/// mine on the costliest safe free spot when, at the plan's end, taking the
/// tower away leaves our exposed cells no more and the enemy's chain to our
/// HQ no cheaper, the whole plan still applying. False for nothing (v038).
pub const TOWER_TO_MINE: bool = false;

/// E141: how many mines are built before the search when both sides protect
/// well ([`ready`]): 0 for none (v038), 1 for one, 2 for as many as the gold
/// and the safe spots allow.
pub const INVEST: u8 = 0;

/// E141: the most exposed cells (those the other side can take at its next
/// turn) either side may have for [`ready`].
pub const INVEST_EXPOSED: i64 = 0;

/// E141: how many mines are built before the search when the land is even
/// and not at risk ([`even_and_safe`]), from game turn [`SPAWN_FROM`] to
/// [`EVEN_UNTIL`]: 0 for none (v038), 1 for one, 2 for as many as the gold
/// and the safe spots allow. They come before [`INVEST`]'s.
pub const EVEN: u8 = 0;

/// E141: the most active cells either side may lead by for
/// [`even_and_safe`].
pub const EVEN_MARGIN: i64 = 3;

/// E141: the most exposed cells we may have for [`even_and_safe`].
pub const EVEN_EXPOSED: i64 = 0;

/// E141: when 0 or more, [`even_and_safe`]'s test of risk in place of
/// [`EVEN_EXPOSED`]: the enemy's best cut, if we passed, takes or cuts off
/// at most this many of our active cells ([`worst_cut`]). Measured on
/// 2026-12-04, [`EVEN_EXPOSED`]'s test held on about 2% of the turns
/// [`EVEN`] looks at, the enemy being able to take a few of our border
/// cells nearly always. -1 keeps [`EVEN_EXPOSED`] (v038 has [`EVEN`] off).
pub const EVEN_CUT: i64 = -1;

/// E141: when 0 or more, [`ready`]'s test in place of [`INVEST_EXPOSED`]:
/// each side's best cut at its next turn takes or cuts off at most this
/// many of the other's active cells. -1 keeps [`INVEST_EXPOSED`].
pub const INVEST_CUT: i64 = -1;

/// E141: the last game turn on which [`EVEN`] acts.
pub const EVEN_UNTIL: u32 = 20;

/// E141: how many level-1 units [`seed`] trains before the search, each on
/// a neutral cell next to our land from which an unclaimed mine spot is
/// near, when the land is even and not at risk, in [`EVEN`]'s window: 0 for
/// none (v038), 1 for one, 2 for a second one when the land allows
/// ([`SEED_ROOM`]). The owner, 2026-12-04: "spawning one unit oriented
/// towards a mine spot. Multiple units can be spawned only if there is a
/// lot of territory and both units will be able to conquer a lot of
/// unclaimed territory". It acts on the turn the bot plays only.
pub const SPOT_SEED: u8 = 0;

/// E141: the most steps, through unclaimed cells, from [`seed`]'s new unit
/// to the spot it heads for (0 when it is trained on the spot).
pub const SEED_REACH: u8 = 3;

/// E141: the least unclaimed cells, within [`SEED_AREA`] steps, that each of
/// [`seed`]'s two units must have apart from the other's for the second to
/// be trained.
pub const SEED_ROOM: u32 = 8;

/// E141: the steps around a unit that count as its own land to take for
/// [`SEED_ROOM`].
pub const SEED_AREA: u8 = 3;

/// E148: the last game turn on which [`home`] claims the mine spot next to
/// our HQ before the search; `None` for never (v041). The owner, 2026-12-05:
/// "Try to take it in the first 10 turns, unless we are clearly winning or
/// losing". It acts on the turn the bot plays only.
pub const HOME_UNTIL: Option<u32> = None;

/// E148: the first game turn on which [`home`] acts.
pub const HOME_FROM: u32 = 1;

/// E148: whether [`home`] also builds the mine on the spot once it is ours,
/// active and empty.
pub const HOME_MINE: bool = false;

/// E148: the most active cells either side may lead by for the game to be
/// open ([`decided`]).
pub const HOME_MARGIN: i64 = 8;

/// E148, second round: when above 0, [`home`] acts after the search instead
/// of before it, and only when the turn's plan leaves at least this much
/// gold unspent: the training is added to the end of the plan, which stays
/// as the search chose it ([`home_after`]). The owner, 2026-12-05: "Retry
/// only with spare gold". 0 for before the search (the first round).
pub const HOME_SPARE: i64 = 0;

/// E148, third round: whether [`home_after`] also leaves the spot when the
/// opponent could outspend us: when its gold plus its income is at least
/// the gold we keep after the claim. The owner, 2026-12-05: "if the
/// opponent is stacking money we may not want to get a mine spot in a
/// deterministic way and not taking into account that we could need this
/// extra gold to defend next".
pub const HOME_GUARD: bool = false;

/// E148, fifth round: when set, [`home`] claims, in place of the spot
/// next to our HQ, the neutral mine spot nearest our HQ (Manhattan
/// distance) within this distance that we can train on and the enemy
/// cannot take at its next turn ([`reach`]). The owner, 2026-12-05: "It
/// shouldn't be only the spot next to the HQ, also spots that are close to
/// our HQ and not exposed". `None` for the spot next to our HQ alone.
pub const HOME_NEAR: Option<usize> = None;

/// E148, sixth round: when set, the claim is offered to the search instead
/// of added before or after it ([`home_claim`]): one climb of the turn the
/// bot plays starts with it, and a plan that holds it scores this margin
/// more in the final choice, so that it is played when it scores within the
/// margin of the best plan without it. The owner, 2026-12-05: "Put the
/// claim inside the search". `None` for the rules of the earlier rounds.
pub const HOME_SEARCH: Option<i64> = None;

/// E148, seventh round: whether [`HOME_SEARCH`]'s margin goes only to a
/// plan that buys at least the mines and towers of the best plan without
/// the claim, so that the claim is an addition and never takes a mine's or
/// a tower's place. The owner, 2026-12-05: "Claim only as an addition".
pub const HOME_ADDITION: bool = false;

/// E148, eighth round: whether [`home`] claims [`closest_spot`], the
/// neutral mine spot closest to our HQ at any distance, in place of
/// [`HOME_NEAR`]'s. The owner, 2026-12-05: "It can be farther than 6, but
/// should be the closest unclaimed spot".
pub const HOME_CLOSEST: bool = false;

/// E148, ninth round: the first and last game turns of the ninth round's
/// switches ([`CLAIM_APPEND`], [`CLAIM_MOVE`],
/// `eval::PRESSURE_FLOOR`, `eval::SPOT_CAP_FREE`, `search::MINE_NEXT`),
/// which claim [`closest_spot`]. The owner, 2026-12-05: turns 7 to 20.
pub const CLAIM_FROM: u32 = 7;

/// E148, ninth round: see [`CLAIM_FROM`].
pub const CLAIM_UNTIL: u32 = 20;

/// Whether the ninth round's switches act at game turn `turn`.
pub fn claim_window(turn: u32) -> bool {
    (CLAIM_FROM..=CLAIM_UNTIL).contains(&turn)
}

/// E148, ninth round, approach 1: when set, the search's chosen plan with
/// [`append_claim`]'s claim added at its end is scored as the search scores
/// a plan (the opponent's replies included) and played instead when it
/// scores no more than this margin lower. The claim then never takes the
/// place of a unit, a mine or a tower. `None` for nothing; a margin of
/// [`i64::MAX`] adds the claim whenever it is legal.
pub const CLAIM_APPEND: Option<i64> = Some(i64::MAX);

/// E148, ninth round: the gold a plan must leave after a claim by training
/// ([`append_claim`]); the owner chose 30, 2026-12-05.
pub const CLAIM_KEEP: i64 = 30;

/// E148, ninth round, approach 4: whether [`append_claim`] claims by moving
/// an idle unit of ours next to the spot, at no cost, before it tries a
/// training.
pub const CLAIM_MOVE: bool = true;

/// The claim [`CLAIM_APPEND`] adds to a plan ending in `end` (us to act),
/// with the state after it: on [`closest_spot`], unless the game is
/// [`decided`]; with [`CLAIM_MOVE`] the move of an [`idle_next_to`] unit if
/// legal, else a level-1 training that leaves [`CLAIM_KEEP`] gold.
pub fn append_claim(end: &State) -> Option<(Command, State)> {
    let me = end.to_act();
    if end.outcome().is_some() || decided(end) {
        return None;
    }
    let spot = closest_spot(end, me)?;
    let (x, y) = xy(spot);
    let moved = CLAIM_MOVE
        .then(|| idle_next_to(end, me, spot))
        .flatten()
        .map(|id| Command::Move { id, x, y });
    let trained = Command::Train { level: 1, x, y };
    for command in moved.into_iter().chain(std::iter::once(trained)) {
        let mut after = end.clone();
        let keeps = matches!(command, Command::Move { .. }) || {
            let mut paid = end.clone();
            paid.apply(command) && paid.gold(me) >= CLAIM_KEEP
        };
        if keeps && after.apply(command) && after.owned(me).test(spot) {
            return Some((command, after));
        }
    }
    None
}

/// The id of a unit of `seat` next to `spot`, on its active cells, that the
/// enemy cannot take at its next turn and with no enemy cell within two
/// steps: one that defends nothing by standing where it is. The lowest
/// cell on a tie.
pub fn idle_next_to(state: &State, seat: usize, spot: usize) -> Option<u32> {
    let enemy = state.owned(1 - seat);
    let near_enemy = enemy | enemy.neighbours() | enemy.neighbours().neighbours();
    let units = (state.units(seat) & state.active(seat) & Bits::cell(spot).neighbours())
        .and_not(near_enemy | reach(state, 1 - seat));
    units.iter().next().and_then(|cell| state.unit_id(cell))
}

/// Whether [`EVEN`] acts at game turn `turn`.
pub fn even_window(turn: u32) -> bool {
    (SPAWN_FROM..=EVEN_UNTIL).contains(&turn)
}

/// Whether the switches act at game turn `turn`.
pub fn in_window(turn: u32) -> bool {
    (SPAWN_FROM..=MID_UNTIL).contains(&turn)
}

/// The free spots of the player to act that the enemy cannot take at its
/// next turn: active, empty, mine spots, out of the enemy's [`reach`].
fn safe_spots(state: &State) -> Bits {
    let me = state.to_act();
    (state.active(me) & state.empty_cells() & state.map().spots).and_not(reach(state, 1 - me))
}

/// The safe free spot of the player to act that the enemy's chains need the
/// most gold to reach, the lowest cell on a tie.
pub fn costliest_safe(state: &State) -> Option<usize> {
    let spots = safe_spots(state);
    if spots.is_empty() {
        return None;
    }
    let costs = spot_costs(state, 1 - state.to_act());
    costliest(spots, &costs).iter().next()
}

/// Whether both sides protect well (E141's [`INVEST`]): the exposed cells of
/// each side are at most [`INVEST_EXPOSED`] and neither can pay its chain to
/// the other's HQ with its gold plus its income.
pub fn ready(state: &State) -> bool {
    let me = state.to_act();
    let strikes = strike_within(state, me, 1) || strike_within(state, 1 - me, 1);
    if INVEST_CUT >= 0 {
        return !strikes && worst_cut(state) <= INVEST_CUT && best_cut(state) <= INVEST_CUT;
    }
    let few = |seat: usize| i64::from(exposed(state, seat).count()) <= INVEST_EXPOSED;
    few(me) && few(1 - me) && !strikes
}

/// The most active cells of the player to act that the enemy's best cut
/// ([`cuts`], of up to [`CUT_LENGTH`] trainings, with its gold and income)
/// takes or cuts off at its next turn if we pass.
pub fn worst_cut(state: &State) -> i64 {
    let mut next = state.clone();
    next.end_turn();
    if next.outcome().is_some() {
        return 0;
    }
    best_cut(&next)
}

/// The most active cells of the enemy that the best cut of the player to
/// act ([`cuts`], of up to [`CUT_LENGTH`] trainings, with its gold) takes or
/// cuts off now.
pub fn best_cut(state: &State) -> i64 {
    let gold = state.gold(state.to_act());
    cuts(state, CUT_LENGTH, gold, 1)
        .first()
        .map_or(0, |cut| cut.cells)
}

/// Whether the land is even and we are not at risk (E141's [`EVEN`]): the
/// active cells differ by at most [`EVEN_MARGIN`], the enemy cannot pay its
/// chain to our HQ with its gold plus its income, and the enemy's best cut
/// takes at most [`EVEN_CUT`] of our cells ([`worst_cut`]) or, with
/// [`EVEN_CUT`] at -1, we have at most [`EVEN_EXPOSED`] exposed cells.
pub fn even_and_safe(state: &State) -> bool {
    let me = state.to_act();
    let lead = i64::from(state.active(me).count()) - i64::from(state.active(1 - me).count());
    if lead.abs() > EVEN_MARGIN || strike_within(state, 1 - me, 1) {
        return false;
    }
    if EVEN_CUT >= 0 {
        return worst_cut(state) <= EVEN_CUT;
    }
    i64::from(exposed(state, me).count()) <= EVEN_EXPOSED
}

/// The mines [`EVEN`] builds in `state` and the state after them: none
/// unless [`even_and_safe`]. The caller has checked the turn and that no
/// lethal chain exists.
pub fn spend(state: &State) -> (State, Vec<Command>) {
    let mut after = state.clone();
    let mut mines = Vec::new();
    if EVEN == 0 || !even_and_safe(state) {
        return (after, mines);
    }
    while let Some(spot) = costliest_safe(&after) {
        let (x, y) = xy(spot);
        let command = Command::BuildMine { x, y };
        if !after.apply(command) {
            break;
        }
        mines.push(command);
        if EVEN == 1 {
            break;
        }
    }
    (after, mines)
}

/// The mines [`INVEST`] builds in `state` and the state after them: none
/// unless [`ready`]. The caller has checked the turn and that no lethal
/// chain exists.
pub fn invest(state: &State) -> (State, Vec<Command>) {
    let mut after = state.clone();
    let mut mines = Vec::new();
    if INVEST == 0 || !ready(state) {
        return (after, mines);
    }
    while let Some(spot) = costliest_safe(&after) {
        let (x, y) = xy(spot);
        let command = Command::BuildMine { x, y };
        if !after.apply(command) {
            break;
        }
        mines.push(command);
        if INVEST == 1 {
            break;
        }
    }
    (after, mines)
}

/// The units [`SPOT_SEED`] trains in `state` and the state after them: none
/// unless [`even_and_safe`]. The caller has checked the turn and that no
/// lethal chain exists.
pub fn seed(state: &State) -> (State, Vec<Command>) {
    if SPOT_SEED == 0 || !even_and_safe(state) {
        return (state.clone(), Vec::new());
    }
    seed_within(state, SPOT_SEED)
}

/// Whether [`home`] acts at game turn `turn`.
pub fn home_window(turn: u32) -> bool {
    HOME_UNTIL.is_some_and(|until| (HOME_FROM..=until).contains(&turn))
}

/// The mine spot next to `seat`'s HQ, the lowest cell if there are several.
pub fn home_spot(state: &State, seat: usize) -> Option<usize> {
    (state.map().spots & Bits::cell(HQ[seat]).neighbours())
        .iter()
        .next()
}

/// The mine spot [`home`] claims for `seat`: with [`HOME_NEAR`],
/// [`near_safe_spot`]'s; else [`home_spot`].
pub fn home_target(state: &State, seat: usize) -> Option<usize> {
    if HOME_CLOSEST {
        return closest_spot(state, seat);
    }
    match HOME_NEAR {
        Some(near) => near_safe_spot(state, seat, near),
        None => home_spot(state, seat),
    }
}

/// The neutral mine spot closest to `seat`'s HQ (Manhattan distance, the
/// lowest cell on a tie), when it is next to `seat`'s active cells and out
/// of the enemy's [`reach`]; `None` otherwise, even if a farther spot is.
pub fn closest_spot(state: &State, seat: usize) -> Option<usize> {
    let (hx, hy) = (HQ[seat] % SIZE, HQ[seat] / SIZE);
    let distance = |cell: usize| (cell % SIZE).abs_diff(hx) + (cell / SIZE).abs_diff(hy);
    let neutral = state.map().valid.and_not(state.owned(0) | state.owned(1));
    (state.map().spots & neutral)
        .iter()
        .min_by_key(|&cell| (distance(cell), cell))
        .filter(|&cell| state.near_active(seat).test(cell) && !reach(state, 1 - seat).test(cell))
}

/// The neutral mine spot nearest `seat`'s HQ within `near` (Manhattan
/// distance), next to its active cells and out of the enemy's [`reach`], the
/// lowest cell on a tie.
pub fn near_safe_spot(state: &State, seat: usize, near: usize) -> Option<usize> {
    let (hx, hy) = (HQ[seat] % SIZE, HQ[seat] / SIZE);
    let distance = |cell: usize| (cell % SIZE).abs_diff(hx) + (cell / SIZE).abs_diff(hy);
    let neutral = state.map().valid.and_not(state.owned(0) | state.owned(1));
    let candidates =
        (state.map().spots & neutral & state.near_active(seat)).and_not(reach(state, 1 - seat));
    candidates
        .iter()
        .filter(|&cell| distance(cell) <= near)
        .min_by_key(|&cell| (distance(cell), cell))
}

/// Whether the game is clearly won or lost for the player to act (E148):
/// either side leads by more than [`HOME_MARGIN`] active cells, or can pay
/// its chain to the other's HQ with its gold plus its income.
pub fn decided(state: &State) -> bool {
    let me = state.to_act();
    let lead = i64::from(state.active(me).count()) - i64::from(state.active(1 - me).count());
    lead.abs() > HOME_MARGIN || strike_within(state, me, 1) || strike_within(state, 1 - me, 1)
}

/// The command [`HOME_UNTIL`] plays in `state` and the state after it: a
/// level-1 unit trained on the mine spot next to our HQ (or
/// [`home_target`]'s) while it is
/// neutral, or with [`HOME_MINE`] the mine on it once it is ours, active and
/// empty; nothing when the game is [`decided`], or the command is not
/// legal (gold). The caller has checked the turn and that no lethal chain
/// exists.
pub fn home(state: &State) -> (State, Vec<Command>) {
    let me = state.to_act();
    let none = || (state.clone(), Vec::new());
    let Some(spot) = home_target(state, me) else {
        return none();
    };
    if decided(state) {
        return none();
    }
    let (x, y) = xy(spot);
    let neutral = !(state.owned(0) | state.owned(1)).test(spot);
    let free = state.active(me).test(spot) && state.empty_cells().test(spot);
    let command = if neutral {
        Command::Train { level: 1, x, y }
    } else if HOME_MINE && free {
        Command::BuildMine { x, y }
    } else {
        return none();
    };
    let mut after = state.clone();
    if !after.apply(command) {
        return none();
    }
    (after, vec![command])
}

/// The claim [`HOME_SEARCH`] offers the search in `state`: [`home`]'s
/// training, if any. The caller has checked the turn and that no lethal
/// chain exists.
pub fn home_claim(state: &State) -> Option<Command> {
    home(state).1.first().copied()
}

/// The command [`HOME_SPARE`] adds to the end of `plan`, played in `state`:
/// [`home`]'s, in the state after the plan, when the plan leaves at least
/// [`HOME_SPARE`] gold unspent and, with [`HOME_GUARD`], the opponent cannot
/// outspend what we keep. The caller has checked the turn and that no
/// lethal chain exists.
pub fn home_after(state: &State, plan: &[Command]) -> Option<Command> {
    let mut after = state.clone();
    for &command in plan {
        after.apply(command);
    }
    let me = state.to_act();
    if after.outcome().is_some() || after.gold(me) < HOME_SPARE {
        return None;
    }
    let (claimed, commands) = home(&after);
    let outspent = claimed.gold(1 - me) + claimed.income(1 - me) >= claimed.gold(me);
    if HOME_GUARD && outspent {
        return None;
    }
    commands.first().copied()
}

/// The cells of `area` within `steps` steps of `from` through `area`, with
/// their distance; `u8::MAX` elsewhere.
fn steps_from(from: Bits, area: Bits, steps: u8) -> [u8; CELLS] {
    let mut dist = [u8::MAX; CELLS];
    let mut seen = from & area;
    let mut ring = seen;
    let mut k = 0;
    while !ring.is_empty() {
        for c in ring.iter() {
            dist[c] = k;
        }
        if k == steps {
            break;
        }
        ring = (ring.neighbours() & area).and_not(seen);
        seen |= ring;
        k += 1;
    }
    dist
}

/// The cells of `area` within `steps` steps of `cell` through `area`.
fn around(cell: usize, area: Bits, steps: u8) -> Bits {
    let mut seen = Bits::cell(cell) & area;
    for _ in 0..steps {
        seen |= seen.neighbours() & area;
    }
    seen
}

/// [`seed`]'s units, at most `units` of them, whatever the land. A unit is
/// trained at level 1 on a neutral cell next to our land, out of the
/// enemy's [`reach`], at most [`SEED_REACH`] steps through unclaimed cells
/// from a neutral mine spot out of that reach that none of our units is as
/// near to: the nearest such cell, then the one with the most unclaimed
/// cells around it, then the lowest. A second unit heads for another spot
/// and needs [`SEED_ROOM`] unclaimed cells of its own, as the first does.
pub(crate) fn seed_within(state: &State, units: u8) -> (State, Vec<Command>) {
    let me = state.to_act();
    let danger = reach(state, 1 - me);
    let mut after = state.clone();
    let mut trained: Vec<Command> = Vec::new();
    let mut first: Option<usize> = None;
    for _ in 0..units {
        let neutral = after.map().valid.and_not(after.owned(0) | after.owned(1));
        let unclaimed = neutral.and_not(danger);
        let ours = after.units(me);
        // Spots one of our units already heads for: as near as SEED_REACH.
        let spots = (after.map().spots & unclaimed)
            .iter()
            .filter(|&s| {
                let d = steps_from(Bits::cell(s), unclaimed | after.owned(me), SEED_REACH);
                !ours.iter().any(|u| d[u] != u8::MAX)
            })
            .fold(Bits::EMPTY, |acc, s| acc | Bits::cell(s));
        if spots.is_empty() {
            break;
        }
        let dist = steps_from(spots, unclaimed, SEED_REACH);
        let cells = after.near_active(me) & unclaimed & after.enterable(me, 1);
        let mut best: Option<(u8, std::cmp::Reverse<u32>, usize)> = None;
        for cell in cells.iter() {
            if dist[cell] == u8::MAX {
                continue;
            }
            let own = around(cell, unclaimed, SEED_AREA);
            let room = match first {
                None => own.count(),
                Some(one) => {
                    let other = around(one, unclaimed | Bits::cell(one), SEED_AREA);
                    let (mine, theirs) = (own.and_not(other).count(), other.and_not(own).count());
                    if mine < SEED_ROOM || theirs < SEED_ROOM {
                        continue;
                    }
                    mine
                }
            };
            let key = (dist[cell], std::cmp::Reverse(room), cell);
            if best.is_none_or(|b| key < b) {
                best = Some(key);
            }
        }
        let Some((_, _, cell)) = best else {
            break;
        };
        let (x, y) = xy(cell);
        let command = Command::Train { level: 1, x, y };
        if !after.apply(command) {
            break;
        }
        trained.push(command);
        first = Some(cell);
    }
    (after, trained)
}

/// `state` after `commands`, if it accepts each in order.
fn applied(state: &State, commands: &[Command]) -> Option<State> {
    let mut next = state.clone();
    commands.iter().all(|&c| next.apply(c)).then_some(next)
}

/// [`TOWER_TO_MINE`] on `plan`, played in `state`.
pub fn tower_to_mine(state: &State, plan: &[Command]) -> Vec<Command> {
    let me = state.to_act();
    let mut plan = plan.to_vec();
    for i in 0..plan.len() {
        if !matches!(plan[i], Command::BuildTower { .. }) {
            continue;
        }
        let mut without = plan.clone();
        without.remove(i);
        let (Some(with_end), Some(without_end)) = (applied(state, &plan), applied(state, &without))
        else {
            continue;
        };
        if threatened(&without_end, me) > threatened(&with_end, me)
            || cost_to(&without_end, 1 - me, false, HQ[me])
                < cost_to(&with_end, 1 - me, false, HQ[me])
        {
            continue;
        }
        let Some(spot) = applied(state, &plan[..i]).and_then(|at| costliest_safe(&at)) else {
            continue;
        };
        let (x, y) = xy(spot);
        let mut trial = plan.clone();
        trial[i] = Command::BuildMine { x, y };
        if applied(state, &trial).is_some() {
            plan = trial;
        }
    }
    plan
}
