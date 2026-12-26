//! The plan bot's evaluation, for tools that score positions: the studio's
//! evaluation bar. The bot itself is `main.rs`, which does not use this file;
//! both are made of the same modules, so the bar always shows what the bot of
//! the current code thinks of a position.

// The modules' tests are the bot's (`main.rs`), and use what it has: a tool that
// builds this library for tests all the same (`cargo clippy --all-targets`) gets
// an empty one.
#![cfg(not(test))]
// The bot uses what this library does not.
#![allow(dead_code)]

mod actions;
#[cfg(feature = "analysis")]
mod analysis;
mod cuts;
mod eval;
mod net;
mod search;
#[cfg(feature = "analysis")]
mod session;
#[cfg(feature = "analysis")]
mod strategy;
#[cfg(feature = "analysis")]
mod types;

use ice_and_fire_engine::State;

/// The search's modules name it; nothing here has a clock.
const SOFT_SHARE: f64 = 1.0;

/// The points for which the odds of a win grow by a factor of e, as the search
/// counts them (`chance` in `search.rs`).
const POINTS: f64 = 80.0;

/// The chance, from 0 to 1, that `seat` wins from `state`, the start of the turn
/// of the side to act: what the networks predict, with no search. The first
/// call on a thread takes 30 to 60 ms more, to decode their weights.
pub fn chance(state: &State, seat: usize) -> f64 {
    1.0 / (1.0 + (-net::score(state, seat) as f64 / POINTS).exp())
}
