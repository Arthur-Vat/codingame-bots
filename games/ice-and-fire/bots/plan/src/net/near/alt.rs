//! Scratch (E227): the corrections that a study compares, the bot's first.

use super::weights;

/// The packed weights, the rows' scales and the second units that they hold.
pub const ALL: [(&str, &[f32], usize); 1] = [(weights::WEIGHTS, &weights::SCALES, weights::HEAD)];
