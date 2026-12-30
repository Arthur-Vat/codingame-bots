//! Scratch (E227): the networks that a study compares, the bot's first.

/// The packed weights of both networks.
pub const ALL: [&str; 3] = [
    super::weights::WEIGHTS,
    super::alt1::WEIGHTS,
    super::alt2::WEIGHTS,
];
