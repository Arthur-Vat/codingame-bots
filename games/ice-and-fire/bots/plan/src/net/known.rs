//! What the training of a network needs to know of a position besides its
//! state, found as the bot finds it ([`super::score`]).

use ice_and_fire_engine::state::MAX_TURNS;
use ice_and_fire_engine::{State, HQ};
use ice_and_fire_tactics::chain::{cost_to_within, UNREACHABLE};
use ice_and_fire_tactics::eval::margin_and_reach;
use ice_and_fire_trainer::record::Known;

use super::takes_hq_now;
use crate::eval::{exposed_cut, movers_from, MARGIN_MOVER_LEVEL};

/// That of `state`, the start of a turn.
pub fn known(state: &State) -> Known {
    let me = state.to_act();
    let [(ours, rx), (theirs, ry)] = [me, 1 - me]
        .map(|side| margin_and_reach(state, side, movers_from(state, side, MARGIN_MOVER_LEVEL)));
    let cut = |side: usize, reach| {
        let active = state.active(side);
        exposed_cut(active, HQ[side], reach & active)
    };
    let wins = takes_hq_now(state, ours);
    Known {
        reaches: [rx, ry],
        margins: [ours, theirs],
        cuts: [cut(me, ry), cut(1 - me, rx)],
        wins,
        threatened: !wins && threatens_hq(state, theirs),
    }
}

/// Whether the other side, whose margin is `margin`, could pay for a chain
/// that takes the HQ of the side to act if that side passed. When its start
/// of turn changes nothing but its gold ([`State::start_keeps`]), its gold
/// is then the margin's gold and income and its units all step, so that a
/// margin of 0 or more is such a chain and one below -10 rules it out; else
/// the chain is searched after the turn.
pub fn threatens_hq(state: &State, margin: i64) -> bool {
    let me = state.to_act();
    let other = 1 - me;
    let full = || {
        let mut next = state.clone();
        next.end_turn();
        let gold = next.gold(other);
        next.outcome().is_none() && cost_to_within(&next, other, true, HQ[me], gold) != UNREACHABLE
    };
    let ends_game = me == 1 && state.game_turn() >= MAX_TURNS;
    let answer = if !ends_game && state.start_keeps(other) && !(-10..0).contains(&margin) {
        margin >= 0
    } else {
        full()
    };
    debug_assert_eq!(answer, full());
    answer
}
