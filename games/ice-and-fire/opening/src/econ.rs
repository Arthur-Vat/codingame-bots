//! The `econ` opening of `ice-and-fire-v003`: the turns before the two
//! territories meet (experiment E003, `games/ice-and-fire/research/early-game.md`).
//!
//! While the territories are more than [`GAP`] steps apart, a turn is played
//! by rules instead of the plan search:
//!
//! 1. **Moves.** Every unit that has a free (neutral) neighbour takes one, a
//!    different cell for each unit; the unit with the fewest such cells moves
//!    first, and each takes the free cell worth most (`Turn::value`: a
//!    weighted sum of the free cells next to it and of its nearness to the
//!    enemy's territory). The other units walk toward the nearest free cell
//!    of our side of the map, else the nearest free cell.
//! 2. **Purchases**, while the gold allows: a level 1 training on the free
//!    cell next to the territory worth most, or a mine on the own empty mine
//!    spot nearest the HQ among those more than `SAFE_SPOT` steps from the
//!    enemy's territory, whichever returns more gold by game turn [`HORIZON`] (at least
//!    [`MIN_TURNS_LEFT`] turns away). A unit
//!    is worth the cells it can take before the territories meet; a mine 4 a
//!    turn. A purchase that does not pay back by the horizon is not made.
//!
//! Every command is applied to a scratch copy of the state as it is chosen,
//! so the turn holds only commands the rules accept.

use ice_and_fire_engine::state::BUILD_COST;
use ice_and_fire_engine::{Bits, Command, State, CELLS, HQ, SIZE};

/// The opening is played while the territories are more than this many steps
/// apart; at this gap or less the plan search plays.
pub const GAP: u8 = 3;

/// The game turn by which a purchase of the opening must pay back...
pub const HORIZON: i64 = 15;
/// ...but never fewer than this many turns from now, since a game between
/// bots that survive the opening lasts about 20 turns.
pub const MIN_TURNS_LEFT: i64 = 6;

/// Cost of a level 1 unit.
const UNIT_COST: i64 = 10;

/// A mine spot is used only when the enemy territory is more than this many
/// steps from it.
const SAFE_SPOT: u8 = 3;

/// E130: whether every tie-break on a cell index in the opening's choices
/// uses the index as seen from the side to act (blue's is the half-turn
/// mirror, `CELLS - 1 - c`), so that blue's opening is red's mirrored on a
/// mirrored position. Off: the raw cell index, as in v037 and before. Off
/// since its SPRT against v037 rejected it (E130).
pub const SYMMETRIC_TIES: bool = false;

/// E130: this much more for the mine spot next to the side's own HQ, (1, 0)
/// for red and (10, 11) for blue, so that the opening takes it in its first
/// turns. 0: no extra value.
pub const HQ_SPOT_WEIGHT: i64 = 0;

/// The mine spot next to the HQ of `seat`: (1, 0) for red, (10, 11) for blue.
pub const fn hq_spot(seat: usize) -> usize {
    if seat == 0 {
        1
    } else {
        CELLS - 2
    }
}

/// The index of `cell` as `seat` sees it for a tie-break: `cell` itself, or
/// for blue (seat 1) with `symmetric` set its half-turn mirror (E130).
pub const fn side_index(symmetric: bool, seat: usize, cell: usize) -> usize {
    if symmetric && seat == 1 {
        CELLS - 1 - cell
    } else {
        cell
    }
}

/// [`side_index`] with the decision made: `mirrored` for the half-turn mirror.
pub const fn tie_index(mirrored: bool, cell: usize) -> usize {
    if mirrored {
        CELLS - 1 - cell
    } else {
        cell
    }
}

/// The cells of `cells` in the order a tie-break by [`tie_index`] visits
/// them: ascending by the index a side that `mirrored` sees.
pub fn tie_order(mirrored: bool, cells: Bits) -> Vec<usize> {
    let mut out: Vec<usize> = cells.iter().collect();
    if mirrored {
        out.reverse();
    }
    out
}

