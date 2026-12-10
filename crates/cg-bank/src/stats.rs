//! Small statistics for calibration and scoring.

use crate::rng::SplitMix64;
use std::collections::BTreeMap;

/// z of a 95 % interval.
pub const Z95: f64 = 1.96;

/// Wilson score interval of `k` successes in `n` trials. `n == 0` gives
/// `(0, 1)`.
pub fn wilson(k: usize, n: usize, z: f64) -> (f64, f64) {
    if n == 0 {
        return (0.0, 1.0);
    }
    let n = n as f64;
    let p = k as f64 / n;
    let z2 = z * z;
    let denom = 1.0 + z2 / n;
    let centre = (p + z2 / (2.0 * n)) / denom;
    let half = z * (p * (1.0 - p) / n + z2 / (4.0 * n * n)).sqrt() / denom;
    ((centre - half).max(0.0), (centre + half).min(1.0))
}

/// Cohen's kappa of two raters' labels, one `(first, second)` pair per item.
/// No pairs: 0. When chance agreement is 1 (both always give one label):
/// 1 if they agree, else 0.
pub fn cohen_kappa(pairs: &[(String, String)]) -> f64 {
    let n = pairs.len() as f64;
    if pairs.is_empty() {
        return 0.0;
    }
    let mut a: BTreeMap<&str, f64> = BTreeMap::new();
    let mut b: BTreeMap<&str, f64> = BTreeMap::new();
    let mut agree = 0.0;
    for (x, y) in pairs {
        *a.entry(x).or_default() += 1.0;
        *b.entry(y).or_default() += 1.0;
        if x == y {
            agree += 1.0;
        }
    }
    let po = agree / n;
    let pe: f64 = a
        .iter()
        .map(|(k, &ca)| ca / n * b.get(k).copied().unwrap_or(0.0) / n)
        .sum();
    if (1.0 - pe).abs() < 1e-12 {
        return if (po - 1.0).abs() < 1e-12 { 1.0 } else { 0.0 };
    }
    (po - pe) / (1.0 - pe)
}

/// The 95 % percentile interval of the mean of `values`, resampling whole
/// groups (games) with replacement `reps` times: positions of one game are
/// not independent. Each replicate's mean is over all values of the groups
/// drawn. No values: `(NaN, NaN)`.
pub fn bootstrap_mean_by_group(
    values: &[(u64, f64)],
    reps: usize,
    rng: &mut SplitMix64,
) -> (f64, f64) {
    let mut groups: BTreeMap<u64, (f64, f64)> = BTreeMap::new();
    for &(g, v) in values {
        let e = groups.entry(g).or_default();
        e.0 += v;
        e.1 += 1.0;
    }
    if groups.is_empty() || reps == 0 {
        return (f64::NAN, f64::NAN);
    }
    let groups: Vec<(f64, f64)> = groups.into_values().collect();
    let mut means: Vec<f64> = (0..reps)
        .map(|_| {
            let (mut sum, mut count) = (0.0, 0.0);
            for _ in 0..groups.len() {
                let (s, c) = groups[rng.below(groups.len() as u64) as usize];
                sum += s;
                count += c;
            }
            sum / count
        })
        .collect();
    means.sort_by(|a, b| a.total_cmp(b));
    let at = |q: f64| means[((q * (reps - 1) as f64).round() as usize).min(reps - 1)];
    (at(0.025), at(0.975))
}

/// For each distinct item: how many times it occurs and its share of all
/// items (for example the picks of each source).
pub fn rates<S: AsRef<str>>(items: impl IntoIterator<Item = S>) -> BTreeMap<String, (usize, f64)> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut total = 0usize;
    for item in items {
        *counts.entry(item.as_ref().to_string()).or_default() += 1;
        total += 1;
    }
    counts
        .into_iter()
        .map(|(k, n)| (k, (n, n as f64 / total as f64)))
        .collect()
}

#[cfg(test)]
mod tests;
