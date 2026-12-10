//! The game-agnostic core of position banks by theme.
//!
//! A bank is a set of key positions per theme (opening, mines, ...), with
//! proposals for each position, facts measured for each proposal, labels,
//! the calibration of a model panel against the owner, and the scores of bot
//! releases. This crate holds the parts that do not depend on any game and
//! where bias errors hide; see `README.md`. A game's positions, proposers and
//! measures live in the game's crates and use this one.
//!
//! It is a tool crate: it uses `serde` and `serde_json` and never ends up in
//! a bot.

pub mod calibrate;
pub mod draw;
pub mod labels;
pub mod page;
pub mod record;
pub mod rng;
pub mod split;
pub mod stats;
