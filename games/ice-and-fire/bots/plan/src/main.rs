//! Plan bot for A Code of Ice and Fire (experiments E002 to E004, E010): a search
//! after the contest's winner (`games/ice-and-fire/research/README.md`,
//! "What strong bots do"), with a planned opening
//! (`games/ice-and-fire/research/early-game.md`).
//!
//! A turn is a list of commands, the plan. The bot first looks for a lethal
//! move or chain of trainings and plays it. Until the middle game (it can pay
//! a chain of trainings to an enemy cell), and at most to game turn 5 (E189;
//! turn 6 since E067), it plays the opening
//! (`ice_and_fire_opening::planned` with the solo planner, E010): v003's
//! opening by rules, with weights for a compact shape and a pull toward the
//! enemy HQ chosen turn by turn by a beam search over our next 8 turns as if
//! the opponent passed (`ice_and_fire_opening::solo`), which rates the
//! territory, the income and the gold, less the cells one capture would cut
//! off, the joints and the ends of lines, plus the land nearer us than the
//! enemy and the progress toward its HQ; it builds no mine and weighs land
//! above income (E034), and a cell is worth less for each of our units next
//! to it, so that units spread (E051). The plan is made on the first turn,
//! kept while our side of the board is as predicted, and made again within
//! the turn's time otherwise. Else it climbs: from
//! the start of the turn it keeps adding the single action (a move, a
//! training, a tower, a mine, one of the best cuts, a lethal chain) that most
//! raises the score of the plan, until none does or the time is up. The score
//! of a plan is the worst evaluation of the state after it, our turn ended,
//! over the replies of the opponent in a memory (its lethal chain, its best
//! cuts, bronze's greedy turn and its own plan, the same climb from its seat
//! with up to 300 tries (E019), each answered by the plan). After a climb
//! the opponent's replies to the plan are added to the memory and the plan is
//! searched again against them; when that teaches nothing new, the next climb
//! may not start with the first action of a plan found so far (E014), until
//! the time is up. Every other climb instead takes one command out of the
//! best plan and goes on from there (E220). The plan that scores best against the whole memory and
//! its own replies (E027) is played; a plan whose replies the time cut is
//! checked against them first, before the hard limit. Cuts are chains of up
//! to 5 trainings (E014). The evaluation is a small network fitted on the
//! scores of the search itself and on the results of games ([`net`], E218,
//! E219), with a share of the hand-made one before it ([`eval`], E220).
//!
//! The input never names the league, so the bot plays with all the rules
//! (Bronze). Each command sent was accepted by the engine, in order, on a
//! scratch copy of the state. A turn whose text does not read as a state is
//! answered with `WAIT`; a bad count line or input that ends in the middle of
//! a turn ends the bot with exit code 1. The time budget of a turn is 45 ms
//! times `CG_TIME_SCALE`, 800 ms on the first turn (of CodinGame's 1,000
//! ms), of which the opening's plan takes about 610 ms. With `CG_FIXED_ITERS`
//! set to a positive number (tests only, never on CodinGame) a turn has no
//! deadline: the opening searches all its widths and the middle game stops
//! after that many tries, so that a game replays exactly (ADR 0025). Debug
//! output goes to stderr only.
//!
//! Built with `--features analysis`, the binary also measures a bank of
//! positions (`bank`) and times the search on one (`speed`), see the
//! `analysis` module; bots never carry that code.

mod actions;
#[cfg(feature = "analysis")]
mod analysis;
mod cuts;
mod eval;
mod mines;
mod net;
mod search;
mod session;
mod strategy;
mod types;

use std::io;
use std::time::{Duration, Instant};

use ice_and_fire_opening::assign::{self, Purchase};
use ice_and_fire_opening::econ::Params;
use ice_and_fire_opening::planned::{Planned, Planner, TiePick};
use ice_and_fire_opening::solo::{self, Objective, Order};

use crate::search::{Limit, DEEP, DEEP_MS};

