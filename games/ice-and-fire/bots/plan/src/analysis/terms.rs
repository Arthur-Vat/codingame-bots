//! `terms`: the value of each term of the evaluation, before its weight
//! (`crate::eval::WEIGHTS`), on each position of a bank, for fitting the
//! weights on game outcomes (E116).
//!
//! ```text
//! terms --positions BANK [--every K]
//! ```
//!
//! One JSON line for every K-th position (default 1), for the side to act:
//! the position's `name`, its `ply`, the `seat` to act, its game `turn`, `finished` (the game is over),
//! `threat` (the opponent could take the HQ: the evaluation counts
//! `-WIN / 2`, which no weight touches), `eval` (the bot's evaluation) and
//! `terms`, the terms in the order of `crate::eval::WEIGHTS`, ours less
//! theirs. At weights of 100, for a position neither finished nor with the
//! threat, the terms and `fixed` add up to `eval`: `fixed` is the part of
//! the evaluation no weight touches (E121's charge for level-1 units standing
//! far from land they can take, `crate::eval::stuck`). A position that cannot
//! be read is reported on stderr and left out.

use std::fmt::Write as _;

use ice_and_fire_engine::State;
use ice_and_fire_tactics::eval::{evaluate_with_movers, pressure, side_parts, WIN};

use super::read_bank;
use crate::eval::whole::{eval, eval_with, over, strong_units, WIN_FIRST};
use crate::eval::*;

/// The names of the terms, in the order of [`WEIGHTS`].
pub const NAMES: [&str; TERMS] = [
    "gold",
    "income",
    "cells",
    "units",
    "towers",
    "pressure",
    "standing",
    "debt",
    "shape",
    "strong",
    "idle",
    "threatened",
    "mines",
    "wall",
    "goal",
    "voronoi",
    "flank",
];

/// The terms of the score of `seat` in a game not over, before the weights.
pub fn raw(state: &State, seat: usize) -> [i64; TERMS] {
    let other = 1 - seat;
    let movers = [
        movers_from(state, seat, MARGIN_MOVER_LEVEL),
        movers_from(state, other, MARGIN_MOVER_LEVEL),
    ];
    let (_, margins) = evaluate_with_movers(state, seat, movers);
    let (ours, theirs) = (side_parts(state, seat), side_parts(state, other));
    let exposed_ours = exposed(state, seat);
    let exposed_theirs = exposed(state, other);
    let mut out = [0; TERMS];
    for i in 0..5 {
        out[i] = ours[i] - theirs[i];
    }
    out[5] = pressure(margins[0]) - pressure(margins[1]);
    out[6] = standing(margins[0]) - standing(margins[1]);
    out[7] = -2 * debt(state, seat) + 2 * debt(state, other);
    out[8] = shape(state, seat);
    out[9] = strong_units(state, seat) - strong_units(state, other);
    out[10] = -idle(state, seat) + idle(state, other);
    // E204's relief belongs to the threatened cells, as in `eval_with`.
    let relief = if MOVER_LEVEL == MARGIN_MOVER_LEVEL {
        killable_relief(
            state,
            seat,
            &movers,
            &[reach(state, seat), reach(state, other)],
        )
    } else {
        0
    };
    out[11] = threat_points(state, seat, exposed_ours, exposed_theirs) + relief;
    out[12] = mines(state, seat, exposed_ours) - mines(state, other, exposed_theirs);
    out[13] = wall(state, seat) - wall(state, other);
    out[14] = goal(state, seat);
    out[15] = voronoi(state, seat);
    out[16] = flank(state, seat);
    out
}

