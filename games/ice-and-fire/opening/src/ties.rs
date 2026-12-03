//! E133: which tie order serves a side better, found by playing the opening
//! out. From the position, both sides play the greedy opening rule up to the
//! handover, once with our side's ties raw and once mirrored (the opponent's
//! raw); the order with the higher Voronoi lead is kept.

use ice_and_fire_engine::State;

use crate::econ::{self, Buy, Params};
use crate::middle;

/// The game turn at which the playout stops, if the middle game has not
/// begun.
const STOP_TURN: u32 = 7;

/// The greedy opening's weights, the ties of `seat` mirrored or not. The
/// four settings are the plan bot's `OPENING_SAFE_SPOT`, `OPENING_CROWD`,
/// `OPENING_HORIZON` and `OPENING_AFTER_CONTACT` (`bots/plan/src/main.rs`):
/// change them together.
fn params_of(seat: usize, mirrored: bool) -> Params {
    Params {
        safe_spot: u8::MAX,
        crowd: 2,
        horizon: 18,
        after_contact: 0,
        symmetric: mirrored && seat == 1,
        mirror_red: mirrored && seat == 0,
        ..Params::V003
    }
}

/// The Voronoi lead of `me` (the cells strictly nearer its active cells than
/// the opponent's, less the cells strictly nearer the opponent's) after both
/// sides play the greedy opening from `state` up to the handover, `me`'s ties
/// mirrored or not, the opponent's raw.
pub fn rollout_lead(state: &State, me: usize, mirrored: bool) -> i64 {
    let mut state = state.clone();
    let mine = params_of(me, mirrored);
    let theirs = params_of(1 - me, false);
    loop {
        if state.outcome().is_some() || state.game_turn() >= STOP_TURN || middle::reached(&state) {
            break;
        }
        let params = if state.to_act() == me { &mine } else { &theirs };
        let commands = econ::turn_with(&state, params, Buy::Payback);
        state.play_turn(&commands);
    }
    let ours = econ::distances(&state, state.active(me));
    let other = econ::distances(&state, state.active(1 - me));
    let mut net = 0;
    for c in state.map().valid.iter() {
        match ours[c].cmp(&other[c]) {
            std::cmp::Ordering::Less => net += 1,
            std::cmp::Ordering::Greater => net -= 1,
            std::cmp::Ordering::Equal => {}
        }
    }
    net
}

/// Whether `me`'s mirrored ties lead at least as well as its raw ones.
pub fn mirrored_is_better(state: &State, me: usize) -> bool {
    rollout_lead(state, me, true) >= rollout_lead(state, me, false)
}

#[cfg(test)]
mod tests;