/// The time of a turn at CodinGame's limits, milliseconds: 50 ms, less a
/// margin for the input, the output and a busy machine; 40 before E055,
/// which found no timeout at 45 on calibrated runners.
const BUDGET_MS: f64 = 45.0;
/// The first turn's time, of CodinGame's 1,000 ms (E010); the opening's
/// plan stops at 76% of it, about 610 ms.
const FIRST_BUDGET_MS: f64 = 800.0;

/// How many times longer than CodinGame allows the bot thinks: 1 plays at
/// CodinGame's limits. Above 1 the bot is a teacher (E117), for an arena
/// that gives it room (`--time-tolerance-ms`, the screening's
/// `extra_tolerance_ms`); on CodinGame it would time out.
const THINK_SCALE: f64 = 1.0;

/// The share of the budget that the soft limit marks: the opening's choice
/// stops 40% of the way from it to the hard limit, and the middle game's
/// climbs 75% of the way (`search::CLIMB_SHARE`, E027; at it before), the
/// rest being for choosing the plan to play. E189: 0.7, with E190's step.
const SOFT_SHARE: f64 = 0.7;

/// The limits of the turn `turn` (1 first) that started at `start`.
fn limit(start: Instant, turn: u32) -> Limit {
    // With CG_FIXED_ITERS (set by tests, never by CodinGame), a number of
    // tries and no deadline, so that a game replays exactly (ADR 0025). It
    // is read as the arena and the other searches read it.
    if let Some(max_evals) = std::env::var("CG_FIXED_ITERS")
        .ok()
        .and_then(|n| n.trim().parse().ok())
        .filter(|&n| n > 0)
    {
        return Limit {
            soft: None,
            hard: None,
            deep: None,
            max_evals,
        };
    }
    // A scale beyond 100 is no use and could overflow the clock.
    // The first turn is the opening's: a teacher's scale is capped at 10
    // there (E118), so that it stays within about 8 s of the time scale.
    let think = if turn == 1 {
        THINK_SCALE.min(10.0)
    } else {
        THINK_SCALE
    };
    let scale = (cg_core::time::time_scale() * think).min(100.0);
    let ms = if turn == 1 {
        FIRST_BUDGET_MS
    } else {
        BUDGET_MS
    };
    let budget = Duration::from_secs_f64(ms / 1000.0 * scale);
    // A deep turn (E118) ends at DEEP_MS of CodinGame's time scale, after
    // today's search at its own budget.
    let deep = DEEP.map(|_| {
        let scale = cg_core::time::time_scale().min(100.0);
        start + Duration::from_secs_f64(DEEP_MS / 1000.0 * scale)
    });
    Limit {
        soft: Some(start + budget.mul_f64(SOFT_SHARE)),
        hard: Some(start + budget),
        deep,
        max_evals: u64::MAX,
    }
}

/// The number of our turns an opening plan covers: the middle game starts
/// at our eighth turn in the median game (E010); 9, two beyond, won the
/// screening (E052, E055; 8 and 10 did less; 12 with E095's order was
/// level with 9). E189: 8, with the rest of E188's low corner.
const OPENING_TURNS: usize = 8;

/// What the opening's plans maximize: the solo planner's weights, written
/// out (E010), with cells 3 and income 1 rather than 4 and 3 (E034): the
/// opening spends on land rather than on income. E189: cells 2, income 0,
/// cut 1 and reach 4, with the rest of E188's low corner.
const OBJECTIVE: Objective = Objective {
    cells: 2,
    income: 0,
    gold: 1,
    cut: 1,
    joints: 2,
    tips: 2,
    reach: 4,
    voronoi: 1,
    chokes: 0,
    assign: false,
    order: ORDER,
};

/// The game turn from which the opening replans every turn, from the real
/// position (E073); 0: only when our side leaves the plan, as in v029.
const REPLAN_FROM: u32 = 0;

/// How the opening compares its plans (E073): the weighted sum above in
/// v029; `Central(Linear(7))`, the most land then the cells nearest the
/// middle, in v030 to v032; since E095 the most land, then the least total
/// distance from our land to each cell of the frontier (ring 0), each
/// distance capped at 8, so that the opening heads for the whole frontier,
/// both flanks, rather than one (caps 4 and 12 did as well). E189: cap 6,
/// with the rest of E188's low corner.
const ORDER: Order = Order::Frontier { cap: 6 };

