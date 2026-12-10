use super::*;
use crate::rng::stream;

fn cand(
    pid: &str,
    game: u64,
    split: Split,
    phase: &str,
    side: &str,
    reach: Option<bool>,
) -> Candidate {
    let strata = [("phase", phase), ("side", side)]
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    Candidate {
        pid: pid.to_string(),
        game,
        split,
        strata,
        reach,
    }
}

/// 3 phases x 2 sides, 20 positions each, 6 per game-id block.
fn pool() -> Vec<Candidate> {
    let mut v = Vec::new();
    let mut n = 0u64;
    for phase in ["a", "b", "c"] {
        for side in ["x", "y"] {
            for i in 0..20 {
                let split = if i % 3 == 0 {
                    Split::HeldOut
                } else {
                    Split::Tune
                };
                let reach = Some(i % 2 == 0);
                v.push(cand(&format!("p{n}"), n / 2, split, phase, side, reach));
                n += 1;
            }
        }
    }
    v
}

fn params(count: usize) -> Params {
    let mut p = Params::new(count);
    p.balanced_axes = vec!["phase".into(), "side".into()];
    p
}

#[test]
fn quotas_are_equal_and_remainders_spread() {
    let c = pool();
    let d = draw(&c, &params(20), &mut stream(1, "draw"));
    assert_eq!(d.chosen.len(), 20);
    assert_eq!(d.report.cells.len(), 6);
    let counts: Vec<usize> = d.report.cells.iter().map(|c| c.chosen).collect();
    assert_eq!(counts.iter().sum::<usize>(), 20);
    assert!(counts.iter().all(|&n| n == 3 || n == 4), "{counts:?}");
    assert_eq!(counts.iter().filter(|&&n| n == 4).count(), 2);
    assert_eq!(d.report.shortfall, 0);
}

#[test]
fn deterministic_for_a_seed_and_independent_of_input_order() {
    let c = pool();
    let a = draw(&c, &params(18), &mut stream(5, "draw"));
    let mut rev = c.clone();
    rev.reverse();
    let b = draw(&rev, &params(18), &mut stream(5, "draw"));
    assert_eq!(a, b);
    let other = draw(&c, &params(18), &mut stream(6, "draw"));
    assert_ne!(a.chosen, other.chosen);
}

#[test]
fn one_position_per_game_by_default() {
    let c = pool();
    let d = draw(&c, &params(30), &mut stream(2, "draw"));
    let game = |pid: &String| c.iter().find(|x| &x.pid == pid).unwrap().game;
    let games: std::collections::BTreeSet<u64> = d.chosen.iter().map(game).collect();
    assert_eq!(games.len(), d.chosen.len());
    let mut p = params(30);
    p.max_per_game = 2;
    let d2 = draw(&c, &p, &mut stream(2, "draw"));
    assert_eq!(d2.chosen.len(), 30);
}

#[test]
fn split_filter_keeps_one_side() {
    let c = pool();
    let mut p = params(12);
    p.split = Some(Split::HeldOut);
    let d = draw(&c, &p, &mut stream(3, "draw"));
    for pid in &d.chosen {
        assert_eq!(
            c.iter().find(|x| &x.pid == pid).unwrap().split,
            Split::HeldOut
        );
    }
}

#[test]
fn ratio_applies_within_each_cell() {
    let c = pool();
    let mut p = params(36);
    p.ratio = Some((2, 1));
    let d = draw(&c, &p, &mut stream(4, "draw"));
    for cell in &d.report.cells {
        assert_eq!(cell.quota, 6);
        assert_eq!((cell.chosen_miss, cell.chosen_reach), (4, 2), "{cell:?}");
    }
}