/// The cells of `cells` in the order a tie-break by [`side_index`] visits
/// them: ascending by the index `seat` sees.
pub fn side_order(symmetric: bool, seat: usize, cells: Bits) -> Vec<usize> {
    let mut out: Vec<usize> = cells.iter().collect();
    if symmetric && seat == 1 {
        out.reverse();
    }
    out
}

/// The opening's weights. [`Params::V003`] are those of `ice-and-fire-v003`,
/// which [`turn`] plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Params {
    /// A free cell's value: this much for each free cell next to it...
    pub open: i64,
    /// ...this much for each step it is nearer the enemy's territory than
    /// [`Params::contest_cap`]...
    pub contest: i64,
    pub contest_cap: u8,
    /// ...less its steps to the enemy HQ divided by this (0: no such term).
    pub hq_div: i64,
    /// The game turn by which a purchase must pay back...
    pub horizon: i64,
    /// ...but never fewer than this many turns from now.
    pub min_turns_left: i64,
    /// A mine spot is used only when the enemy's territory is more than this
    /// many steps from it.
    pub safe_spot: u8,
    /// The turns until the territories meet are estimated as
    /// `(gap − contact_offset) / contact_div`, and a unit is expected to take
    /// a cell a turn until then and `after_contact` cells after.
    pub contact_offset: i64,
    pub contact_div: i64,
    pub after_contact: i64,
    /// The territory's shape (E010): this much more for each of our cells
    /// next to the cell, so that the territory grows as a block...
    pub group: i64,
    /// ...and this much less when only one of our cells is next to it, so
    /// that it does not grow as a thin line.
    pub thin: i64,
    /// This much more for a mine spot, so that it is ours early, while a mine
    /// there still pays back.
    pub spot: i64,
    /// This much less for a cell with no free cell next to it: a unit there
    /// has nowhere to go next and walks back through our territory.
    pub inside: i64,
    /// This much more for each step nearer the enemy HQ than 22 (the
    /// longest distance on the map, roughly), to head toward it.
    pub toward: i64,
    /// This much less for each of our units next to the cell, at its place
    /// after this turn's moves and trainings so far (E051), so that units
    /// spread and each finds a free cell at its next turn.
    pub crowd: i64,
    /// E130: [`SYMMETRIC_TIES`], for the tests to turn on.
    pub symmetric: bool,
    /// E133: red's ties mirrored too (see [`Params::mirrored`]).
    pub mirror_red: bool,
    /// E130: [`HQ_SPOT_WEIGHT`], for the tests to change.
    pub hq_spot: i64,
}

impl Params {
    /// Whether the ties of `seat` use the half-turn mirror: blue's when
    /// `symmetric` (E130), red's when `mirror_red` (E133).
    pub const fn mirrored(&self, seat: usize) -> bool {
        if seat == 1 {
            self.symmetric
        } else {
            self.mirror_red
        }
    }

    /// The weights of `ice-and-fire-v003` (E003).
    pub const V003: Params = Params {
        open: 3,
        contest: 2,
        contest_cap: 12,
        hq_div: 4,
        horizon: HORIZON,
        min_turns_left: MIN_TURNS_LEFT,
        safe_spot: SAFE_SPOT,
        contact_offset: 2,
        contact_div: 2,
        after_contact: 0,
        group: 0,
        thin: 0,
        spot: 0,
        inside: 0,
        toward: 0,
        crowd: 0,
        symmetric: SYMMETRIC_TIES,
        mirror_red: false,
        hq_spot: HQ_SPOT_WEIGHT,
    };

    /// These weights with the shape terms `group`, `thin` and `spot` (E010).
    pub const fn with_shape(self, group: i64, thin: i64, spot: i64) -> Params {
        Params {
            group,
            thin,
            spot,
            ..self
        }
    }

    /// These weights with the terms `inside` and `toward` (E010).
    pub const fn with_course(self, inside: i64, toward: i64) -> Params {
        Params {
            inside,
            toward,
            ..self
        }
    }
}