/// The opening uses a mine spot only when the enemy's territory is more than
/// this many steps from it: `u8::MAX`, so it builds no mine (E034; v003's
/// opening used 3). The middle game's search builds them (E033).
const OPENING_SAFE_SPOT: u8 = u8::MAX;

/// How much less a cell is worth to the opening's moves and trainings for
/// each of our units next to it (E051): 0 in v022; 2 won the screening (4
/// did less, 8 and 16 lost). E189: 1, with the rest of E188's low corner.
const OPENING_CROWD: i64 = 1;

/// E133: whom the opening picks the tie order for, raw or mirrored, by a
/// playout of both sides' greedy openings up to the handover (the order with
/// the higher Voronoi lead): `Off` is v037's.
const TIE_PICK: TiePick = TiePick::Blue;

/// The game turn by which a purchase of the opening must pay back
/// (`Params::horizon`, E056): 15 in v023, as in v003's opening; 18 won the
/// screening (17 and 19 did not gain, 21 lost), so that the opening buys a
/// few more units once they spread (E051). E189: 16, with the rest of
/// E188's low corner.
const OPENING_HORIZON: i64 = 16;

/// The cells a unit is expected to take after the territories meet
/// (`Params::after_contact`, E056): 0 in v023.
const OPENING_AFTER_CONTACT: i64 = 0;

/// The widest beam of the opening's plans when a turn has no deadline
/// (`CG_FIXED_ITERS`, tests only; on CodinGame the plans search until the
/// turn's deadline, whatever this is): 64 before E055, whose 9-turn plans
/// made an untimed replan take about 1.5 s, near the 2.5 s the arena gives
/// an answer in the determinism check (`scripts/check-determinism.sh`).
const OPENING_MAX_WIDTH: usize = 32;

/// Whether the opening is the joint frontier assignment (E072) rather than
/// the solo planner's.
const ASSIGN: bool = false;

/// The joint frontier assignment's settings (E072), its payback rule with
/// the opening's own weights.
const ASSIGN_SETTINGS: assign::Settings = assign::Settings {
    spacing: 3,
    slack: 1,
    choke_bonus: 4,
    late: 2,
    extra: 2,
    detour: 2,
    take_first: true,
    reserve: true,
    fewest_first: true,
    buy: Purchase::Payback,
    fill: true,
    params: Params {
        safe_spot: OPENING_SAFE_SPOT,
        crowd: OPENING_CROWD,
        horizon: OPENING_HORIZON,
        after_contact: OPENING_AFTER_CONTACT,
        ..Params::V003
    },
};

/// The opening: the joint frontier assignment when [`ASSIGN`] is set, else
/// v003's opening with the solo planner's weight sets, planned over
/// [`OPENING_TURNS`] of our turns within the turn's time.
fn opening() -> Planned {
    if ASSIGN {
        return Planned::new(Planner::Assign(ASSIGN_SETTINGS), Vec::new(), Params::V003);
    }
    opening_of(OPENING_MAX_WIDTH)
}

/// The opening with beams up to `width` when a turn has no deadline.
fn opening_of(width: usize) -> Planned {
    let planner = Planner::Solo {
        turns: OPENING_TURNS,
        width,
        objective: OBJECTIVE,
        replan_from: REPLAN_FROM,
    };
    let sets = solo::SETS
        .iter()
        .map(|&params| Params {
            safe_spot: OPENING_SAFE_SPOT,
            crowd: OPENING_CROWD,
            horizon: OPENING_HORIZON,
            after_contact: OPENING_AFTER_CONTACT,
            ..params
        })
        .collect();
    Planned::new(planner, sets, Params::V003).with_tie_pick(TIE_PICK)
}

fn main() {
    #[cfg(feature = "analysis")]
    analysis::main_if_asked();
    net::load();
    let stdin = io::stdin();
    let stdout = io::stdout();
    if let Err(err) = session::play(&limit, opening(), stdin.lock(), stdout.lock()) {
        eprintln!("plan: {err}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests;
