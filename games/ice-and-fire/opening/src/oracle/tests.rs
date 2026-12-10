//! Results pinned on fixed starts, with the values of the oracle example before
//! it became a library module.

use std::collections::HashMap;

use ice_and_fire_engine::{League, State};
use ice_and_fire_referee::map::generate;
use ice_and_fire_referee::League as RefereeLeague;

use super::goals::{play, reached, replay, zones_of, Goal};
use super::search::{bound, central, from_words, ones, solve, turns, weighed, Dfs, CENTRAL};
use super::text::{parse_plan, plan_text, plans_line};
use super::{check, Best};

const RED: (u64, usize) = (47_148_945_361_482_990, 0);
const BLUE: (u64, usize) = (207_437_258_839_337_540, 1);

fn start(seed: u64, seat: usize) -> State {
    let map = generate(seed, RefereeLeague::Bronze);
    let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
    if seat == 1 {
        state.play_turn(&[]);
    }
    state
}

/// The most cells in `t` turns by the depth-first search: one more than the
/// best plan found, until none exists.
fn most_cells(state: &State, seat: usize, t: u32, limit: u64) -> (i64, bool) {
    let mut most = 0;
    loop {
        let mut dfs = Dfs::new(seat, t, most + 1, None, 0, limit);
        dfs.search(state.clone(), 0);
        if dfs.aborted {
            return (most, false);
        }
        match dfs.plan {
            Some(plan) => most = i64::from(replay(state, &plan).active(seat).count()),
            None => return (most, true),
        }
    }
}

#[test]
fn the_most_cells_are_proven_on_fixed_starts() {
    for ((seed, seat), t, cells) in [(RED, 4, 10), (BLUE, 4, 11)] {
        let state = start(seed, seat);
        assert_eq!(most_cells(&state, seat, t, 5_000), (cells, true), "{seed}");
        assert!(bound(&state, seat, t) >= cells);
    }
}

#[test]
fn a_small_limit_stops_the_search_unproven() {
    let (seed, seat) = BLUE;
    let state = start(seed, seat);
    let mut dfs = Dfs::new(seat, 5, 1, None, 0, 3);
    dfs.search(state, 0);
    assert!(dfs.aborted);
}

#[test]
fn the_end_territories_are_counted_as_before() {
    for ((seed, seat), cells, territories, states) in [(RED, 10, 480, 821), (BLUE, 11, 1645, 2915)]
    {
        let state = start(seed, seat);
        let (finals, peak) = solve(&state, seat, 4, cells, true, 20_000).expect("under the cap");
        let mut held: HashMap<[u64; 3], ()> = HashMap::new();
        let mut count = 0;
        for k in &finals {
            if i64::from(from_words(k.0).count()) == cells {
                count += 1;
                held.insert(k.0, ());
            }
        }
        assert_eq!((held.len(), count, peak), (territories, states, states));
    }
    // A cap below a layer gives up.
    let (seed, seat) = RED;
    assert!(solve(&start(seed, seat), seat, 4, 10, true, 100).is_none());
}

#[test]
fn the_central_goals_have_their_old_values() {
    let (seed, seat) = RED;
    let state = start(seed, seat);
    for (top, expected) in [(5, 0), (7, 3), (9, 13)] {
        let w = central(&state, top);
        let mut dfs = Dfs::new(seat, 4, 10, Some(w), -1, 20_000);
        dfs.search(state.clone(), 0);
        assert!(!dfs.aborted);
        assert_eq!(dfs.best, expected, "central {top}");
        let plan = dfs.plan.expect("a plan");
        assert_eq!(weighed(&w, replay(&state, &plan).owned(seat)), expected);
    }
    assert_eq!(CENTRAL, [5, 7, 9]);
}

#[test]
fn a_zone_search_matches_the_plan_it_finds() {
    let (seed, seat) = BLUE;
    let state = start(seed, seat);
    let (chokes, band) = zones_of(&state, seat);
    let mut dfs = Dfs::new(seat, 4, 11, Some(ones(band)), -1, 20_000);
    dfs.search(state.clone(), 0);
    let plan = dfs.plan.expect("a plan");
    let r = reached(&replay(&state, &plan), seat, chokes, band);
    assert_eq!((r.cells, r.middle), (11, dfs.best));
    assert!(Goal::Middle.of(&r) == dfs.best);
}

#[test]
fn the_turns_of_a_start_are_all_distinct_commands() {
    let (seed, seat) = RED;
    let state = start(seed, seat);
    let mut all = Vec::new();
    turns(&state, seat, false, &mut |_, commands| {
        all.push(commands.to_vec())
    });
    let mut sorted: Vec<String> = all
        .iter()
        .map(|c| plan_text(std::slice::from_ref(c)))
        .collect();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), all.len());
    assert!(!all.is_empty());
}

#[test]
fn plans_survive_their_text_and_replay() {
    let (seed, seat) = RED;
    let state = start(seed, seat);
    let mut dfs = Dfs::new(seat, 4, 10, None, 0, 20_000);
    dfs.search(state.clone(), 0);
    let plan = dfs.plan.expect("a plan of 10 cells");
    let text = plan_text(&plan);
    assert_eq!(parse_plan(&text), Some(plan.clone()));
    assert_eq!(replay(&state, &plan).active(seat).count(), 10);
    let best = Best {
        goal: Goal::Cells,
        margin: 0,
        value: 10,
        cells: 10,
        proven: true,
        plan,
    };
    assert_eq!(
        plans_line(seed, seat, 4, &best),
        format!("{seed}\t{seat}\t4\tcells\t0\t10\t10\ttrue\t{text}\n")
    );
    assert_eq!(Goal::parse("central7"), Some(Goal::Central(7)));
    assert_eq!(Goal::parse("nothing"), None);
}

#[test]
fn an_opening_played_for_turns_keeps_its_states_and_plan() {
    let (seed, seat) = RED;
    let state = start(seed, seat);
    let (states, plan) = play(&state, 3, |s| {
        let mut first = Vec::new();
        turns(s, seat, false, &mut |_, commands| {
            if first.is_empty() {
                first = commands.to_vec();
            }
        });
        first
    });
    assert_eq!(states.len(), 4);
    assert_eq!(plan.len(), 3);
}

/// The old `--check` on a short horizon: the pruned searches agree with the
/// full enumeration (three, four and five turns of one start).
#[test]
fn the_check_agrees_on_a_short_horizon() {
    check(&[RED], &start);
}
