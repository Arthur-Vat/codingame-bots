//! The check of the searches against a full enumeration.

use ice_and_fire_early::zones::Zones;
use ice_and_fire_engine::{Bits, State, HQ};

use super::search::{bound, central, from_words, ones, solve, weighed, Dfs, Key, CENTRAL};

/// `--check`: the pruned search and the full one agree on short horizons, on
/// each (seed, seat) start as `start` builds it. Asserts, and prints a line a
/// start and horizon.
pub fn check(starts: &[(u64, usize)], start: &dyn Fn(u64, usize) -> State) {
    for &(seed, seat) in starts {
        for t in [3, 4, 5] {
            let state = start(seed, seat);
            let (full, _) =
                solve(&state, seat, t, i64::MIN / 2, false, usize::MAX).expect("no cap");
            let cells = |k: &Key| i64::from(from_words(k.0).count());
            let most = full.iter().map(cells).max().unwrap_or(0);
            let optimal = |keys: &[Key]| {
                let mut keys: Vec<Key> =
                    keys.iter().filter(|k| cells(k) == most).copied().collect();
                keys.sort_unstable();
                keys
            };
            for target in [most, most - 1] {
                let (pruned, _) = solve(&state, seat, t, target, true, usize::MAX).expect("no cap");
                assert_eq!(
                    optimal(&full),
                    optimal(&pruned),
                    "seed {seed}, seat {seat}, {t} turns, target {target}"
                );
            }
            // The depth-first searches agree with the enumeration: no plan
            // beats the most cells, and the zone's best among the plans
            // within 0 and 1 cells of it is the enumeration's.
            let mut over = Dfs::new(seat, t, most + 1, None, 0, u64::MAX);
            over.search(state.clone(), 0);
            assert_eq!(over.best, 0, "seed {seed}, seat {seat}, {t} turns");
            let zone = Zones::of(&state).middle_chokes()
                | (state.map().valid & !Bits::cell(HQ[0]) & !Bits::cell(HQ[1]))
                    .iter()
                    .filter(|&c| c % 2 == 0)
                    .fold(Bits::EMPTY, |b, c| b | Bits::cell(c));
            for d in 0..2 {
                let floor = most - d;
                let expected = full
                    .iter()
                    .filter(|k| cells(k) >= floor)
                    .map(|k| i64::from((from_words(k.0) & zone).count()))
                    .max()
                    .unwrap_or(0);
                let mut dfs = Dfs::new(seat, t, floor, Some(ones(zone)), -1, u64::MAX);
                dfs.search(state.clone(), 0);
                assert_eq!(
                    dfs.best, expected,
                    "seed {seed}, seat {seat}, {t} turns, floor {floor}"
                );
            }
            // The central goals (E073) at the most cells, likewise.
            for top in CENTRAL {
                let w = central(&state, i64::from(top));
                let expected = full
                    .iter()
                    .filter(|k| cells(k) >= most)
                    .map(|k| weighed(&w, from_words(k.0)))
                    .max()
                    .unwrap_or(0);
                let mut dfs = Dfs::new(seat, t, most, Some(w), -1, u64::MAX);
                dfs.search(state.clone(), 0);
                assert_eq!(
                    dfs.best, expected,
                    "seed {seed}, seat {seat}, {t} turns, central {top}"
                );
            }
            // The bound never falls below what a plan reaches.
            assert!(bound(&state, seat, t) >= most, "seed {seed}, seat {seat}");
            println!(
                "check: seed {seed} seat {seat} {t} turns: {} end states, most cells {most}, {} optimal",
                full.len(),
                optimal(&full).len()
            );
        }
    }
}
