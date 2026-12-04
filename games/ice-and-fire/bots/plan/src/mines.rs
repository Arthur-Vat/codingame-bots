//! Mines at the root of a turn (E141): v038 builds a third to a half fewer
//! mines than zasmu. Three switches, all off (v038), act on the turn the bot
//! plays only, not on the replays of the deep step or the opponent's
//! replies: [`TOWER_TO_MINE`] turns the plan's towers that guard nothing
//! into mines, [`INVEST`] builds mines before the search when both sides
//! protect well, and [`EVEN`] builds them when the land is even and not at
//! risk. All use the safe free spot that the enemy's chains of
//! trainings need the most gold to reach ([`costliest_safe`]).

use ice_and_fire_engine::{Bits, Command, State, HQ};
use ice_and_fire_tactics::chain::cost_to;

use crate::actions::{costliest, spot_costs, xy};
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
pub const EVEN: u8 = 1;

/// E141: the most active cells either side may lead by for
/// [`even_and_safe`].
pub const EVEN_MARGIN: i64 = 6;

/// E141: the most exposed cells we may have for [`even_and_safe`].
pub const EVEN_EXPOSED: i64 = 2;

/// E141: the last game turn on which [`EVEN`] acts.
pub const EVEN_UNTIL: u32 = 20;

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
    let few = |seat: usize| i64::from(exposed(state, seat).count()) <= INVEST_EXPOSED;
    few(me) && few(1 - me) && !strike_within(state, me, 1) && !strike_within(state, 1 - me, 1)
}

/// Whether the land is even and we are not at risk (E141's [`EVEN`]): the
/// active cells differ by at most [`EVEN_MARGIN`], we have at most
/// [`EVEN_EXPOSED`] exposed cells, and the enemy cannot pay its chain to our
/// HQ with its gold plus its income.
pub fn even_and_safe(state: &State) -> bool {
    let me = state.to_act();
    let lead = i64::from(state.active(me).count()) - i64::from(state.active(1 - me).count());
    lead.abs() <= EVEN_MARGIN
        && i64::from(exposed(state, me).count()) <= EVEN_EXPOSED
        && !strike_within(state, 1 - me, 1)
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
