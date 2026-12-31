//! Scratch (E227): the corrections that a study compares, the bot's first.

use super::{alt1, alt2, alt3, weights};

/// The packed weights, the rows' scales and the second units that they hold.
pub const ALL: [(&str, &[f32], usize); 4] = [
    (weights::WEIGHTS, &weights::SCALES, weights::HEAD),
    (alt1::WEIGHTS, &alt1::SCALES, alt1::HEAD),
    (alt2::WEIGHTS, &alt2::SCALES, alt2::HEAD),
    (alt3::WEIGHTS, &alt3::SCALES, alt3::HEAD),
];