fn xy(cell: usize) -> (u8, u8) {
    ((cell % SIZE) as u8, (cell / SIZE) as u8)
}

/// Steps over non-void cells from the cells of `from`; `u8::MAX` where there
/// is no path.
pub fn distances(state: &State, from: Bits) -> [u8; CELLS] {
    let mut dist = [u8::MAX; CELLS];
    let valid = state.map().valid;
    let mut frontier = from & valid;
    let mut seen = frontier;
    let mut d = 0u8;
    while !frontier.is_empty() {
        for cell in frontier.iter() {
            dist[cell] = d;
        }
        let next = (frontier.neighbours() & valid).and_not(seen);
        seen |= next;
        frontier = next;
        d = d.saturating_add(1);
    }
    dist
}

/// The fewest steps from a cell of one territory to a cell of the other,
/// `u8::MAX` if there is no path.
pub fn gap(state: &State) -> u8 {
    let dist = distances(state, state.owned(0));
    state
        .owned(1)
        .iter()
        .map(|cell| dist[cell])
        .min()
        .unwrap_or(u8::MAX)
}

/// What one turn of the opening knows about the map.
struct Turn<'a> {
    params: &'a Params,
    me: usize,
    /// Steps from the enemy's territory.
    theirs: [u8; CELLS],
    /// Steps from the enemy HQ.
    to_hq: [u8; CELLS],
    /// Neutral cells not yet claimed by a command of this turn.
    free: Bits,
    /// The free cells of our side: at least as near our territory as the
    /// enemy's.
    side: Bits,
    /// Our cells, with those taken by the commands of this turn.
    ours: Bits,
    /// The mine spots.
    spots: Bits,
    /// Our units, where this turn's commands so far put them (E051).
    units: Bits,
}

impl Turn<'_> {
    fn new<'a>(state: &State, params: &'a Params) -> Turn<'a> {
        let me = state.to_act();
        let mine = distances(state, state.owned(me));
        let theirs = distances(state, state.owned(1 - me));
        let to_hq = distances(state, Bits::cell(HQ[1 - me]));
        let free = state.map().valid.and_not(state.owned(0) | state.owned(1));
        let mut side = Bits::EMPTY;
        for cell in free.iter() {
            if mine[cell] <= theirs[cell] {
                side.set(cell);
            }
        }
        Turn {
            params,
            me,
            theirs,
            to_hq,
            free,
            side,
            ours: state.owned(me),
            spots: state.map().spots,
            units: state.units(me),
        }
    }

    /// How much a free cell is worth taking now: 3 for each free cell next to
    /// it, 2 for each step it is nearer the enemy's territory than 12, less a
    /// quarter of its steps to the enemy HQ (a tie-break toward the middle);
    /// with the shape terms (E010), more for each of our cells next to it and
    /// less when only one is.
    fn value(&self, cell: usize) -> i64 {
        let p = self.params;
        let open = i64::from((Bits::cell(cell).neighbours() & self.free).count());
        let cap = p.contest_cap;
        let contest = i64::from(cap) - i64::from(self.theirs[cell].min(cap));
        let hq = if p.hq_div > 0 {
            i64::from(self.to_hq[cell].min(30)) / p.hq_div
        } else {
            0
        };
        let own = i64::from((Bits::cell(cell).neighbours() & self.ours).count());
        let line = if own <= 1 { p.thin } else { 0 };
        let spot = if self.spots.test(cell) { p.spot } else { 0 };
        let spot = if cell == hq_spot(self.me) && self.spots.test(cell) {
            spot + p.hq_spot
        } else {
            spot
        };
        let stuck = if open == 0 { p.inside } else { 0 };
        let toward = p.toward * (22 - i64::from(self.to_hq[cell].min(22)));
        let crowd = p.crowd * i64::from((Bits::cell(cell).neighbours() & self.units).count());
        p.open * open + p.contest * contest - hq + p.group * own - line + spot - stuck + toward
            - crowd
    }

    /// The cell of `cells` worth most, the lowest index (as the side to act
    /// sees it, E130) on a tie.
    fn best(&self, cells: Bits) -> Option<usize> {
        let sym = self.params.mirrored(self.me);
        cells
            .iter()
            .max_by_key(|&cell| (self.value(cell), std::cmp::Reverse(tie_index(sym, cell))))
    }

    fn claim(&mut self, cell: usize) {
        self.free.clear(cell);
        self.side.clear(cell);
        self.ours.set(cell);
        self.units.set(cell);
    }
}

