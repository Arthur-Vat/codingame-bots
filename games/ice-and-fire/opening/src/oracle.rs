//! The exact early game of one side alone (E072, the "optimal plans" study of
//! phase 2 of the early-game plan,
//! `games/ice-and-fire/research/codingame/2026-11-19-early-game.md`), as a
//! library for analysis tools (`examples/oracle`).
//!
//! One side plays its first `T` turns, the other passing, under the engine's
//! rules: each turn its units step onto a neighbour or stay, then it trains
//! level-1 units on cells next to its active land (no mines, no towers, no
//! level 2 or 3). States are merged when they are the same for the rest of the
//! game (our cells, our units' places, our gold; unit ids do not matter).
//!
//! Every search cuts with one upper bound on the cells a state can still
//! reach: the economy with every unit taking a new cell every turn and the
//! gold spent on trainings as soon as it allows,
//!
//! ```text
//! each turn left: k = gold / 10; cells += units + k; units += k;
//!                 gold += cells − units − 10 k
//! ```
//!
//! - `search`: the state key, the turns, the bound, [`solve`] (the layers of
//!   end keys) and [`Dfs`] (the depth-first and branch-and-bound search).
//! - `goals`: what a plan reaches ([`Reached`]), the [`Goal`]s and [`Best`]
//!   plans, [`play`] and [`replay`], the zones of a map.
//! - `text`: the plan text CodinGame reads, and the lines of the output files.
//! - `check`: the searches against a full enumeration.
//! - `propose`: opening proposals from any position, with mines (the area
//!   bank's opening theme).
//!
//! Analysis only: behind the `analysis` feature, so that the bundler drops it
//! and no bot carries it.

mod check;
mod goals;
pub mod propose;
mod search;
mod text;

#[cfg(test)]
mod tests;

pub use check::check;
pub use goals::{play, reached, replay, zones_of, Best, Goal, Reached};
pub use propose::{propose, toward_centre, Facts, Objective, Planned, Proposal, Proposals};
pub use search::{central, from_words, ones, solve, weighed, Dfs, Key, Plan, Weights, CENTRAL};
pub use text::{parse_plan, plan_text, plans_line, PLANS_HEADER};
