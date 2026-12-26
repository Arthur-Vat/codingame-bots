//! Think time and iterations.
//!
//! A bot thinks [`THINK_MS`] a turn against a human, but a takeback needs it to
//! replay exactly, so it plays a fixed number of iterations. The rate
//! (iterations per millisecond) converts one to the other; measuring it is the
//! caller's job.

/// How long a bot thinks at each turn against a human, in milliseconds. Bots
/// playing each other take their own time, as on CodinGame. Nobody chooses it.
pub const THINK_MS: u64 = 100;

/// The iterations of a turn at `rate` iterations per millisecond.
pub fn iterations(rate: f64) -> u64 {
    ((THINK_MS as f64 * rate).round() as u64).max(1)
}

/// The median of `samples`; 0 when there are none.
pub fn median(samples: &mut [f64]) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    samples.sort_by(f64::total_cmp);
    let middle = samples.len() / 2;
    if samples.len() % 2 == 1 {
        samples[middle]
    } else {
        (samples[middle - 1] + samples[middle]) / 2.0
    }
}