/// Applies `command` to `state` and keeps it in `out` if the rules accept it;
/// whether they did.
fn play(state: &mut State, command: Command, out: &mut Vec<Command>) -> bool {
    let accepted = state.apply(command);
    if accepted {
        out.push(command);
    }
    accepted
}

/// Moves the unit on `from` toward `to`; whether the rules accepted it.
fn step(state: &mut State, from: usize, to: usize, out: &mut Vec<Command>) -> bool {
    let Some((id, _)) = state.unit_at(from) else {
        return false;
    };
    let (x, y) = xy(to);
    play(state, Command::Move { id, x, y }, out)
}

/// Gold collected by the horizon, `h` turns away, from a unit trained now
/// that takes a new cell on each of its next `k` turns (its own cell pays its
/// upkeep), less its cost.
pub fn unit_return(h: i64, k: i64) -> i64 {
    let k = k.clamp(0, (h - 1).max(0));
    k * h - k * (k + 1) / 2 - UNIT_COST
}

/// The opening's commands for the player to act, or `None` once the
/// territories are [`GAP`] steps apart or less, or the game is over.
pub fn turn(state: &State) -> Option<Vec<Command>> {
    if state.outcome().is_some() || gap(state) <= GAP {
        return None;
    }
    Some(rules_turn(state))
}

/// [`rules_turn`] with other weights.
pub fn rules_turn_with(state: &State, params: &Params) -> Vec<Command> {
    turn_with(state, params, Buy::Payback)
}

/// How a turn of the opening buys.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Buy {
    /// While a purchase pays back by the horizon (`econ`'s rule).
    Payback,
    /// Up to this many mines, then up to this many trainings, where `econ`
    /// would place them, whatever they return.
    Exact { mines: u8, units: u8 },
}

/// The opening's moves with the weights `params`, then purchases by `buy`.
pub fn turn_with(state: &State, params: &Params, buy: Buy) -> Vec<Command> {
    let mut scratch = state.clone();
    let mut turn = Turn::new(state, params);
    let mut out = Vec::new();
    moves(&mut scratch, &mut turn, &mut out);
    match buy {
        Buy::Payback => purchases(&mut scratch, &mut turn, &mut out),
        Buy::Exact { mines, units } => exact(&mut scratch, &mut turn, mines, units, &mut out),
    }
    out
}

/// The opening's rules for the player to act, whatever the gap: what
/// [`turn`] plays while the territories are far apart. The harness plays them
/// on until the middle game.
pub fn rules_turn(state: &State) -> Vec<Command> {
    rules_turn_with(state, &Params::V003)
}

