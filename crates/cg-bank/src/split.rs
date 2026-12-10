//! The held-out split of games.
//!
//! The held-out third is never used to tune rules or thresholds: it only
//! measures them. A game belongs to one side for good, whatever else changes,
//! because the side depends only on the salt and the game's number.

use crate::record::fnv64;
use serde::{Deserialize, Serialize};

/// The side of the split a game falls on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Split {
    /// Used to design and tune rules and thresholds.
    Tune,
    /// Never used to tune; only to measure.
    HeldOut,
}

/// True when the game is in the held-out third:
/// `fnv64(salt bytes ++ game in decimal) % 3 == 0`.
pub fn held_out(salt: &str, game: u64) -> bool {
    let mut bytes = salt.as_bytes().to_vec();
    bytes.extend_from_slice(game.to_string().as_bytes());
    fnv64(&bytes).is_multiple_of(3)
}

/// The side of `game` for `salt`.
pub fn split_of(salt: &str, game: u64) -> Split {
    if held_out(salt, game) {
        Split::HeldOut
    } else {
        Split::Tune
    }
}

#[cfg(test)]
mod tests;
