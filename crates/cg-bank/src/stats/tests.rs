use super::*;
use crate::rng::stream;

fn near(a: f64, b: f64, eps: f64) {
    assert!((a - b).abs() < eps, "{a} vs {b}");
}

#[test]
fn wilson_known_values() {
    let (lo, hi) = wilson(17, 20, Z95);
    near(lo, 0.640, 0.001);
    near(hi, 0.948, 0.001);
    let (lo, hi) = wilson(16, 20, Z95);
    near(lo, 0.584, 0.001);
    near(hi, 0.919, 0.001);
    assert_eq!(wilson(0, 0, Z95), (0.0, 1.0));
    let (lo, hi) = wilson(20, 20, Z95);
    assert!(hi <= 1.0 && lo > 0.8);
}

fn pairs(table: &[(&str, &str, usize)]) -> Vec<(String, String)> {
    table
        .iter()
        .flat_map(|&(a, b, n)| std::iter::repeat_n((a.to_string(), b.to_string()), n))
        .collect()
}

#[test]
fn kappa_textbook_table() {
    // 50 items: yes/yes 20, yes/no 5, no/yes 10, no/no 15: kappa = 0.4.
    let p = pairs(&[
        ("y", "y", 20),
        ("y", "n", 5),
        ("n", "y", 10),
        ("n", "n", 15),
    ]);
    near(cohen_kappa(&p), 0.4, 1e-12);
}

#[test]
fn kappa_edges() {
    near(
        cohen_kappa(&pairs(&[("a", "a", 5), ("b", "b", 5)])),
        1.0,
        1e-12,
    );
    near(cohen_kappa(&pairs(&[("a", "a", 5)])), 1.0, 1e-12);
    near(
        cohen_kappa(&pairs(&[("a", "b", 5), ("b", "a", 5)])),
        -1.0,
        1e-12,
    );
    assert_eq!(cohen_kappa(&[]), 0.0);
}

#[test]
fn bootstrap_resamples_games_and_is_seeded() {
    // Two games with very different means: the interval must be wide, which a
    // resampling of single values would not show.
    let mut v = Vec::new();
    for _ in 0..50 {
        v.push((1u64, 1.0));
        v.push((2u64, 0.0));
    }
    let (lo, hi) = bootstrap_mean_by_group(&v, 1000, &mut stream(1, "b"));
    assert_eq!((lo, hi), (0.0, 1.0));
    assert_eq!(
        (lo, hi),
        bootstrap_mean_by_group(&v, 1000, &mut stream(1, "b"))
    );
    let flat: Vec<(u64, f64)> = (0..100).map(|g| (g, 0.5)).collect();
    assert_eq!(
        bootstrap_mean_by_group(&flat, 200, &mut stream(1, "b")),
        (0.5, 0.5)
    );
    assert!(bootstrap_mean_by_group(&[], 10, &mut stream(1, "b"))
        .0
        .is_nan());
}

#[test]
fn bootstrap_interval_contains_the_mean() {
    let v: Vec<(u64, f64)> = (0..200).map(|g| (g, (g % 4) as f64)).collect();
    let (lo, hi) = bootstrap_mean_by_group(&v, 500, &mut stream(2, "b"));
    assert!(lo < 1.5 && 1.5 < hi && hi - lo < 0.5, "{lo} {hi}");
}

#[test]
fn rates_count_and_share() {
    let r = rates(["a", "b", "a", "a"]);
    assert_eq!(r["a"].0, 3);
    near(r["a"].1, 0.75, 1e-12);
    assert_eq!(r["b"].0, 1);
    assert!(rates(Vec::<String>::new()).is_empty());
}
