//! The hand-made evaluation as a whole, for the analysis tools and the tests of
//! its terms: the bot reads [`eval_beside`] alone, beside its networks.

use ice_and_fire_tactics::eval::{
    can_take_hq_now, evaluate_with_movers, evaluate_with_parts, margin_and_reach, WIN,
};

use super::*;

/// E185: the side to act that can pay now for its chain of trainings to the
/// other's HQ (`ice_and_fire_tactics::eval::can_take_hq_now`) wins this turn,
/// so it counts this many points more, and the shared evaluation's threat on
/// its own HQ (`WIN / 2`, which assumes it passes) is left out. `None`: v044,
/// which counts such a chance only as a standing threat ([`standing`]).
pub const WIN_FIRST: Option<i64> = Some(1000);

/// The hand-made evaluation of `state` for `seat`, higher is better for it:
/// the bot's before the network (E218).
pub fn eval(state: &State, seat: usize) -> i64 {
    eval_with(state, seat, &WEIGHTS)
}

/// [`eval`] with the term weights `w` rather than [`WEIGHTS`].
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

/// [`strong_units_of`] the units of `seat` in `state`.
pub fn strong_units(state: &State, seat: usize) -> i64 {
    strong_units_of(on_active(state, seat))
}

/// [`over_if_late`] for the units of `seat` in `state`.
pub fn over(state: &State, seat: usize) -> i64 {
    over_if_late(state, on_active(state, seat))
}