/// Units with a free neighbour, fewest choices first, each take the free
/// neighbour worth most that no other unit took; the others walk toward the
/// nearest free cell, of our side first.
fn moves(state: &mut State, turn: &mut Turn<'_>, out: &mut Vec<Command>) {
    let me = turn.me;
    let mut idle: Vec<usize> = Vec::new();
    loop {
        let enter = state.enterable(me, 1);
        let mut pick: Option<(u32, usize)> = None;
        for from in tie_order(turn.params.mirrored(me), state.movable_units()) {
            if idle.contains(&from) {
                continue;
            }
            let options = (Bits::cell(from).neighbours() & turn.free & enter).count();
            if options == 0 {
                idle.push(from);
            } else if pick.is_none_or(|(n, _)| options < n) {
                pick = Some((options, from));
            }
        }
        let Some((_, from)) = pick else {
            break;
        };
        // The unit does not crowd the cell it leaves (E051).
        turn.units.clear(from);
        match turn.best(Bits::cell(from).neighbours() & turn.free & enter) {
            Some(to) if step(state, from, to, out) => turn.claim(to),
            _ => {
                turn.units.set(from);
                idle.push(from);
            }
        }
    }
    for from in idle {
        if !state.movable_units().test(from) {
            continue;
        }
        let target = [turn.side, turn.free].into_iter().find_map(|cells| {
            cells.iter().min_by_key(|&cell| {
                (
                    state.map().distance(from, cell),
                    tie_index(turn.params.mirrored(me), cell),
                )
            })
        });
        if let Some(target) = target {
            step(state, from, target, out);
        }
    }
}

/// Trainings and mines, the one that returns more by the horizon first, while
/// the gold allows and the purchase pays back.
fn purchases(state: &mut State, turn: &mut Turn<'_>, out: &mut Vec<Command>) {
    let me = turn.me;
    let p = turn.params;
    let h = (p.horizon - i64::from(state.game_turn())).max(p.min_turns_left);
    // Both sides grow toward each other, so the gap closes by about two steps
    // a turn; a unit takes a cell a turn until then.
    let to_contact =
        (i64::from(gap(state)) - p.contact_offset).max(0) / p.contact_div.max(1) + p.after_contact;
    loop {
        let gold = state.gold(me);
        let units = state.unit_count(me) as i64;
        let room = i64::from(turn.side.count());
        let cell = turn.best(state.near_active(me) & turn.free & state.enterable(me, 1));
        let unit_gain = unit_return(h, (room / (units + 1)).min(to_contact));
        let can_unit = cell.is_some() && gold >= UNIT_COST && unit_gain > 0;
        let mine_gain = 4 * h - BUILD_COST;
        let spot = mine_spot(state, turn);
        let can_mine = spot.is_some() && gold >= BUILD_COST && mine_gain > 0;
        if can_mine && (!can_unit || mine_gain >= unit_gain) {
            let (x, y) = xy(spot.unwrap_or_default());
            if play(state, Command::BuildMine { x, y }, out) {
                continue;
            }
            break;
        }
        let Some(cell) = cell.filter(|_| can_unit) else {
            break;
        };
        let (x, y) = xy(cell);
        if !play(state, Command::Train { level: 1, x, y }, out) {
            break;
        }
        turn.claim(cell);
    }
}

/// The own empty mine spot nearest the HQ among those more than
/// `safe_spot` steps from the enemy's territory.
fn mine_spot(state: &State, turn: &Turn<'_>) -> Option<usize> {
    let me = turn.me;
    (state.map().spots & state.active(me) & state.empty_cells())
        .iter()
        .filter(|&spot| turn.theirs[spot] > turn.params.safe_spot)
        .min_by_key(|&spot| {
            (
                state.map().distance(HQ[me], spot),
                tie_index(turn.params.mirrored(me), spot),
            )
        })
}

/// Up to `mines` mines, then up to `units` trainings, where the payback rule
/// would place them, while the gold allows.
fn exact(state: &mut State, turn: &mut Turn<'_>, mines: u8, units: u8, out: &mut Vec<Command>) {
    let me = turn.me;
    for _ in 0..mines {
        let Some(spot) = mine_spot(state, turn) else {
            break;
        };
        let (x, y) = xy(spot);
        if !play(state, Command::BuildMine { x, y }, out) {
            break;
        }
    }
    for _ in 0..units {
        let Some(cell) = turn.best(state.near_active(me) & turn.free & state.enterable(me, 1))
        else {
            break;
        };
        let (x, y) = xy(cell);
        if !play(state, Command::Train { level: 1, x, y }, out) {
            break;
        }
        turn.claim(cell);
    }
}

#[cfg(test)]
mod tests;
