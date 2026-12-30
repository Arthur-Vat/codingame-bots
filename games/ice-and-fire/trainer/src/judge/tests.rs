use super::*;
use crate::net::Kind;
use crate::samples;
use cg_core::rng::Rng;

/// Games whose results follow the log odds `slope` times those given.
fn games(slope: f64) -> Tally {
    let mut rng = Rng::new(3);
    let mut tally = Tally::default();
    for _ in 0..200_000 {
        let odds = 6.0 * rng.unit() - 3.0;
        let won = rng.unit() < chance(slope * odds);
        tally.add(odds as f32, won, odds as f32);
    }
    tally
}

#[test]
fn exact_chances_lose_their_entropy() {
    let quality = games(1.0).quality();
    assert!(
        (quality.loss - quality.entropy).abs() < 0.004,
        "{quality:?}"
    );
    assert!((quality.slope - 1.0).abs() < 0.02, "{quality:?}");
    assert!(quality.off < 0.006, "{quality:?}");
    assert!((quality.search - 1.0).abs() < 1e-6, "{quality:?}");
}

#[test]
fn chances_that_are_too_sure_lose_more_than_their_entropy() {
    let quality = games(0.5).quality();
    assert!(quality.loss > quality.entropy + 0.05, "{quality:?}");
    assert!((quality.slope - 0.5).abs() < 0.02, "{quality:?}");
    assert!(quality.fitted < quality.loss - 0.01, "{quality:?}");
    assert!(quality.off > 0.05, "{quality:?}");
}

#[test]
fn the_threads_share_the_positions() {
    let records = samples::records(500, 5);
    let net = Weights::random(64, 2, Kind::default());
    let judged = |threads| {
        let mut judged = Judged::default();
        judged.read(&net, &records, threads);
        judged
    };
    let (one, three) = (judged(1), judged(3));
    assert_eq!(one.seen, three.seen);
    assert_eq!(one.units, three.units);
    let [one, three] = [one, three].map(|judged| judged.whole().quality());
    assert!((one.loss - three.loss).abs() < 1e-9);
    assert_eq!(one.games, three.games);
}

#[test]
fn a_turn_has_its_phase() {
    assert_eq!(
        [1, 6, 7, 12, 13, 20, 21, 100].map(phase),
        [0, 0, 1, 1, 2, 2, 3, 3]
    );
}

#[test]
fn close_positions_are_of_one_start_turn_and_side() {
    let mut records = samples::records(4, 1);
    for (record, (start, result)) in records.iter_mut().zip([(1, 1), (1, -1), (2, -1), (1, -1)]) {
        (record.start, record.result, record.turn, record.flags) = (start, result, 9, 0);
    }
    let mut judged = Judged::default();
    judged.add(&records, &[1.0, 0.0, 5.0, 1.0]);
    assert_eq!(judged.duels, [1.5, 2.0]);
}
