//! Named, recorded random streams from one master seed.
//!
//! `cg_core::rng::Rng` keeps its SplitMix64 private, so this crate has a small
//! one of its own. A stream is seeded with `master XOR fnv64(name)`: the master
//! seed goes in the header's `seeds`, and a stage that needs several
//! independent draws gives each a name, so that adding a draw never moves the
//! others.

use crate::record::fnv64;

/// SplitMix64.
#[derive(Clone, Debug)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in `0..n` (`n > 0`), without modulo bias to speak of.
    pub fn below(&mut self, n: u64) -> u64 {
        assert!(n > 0, "below(0)");
        ((u128::from(self.next_u64()) * u128::from(n)) >> 64) as u64
    }

    /// A number in `[0, 1)`.
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// The stream called `name` of the master seed.
pub fn stream(master: u64, name: &str) -> SplitMix64 {
    SplitMix64::new(master ^ fnv64(name.as_bytes()))
}

/// Fisher-Yates, seeded by the stream.
pub fn shuffle<T>(items: &mut [T], rng: &mut SplitMix64) {
    for i in (1..items.len()).rev() {
        let j = rng.below(i as u64 + 1) as usize;
        items.swap(i, j);
    }
}

#[cfg(test)]
mod tests;
