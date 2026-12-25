//! Fits the small networks that the plan bot reads (its `net` module), on
//! positions of its own games: `games/ice-and-fire/guides/training.md` has
//! the steps, from the playouts to the bot's weights.
//!
//! The bot's analysis mode `playouts` writes [`record::Record`]s; [`inputs`]
//! turns one into what the network reads; [`net`] is the network and its
//! gradient; [`fit`] trains one; [`pack`] writes the weights of one or more
//! as the bot's module `net/weights.rs`.
//!
//! A position sets about 300 of the 7,344 cells of the network's bitboards:
//! everything here works on those alone, which is why a training takes
//! minutes and not hours.

pub mod fit;
pub mod inputs;
pub mod net;
#[allow(dead_code, unused_imports, unused_macros)]
pub mod old;
pub mod pack;
pub mod record;

#[cfg(test)]
mod samples;

/// A set of cells, as `ice_and_fire_engine::Bits::words` gives it: 144 bits
/// in three words of four rows each.
pub type Board = [u64; 3];
