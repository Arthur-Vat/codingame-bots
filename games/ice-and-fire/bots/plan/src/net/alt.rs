//! Scratch (E227): the networks that a study compares, the bot's first.

/// The packed weights of both networks, and the pairs of each.
pub const ALL: [(&str, usize, usize); 6] = [
    (super::weights::WEIGHTS, 96, 56),
    (super::alt1::WEIGHTS, 96, 56),
    (super::alt2::WEIGHTS, 96, 56),
    (super::alt3::WEIGHTS, 96, 56),
    (super::alt4::WEIGHTS, 96, 56),
    (super::alt5::WEIGHTS, 96, 56),
];
