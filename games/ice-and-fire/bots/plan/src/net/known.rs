//! What the training of a network needs to know of a position besides its
//! state, found as the bot finds it ([`super::score`]).

use ice_and_fire_engine::{State, HQ};
use ice_and_fire_tactics::eval::margin_and_reach;
use ice_and_fire_trainer::record::Known;

use super::{takes_hq_now, threatens_hq};
use crate::eval::{exposed_cut, movers_from, CutUnits, MARGIN_MOVER_LEVEL};

/// That of `state`, the start of a turn.
pub fn known(state: &State) -> Known {
    let me = state.to_act();
    let [(ours, rx), (theirs, ry)] = [me, 1 - me]
        .map(|side| margin_and_reach(state, side, movers_from(state, side, MARGIN_MOVER_LEVEL)));
    let cut = |side: usize, reach| {
        let active = state.active(side);
        exposed_cut(active, HQ[side], reach & active, CutUnits::of(state, side))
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
