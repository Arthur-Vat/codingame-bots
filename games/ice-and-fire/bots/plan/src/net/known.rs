//! What the training of a network needs to know of a position besides its
//! state, found as the bot finds it ([`super::score`]).

use ice_and_fire_engine::state::MAX_TURNS;
use ice_and_fire_engine::{Bits, State, HQ};
use ice_and_fire_tactics::chain::{cost_to_within, UNREACHABLE};
use ice_and_fire_tactics::eval::{margin_and_reach, margin_and_reach_for};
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
        cheap: [Bits::EMPTY; 2],
        reaches: [rx, ry],
        margins: [ours, theirs],
        cuts: [cut(me, ry), cut(1 - me, rx)],
        wins,
        threatened: !wins && threatens_hq(state, theirs),
    }
}

/// [`known`], the side to act having its gold alone to spend when `alone`: its income
/// of this turn is in it already (E229).
///
/// `cheap` says what is cheap to take: 0 nothing (the networks up to E229), 1 for half of
/// what the side has to spend, 3 for that and one more income, else for that much gold; from 100 on, what `cheap - 100`
/// gold takes is all that the networks see of the reaches.
pub fn known_as(state: &State, alone: bool, cheap: i64) -> Known {
    let mut known = known(state);
    let me = state.to_act();
    let sides = [me, 1 - me];
    let has = |side: usize| {
        let next = if alone && side == me {
            0
        } else {
            state.income(side)
        };
        state.gold(side) + next
    };
    let taken = |side: usize, budget: i64| {
        let movers = movers_from(state, side, MARGIN_MOVER_LEVEL);
        margin_and_reach_for(state, side, movers, budget)
    };
    if alone {
        let (margin, reach) = taken(me, state.gold(me));
        let active = state.active(1 - me);
        known.margins[0] = margin;
        known.reaches[0] = reach;
        known.cuts[1] = exposed_cut(active, HQ[1 - me], reach & active);
    }
    if cheap > 0 {
        known.cheap = sides.map(|side| {
            let all = has(side);
            let budget = match cheap {
                1 => all / 2,
                // In two turns.
                3 => all + state.income(side).max(0),
                _ => all.min(cheap % 100),
            };
            taken(side, budget).1
        });
        if cheap >= 100 {
            known.reaches = std::mem::take(&mut known.cheap);
        }
    }
    known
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
