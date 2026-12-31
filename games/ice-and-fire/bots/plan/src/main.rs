//! Plan bot for A Code of Ice and Fire (experiments E002 to E004, E010): a search
//! after the contest's winner (`games/ice-and-fire/research/README.md`,
//! "What strong bots do"), from the first turn on: up to v049 a planned
//! opening played the first turns (E010; until game turn 3 since E220), which
//! the search took over in E221.
//!
//! A turn is a list of commands, the plan. The bot first looks for a lethal
//! move or chain of trainings and plays it. Else it climbs: from
//! the start of the turn it keeps adding the single action (a move, a
//! training, a tower, a mine, one of the best cuts, a lethal chain) that most
//! raises the score of the plan, until none does or the time is up. The score
//! of a plan is the worst evaluation of the state after it, our turn ended,
//! over the replies of the opponent in a memory (its lethal chain, its best
//! cuts and its own plan, the same climb from its seat
//! with up to 300 tries (E019), each answered by the plan). After a climb
//! the opponent's replies to the plan are added to the memory and the plan is
//! searched again against them; when that teaches nothing new, the next climb
//! may not start with the first action of a plan found so far (E014), until
//! the time is up. Every other climb instead takes one command out of the
//! best plan and goes on from there (E220). The plan that scores best against the whole memory and
//! its own replies (E027) is played; a plan whose replies the time cut is
//! checked against them first, before the hard limit. Cuts are chains of up
//! to 7 trainings (E220). The evaluation is the mean of a few small networks
//! fitted on the scores of the search itself and on the results of games
//! ([`net`], E218, E219, E222), with a share of the hand-made one before it ([`eval`], E220).
//! In the last third of the time, the five best plans are compared by a short
//! game from each: the opponent's turn, then ours, both searched (E224).
//!
//! The input never names the league, so the bot plays with all the rules
//! (Bronze). Each command sent was accepted by the engine, in order, on a
//! scratch copy of the state. The game's text is trusted, not
//! checked ([`session`]). The time budget of a turn is 61 ms
//! times `CG_TIME_SCALE`, less once the machine froze in the game (E228), and 800
//! ms on the first turn (of CodinGame's 1,000 ms). With `CG_FIXED_ITERS` set to a positive number (tests only, never on
//! CodinGame) a turn has no deadline: the search stops after that many
//! tries, so that a game replays exactly (ADR 0025). Debug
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
mod net;
mod search;
mod session;
#[cfg(feature = "analysis")]
mod strategy;
#[cfg(feature = "analysis")]
mod types;

use std::io;
use std::time::{Duration, Instant};

use crate::search::{watch, Limit};

/// The time of a turn at CodinGame's limits, milliseconds, by the freezes seen in
/// the game so far: none, one, more (E228; 58 always in E227, 45 before). CodinGame
/// says 50 and cuts an answer 62 to 66 ms after our clock starts; ours leaves some
/// 4 ms before this time. What makes one late is that the machine freezes, and
/// it does so again more often once it has.
const BUDGET_MS: [f64; 3] = [61.0, 54.0, 50.0];
/// From when on, in the same milliseconds, a freeze that ends makes the turn answer
/// at once (E228).
const HURRY_MS: f64 = 30.0;
/// The first turn's time, of CodinGame's 1,000 ms (E010).
const FIRST_BUDGET_MS: f64 = 800.0;

/// How many times longer than CodinGame allows the bot thinks: 1 plays at
/// CodinGame's limits. Above 1 the bot is a teacher (E117), for an arena
/// that gives it room (`--time-tolerance-ms`, the screening's
/// `extra_tolerance_ms`); on CodinGame it would time out.
const THINK_SCALE: f64 = 1.0;

/// The share of the budget that the soft limit marks (E189). The climbs of
/// the turn stop where the short games need the rest (`search::PLAY_SHARE`,
/// E224), whatever this share; those of the short games' own searches stop
/// 75% of the way from their soft limit to their hard one
/// (`search::CLIMB_SHARE`, E027).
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
            max_evals,
        };
    }
    // A scale beyond 100 is no use and could overflow the clock.
    // A teacher's scale is capped at 10 on the first turn (E118), so that it stays within about 8 s of the time scale.
    let think = if turn == 1 {
        THINK_SCALE.min(10.0)
    } else {
        THINK_SCALE
    };
    let scale = (cg_core::time::time_scale() * think).min(100.0);
    let hurry = Duration::from_secs_f64(HURRY_MS / 1000.0 * scale);
    let freezes = watch(start, (turn > 1).then(|| start + hurry));
    let ms = if turn == 1 {
        FIRST_BUDGET_MS
    } else {
        BUDGET_MS[(freezes as usize).min(2)]
    };
    let budget = Duration::from_secs_f64(ms / 1000.0 * scale);
    Limit {
        soft: Some(start + budget.mul_f64(SOFT_SHARE)),
        hard: Some(start + budget),
        max_evals: u64::MAX,
    }
}

fn main() {
    #[cfg(feature = "analysis")]
    analysis::main_if_asked();
    net::load();
    let stdin = io::stdin();
    let stdout = io::stdout();
    session::play(&limit, stdin.lock(), stdout.lock());
}

#[cfg(test)]
mod tests;