#[test]
fn shortfalls_are_reported() {
    let c = vec![
        cand("a", 1, Split::Tune, "a", "x", None),
        cand("b", 1, Split::Tune, "a", "x", None),
        cand("c", 2, Split::Tune, "b", "x", None),
    ];
    let d = draw(&c, &params(6), &mut stream(1, "draw"));
    // One position per game: cell (a, x) gives 1 of its quota 3, cell (b, x) 1 of 3.
    assert_eq!(d.chosen.len(), 2);
    assert_eq!(d.report.shortfall, 4);
    assert!(d
        .report
        .cells
        .iter()
        .all(|c| c.shortfall == c.quota - c.chosen));
}

#[test]
fn repeats_are_later_distinct_and_half_each_kind() {
    let chosen: Vec<String> = (0..20).map(|i| format!("p{i}")).collect();
    let r = repeats(&chosen, 6, &mut stream(1, "repeats"));
    assert_eq!(r.len(), 6);
    assert_eq!(
        r.iter().filter(|x| x.kind == RepeatKind::Mirrored).count(),
        3
    );
    let ofs: std::collections::BTreeSet<&String> = r.iter().map(|x| &x.of).collect();
    assert_eq!(ofs.len(), 6);
    for x in &r {
        let at = chosen.iter().position(|p| p == &x.of).unwrap();
        assert!(x.after > at && x.after < chosen.len(), "{x:?}");
    }
    assert!(r.windows(2).all(|w| w[0].after <= w[1].after));
    assert_eq!(r, repeats(&chosen, 6, &mut stream(1, "repeats")));
    assert!(repeats(&chosen[..1], 3, &mut stream(1, "repeats")).is_empty());
}

/// `cells` cells (axis "phase" = c0..), each with plenty of candidates of both kinds.
fn cells_pool(cells: usize) -> Vec<Candidate> {
    let mut v = Vec::new();
    for c in 0..cells {
        for i in 0..10 {
            v.push(cand(
                &format!("c{c}-{i}"),
                (c * 100 + i) as u64,
                Split::Tune,
                &format!("c{c}"),
                "x",
                Some(i % 2 == 0),
            ));
        }
    }
    v
}

fn ratio_params(count: usize) -> Params {
    let mut p = Params::new(count);
    p.balanced_axes = vec!["phase".into()];
    p.ratio = Some((2, 1));
    p
}

#[test]
fn ratio_holds_in_total_for_small_cells() {
    let c = cells_pool(8);
    for (count, miss, reach) in [(8, 5, 3), (16, 11, 5), (24, 16, 8)] {
        let d = draw(&c, &ratio_params(count), &mut stream(9, "draw"));
        assert_eq!(d.chosen.len(), count);
        assert_eq!(
            (d.report.total_miss, d.report.total_reach),
            (miss, reach),
            "{count}"
        );
        assert!(d.report.cells.iter().all(|x| x.fallback == 0));
        assert_eq!(
            d.report.cells.iter().map(|x| x.miss_quota).sum::<usize>(),
            miss
        );
        assert_eq!(
            d.report.cells.iter().map(|x| x.chosen_miss).sum::<usize>(),
            miss
        );
    }
}

#[test]
fn a_cell_without_misses_falls_back_and_says_so() {
    let mut c = cells_pool(2);
    c.retain(|x| !(x.pid.starts_with("c0-") && x.reach == Some(false)));
    let d = draw(&c, &ratio_params(6), &mut stream(1, "draw"));
    assert_eq!(d.chosen.len(), 6);
    let c0 = d.report.cells.iter().find(|x| x.key == ["c0"]).unwrap();
    assert!(c0.fallback > 0 && c0.chosen_miss == 0, "{c0:?}");
    assert_eq!(c0.chosen, 3);
}

#[test]
fn totals_are_reported_without_a_ratio() {
    let c = cells_pool(4);
    let mut p = Params::new(8);
    p.balanced_axes = vec!["phase".into()];
    let d = draw(&c, &p, &mut stream(1, "draw"));
    assert_eq!(d.report.total_miss + d.report.total_reach, 8);
    assert!(d.report.total_miss > 0 && d.report.total_reach > 0);
}