/// The part of the score of `seat` in a game not over that no weight
/// touches, besides the threat to the HQ: E121's [`stuck`] and E141's
/// [`crowd`], [`crowd_back`], [`over`] and [`spot_claim`], and E142's
/// [`surplus`], ours less theirs, E163's level 3s at the front
/// ([`l3_front`]), E185's points for a win now ([`win_first`]), and E196's
/// cut threat ([`cut_threat`]) and E199's kill threat ([`kill_threat`]).
pub fn fixed(state: &State, seat: usize) -> i64 {
    let other = 1 - seat;
    let (ours, theirs) = (exposed(state, seat), exposed(state, other));
    -stuck(state, seat) + stuck(state, other) - crowd(state, seat) + crowd(state, other)
        - crowd_back(state, seat)
        + crowd_back(state, other)
        - over(state, seat)
        + over(state, other)
        - surplus(state, seat)
        + surplus(state, other)
        + spot_claim(state, seat, ours)
        - spot_claim(state, other, theirs)
        + l3_front(state, seat)
        + win_first(state, seat)
        + cut_threat(state, seat, ours, theirs)
        + kill_threat(state, seat, ours, theirs)
}

/// E185's points ([`WIN_FIRST`]), as `eval` adds them (a copy, as
/// [`l3_front`]): the side to act that can pay now for its chain of
/// trainings to the other's HQ counts them more, the other as many less.
/// `eval` then also leaves out the threat on the HQ of that side, which the
/// dump's `threat` reads.
pub fn win_first(state: &State, seat: usize) -> i64 {
    use ice_and_fire_tactics::eval::can_take_hq_now;
    match WIN_FIRST {
        Some(points) if state.outcome().is_none() && can_take_hq_now(state, state.to_act()) => {
            if seat == state.to_act() {
                points
            } else {
                -points
            }
        }
        _ => 0,
    }
}

/// E163's term ([`L3_FRONT`]), as `eval` adds it (a copy: making the bot's
/// own function public would change the frozen v044 bundles): the level 3s of
/// `seat` at its front less the enemy's, each while its gate is open.
pub fn l3_front(state: &State, seat: usize) -> i64 {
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

/// Runs `terms` with its arguments (after the word `terms`).
pub fn run(args: &[String]) -> Result<String, String> {
    let mut positions = None;
    let mut every = 1usize;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .cloned()
                .ok_or_else(|| format!("{arg} needs a value"))
        };
        match arg.as_str() {
            "--positions" => positions = Some(value()?),
            "--every" => every = value()?.parse().map_err(|_| "bad --every")?,
            other => return Err(format!("unknown argument {other}")),
        }
    }
    if every == 0 {
        return Err("--every must be at least 1".into());
    }
    let path = positions.ok_or("terms needs --positions FILE")?;
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    let mut out = String::new();
    for position in read_bank(&text)?.iter().step_by(every) {
        let state = match position.state() {
            Ok(state) => state,
            Err(err) => {
                eprintln!("left out: {}: {err}", position.name);
                continue;
            }
        };
        let seat = state.to_act();
        let finished = state.outcome().is_some();
        let value = eval(&state, seat);
        let terms = if finished {
            [0; TERMS]
        } else {
            raw(&state, seat)
        };
        let rest = if finished { 0 } else { fixed(&state, seat) };
        let sum: i64 = terms.iter().sum::<i64>() + rest;
        // The terms add up to the evaluation at weights of 100, not at
        // `WEIGHTS`: the threat is read there.
        let threat = !finished && eval_with(&state, seat, &[100; TERMS]) - sum == -WIN / 2;
        let mut fields = String::new();
        for (name, term) in NAMES.iter().zip(terms) {
            if !fields.is_empty() {
                fields.push(',');
            }
            let _ = write!(fields, "\"{name}\":{term}");
        }
        let _ = writeln!(
            out,
            "{{\"name\":\"{}\",\"ply\":{},\"seat\":{seat},\"turn\":{},\"finished\":{finished},\"threat\":{threat},\"eval\":{value},\"fixed\":{rest},\"terms\":{{{fields}}}}}",
            position.name, position.ply, position.game_turn
        );
    }
    Ok(out)
}
