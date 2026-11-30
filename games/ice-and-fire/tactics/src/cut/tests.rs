use ice_and_fire_engine::{League, Outcome, State, CELLS, SIZE};

use super::*;
use crate::test_util::{heavy, random_positions, ready_to_win, unit_value, won_state, Position};

fn train(level: u8, x: u8, y: u8) -> Command {
    Command::Train { level, x, y }
}

/// Red holds (0, 0) and (1, 0). Blue's territory is a snake from its HQ along
/// the bottom row and up column 2 to (2, 0), next to red, and from there a
/// dead end east: a mine at (3, 0), a level 1 unit at (4, 0) and a level 2
/// unit at (5, 0). The cell (2, 0) is the only one joining the dead end to
/// blue's HQ: taking it cuts off four cells, two units and a mine.
fn dead_end() -> State {
    let column = "##X#########";
    Position {
        rows: [
            "OOXXXX######",
            column,
            column,
            column,
            column,
            column,
            column,
            column,
            column,
            column,
            column,
            "##XXXXXXXXXX",
        ],
        gold: [50, 20],
        buildings: &[(1, 1, 3, 0)],
        units: &[(1, 1, 1, 4, 0), (1, 2, 2, 5, 0)],
    }
    .state()
}

fn apply_all(state: &State, commands: &[Command]) -> State {
    let mut after = state.clone();
    for (index, &command) in commands.iter().enumerate() {
        assert!(after.apply(command), "command {index} {command:?} refused");
    }
    after
}

/// The fields of a cut, measured again from the states.
fn measure(before: &State, commands: &[Command]) -> Cut {
    let me = before.to_act();
    let opp = 1 - me;
    let after = apply_all(before, commands);
    let buildings =
        |state: &State| i64::from(((state.mines() | state.towers()) & state.active(opp)).count());
    let cost: i64 = commands
        .iter()
        .map(|command| match command {
            Command::Train { level, .. } => 10 * i64::from(*level),
            other => panic!("not a training: {other:?}"),
        })
        .sum();
    let cells = i64::from(before.active(opp).count()) - i64::from(after.active(opp).count());
    let units = unit_value(before, opp) - unit_value(&after, opp);
    let buildings = buildings(before) - buildings(&after);
    let income = after.income(me) - before.income(me);
    let score = if after.outcome() == Some(Outcome::Win(me)) {
        i64::MAX / 2
    } else {
        3 * cells + units + 10 * buildings + 2 * income - cost
    };
    Cut {
        commands: commands.to_vec(),
        cost,
        cells,
        units,
        buildings,
        income,
        score,
    }
}

#[test]
fn the_cut_that_disconnects_a_region_with_units_comes_first() {
    let state = dead_end();
    let found = cuts(&state, 4, 50, 8);
    assert!(!found.is_empty());
    assert_eq!(
        found[0],
        Cut {
            commands: vec![train(1, 2, 0)],
            cost: 10,
            cells: 4,
            units: 30,
            buildings: 1,
            income: 0,
            score: 3 * 4 + 30 + 10 - 10,
        }
    );
    // The scores are in decreasing order, and the fields are what the
    // commands do.
    for pair in found.windows(2) {
        assert!(pair[0].score >= pair[1].score);
    }
    for cut in &found {
        assert_eq!(*cut, measure(&state, &cut.commands));
    }
}

#[test]
fn the_budget_the_limit_and_the_length_bound_the_cuts() {
    let state = dead_end();
    assert!(cuts(&state, 4, 9, 8).is_empty(), "no gold for a training");
    assert!(cuts(&state, 4, 0, 8).is_empty());
    assert!(cuts(&state, 4, -10, 8).is_empty());
    assert!(cuts(&state, 0, 50, 8).is_empty());
    assert!(cuts(&state, 4, 50, 0).is_empty());
    assert_eq!(cuts(&state, 4, 50, 1).len(), 1);
    let one = cuts(&state, 1, 50, 8);
    assert!(one.iter().all(|cut| cut.commands.len() == 1));
    assert_eq!(one.len(), 1, "only (2, 0) is next to red's territory");
    let long = cuts(&state, 4, 50, 100);
    assert!(long.iter().any(|cut| cut.commands.len() > 1));
    assert!(long.iter().all(|cut| cut.cost <= 50));
    let cheap = cuts(&state, 4, 20, 100);
    assert!(cheap.iter().all(|cut| cut.cost <= 20));
}

#[test]
fn the_same_set_of_cells_is_kept_once() {
    let state = dead_end();
    let found = cuts(&state, 4, 50, 1000);
    let mut sets: Vec<Vec<usize>> = found
        .iter()
        .map(|cut| {
            let mut cells: Vec<usize> = cut
                .commands
                .iter()
                .map(|command| match *command {
                    Command::Train { x, y, .. } => usize::from(y) * SIZE + usize::from(x),
                    other => panic!("not a training: {other:?}"),
                })
                .collect();
            cells.sort_unstable();
            cells
        })
        .collect();
    let all = sets.len();
    sets.sort();
    sets.dedup();
    assert_eq!(sets.len(), all);
}

#[test]
fn taking_the_hq_scores_highest() {
    let state = ready_to_win();
    let found = cuts(&state, 2, 25, 8);
    assert_eq!(found[0].score, i64::MAX / 2);
    assert_eq!(found[0].commands, vec![train(1, 11, 10), train(1, 11, 11)]);
    assert_eq!(found[0].cost, 20);
    assert_eq!(found[0].cells, 1);
    // Taking the cell next to the HQ alone removes nothing.
    assert_eq!(found.len(), 1);
}

#[test]
fn a_finished_game_has_no_cuts() {
    assert!(cuts(&won_state(), 4, 100, 8).is_empty());
}

#[test]
fn nothing_to_cut_gives_nothing() {
    let state = State::new(&[false; CELLS], &[], League::Bronze);
    assert!(cuts(&state, 4, 20, 8).is_empty());
}

#[test]
fn the_search_stops_at_the_node_limit() {
    // Red holds the top half, blue the bottom half, and red has gold for
    // anything: the search tree is far larger than the limit, so the search
    // must stop at it, return, and give deterministic cuts that apply.
    let state = heavy(100_000);
    let (found, nodes) = search(&state, 10, 100_000, 8, CutOptions::default());
    assert_eq!(nodes, MAX_NODES, "the limit ends the search");
    assert_eq!(found.len(), 8);
    for cut in &found {
        apply_all(&state, &cut.commands);
    }
    assert_eq!(found, cuts(&state, 10, 100_000, 8));
    // A short search does not reach the limit.
    let (short, nodes) = search(&state, 2, 100_000, 8, CutOptions::default());
    assert!(nodes < MAX_NODES, "{nodes}");
    assert_eq!(short.len(), 8);
}

#[test]
fn a_duplicate_set_keeps_the_cheaper_chain() {
    // Two orders of the same cells are one cut: the heavy position has many
    // of them, and none repeats.
    let state = heavy(100_000);
    let found = cuts(&state, 4, 100_000, 100_000);
    let mut sets: Vec<Vec<(u8, u8)>> = found
        .iter()
        .map(|cut| {
            let mut cells: Vec<(u8, u8)> = cut
                .commands
                .iter()
                .map(|command| match *command {
                    Command::Train { x, y, .. } => (x, y),
                    other => panic!("not a training: {other:?}"),
                })
                .collect();
            cells.sort_unstable();
            cells
        })
        .collect();
    let all = sets.len();
    sets.sort();
    sets.dedup();
    assert_eq!(sets.len(), all);
}

const SEEDS: u64 = if cfg!(debug_assertions) { 60 } else { 200 };

const PLIES: [u32; 5] = [0, 4, 10, 20, 40];

const LEAGUES: [League; 4] = [League::Wood3, League::Wood2, League::Wood1, League::Bronze];

#[test]
fn every_cut_of_a_random_position_applies_and_matches_its_measure() {
    let mut total = 0;
    for seed in 0..SEEDS {
        let league = LEAGUES[(seed % 4) as usize];
        for state in random_positions(seed, league, &PLIES) {
            let gold = state.gold(state.to_act());
            let found = cuts(&state, 3, gold, 8);
            assert_eq!(
                found,
                cuts(&state, 3, gold, 8),
                "seed {seed}: deterministic"
            );
            assert!(found.len() <= 8);
            for pair in found.windows(2) {
                assert!(pair[0].score >= pair[1].score, "seed {seed}");
                if pair[0].score == pair[1].score {
                    assert!(pair[0].cost <= pair[1].cost, "seed {seed}");
                }
            }
            for cut in &found {
                total += 1;
                assert!(cut.cost <= gold, "seed {seed}");
                assert!(!cut.commands.is_empty() && cut.commands.len() <= 3);
                assert!(cut.cells > 0 || cut.units > 0, "seed {seed}");
                assert_eq!(*cut, measure(&state, &cut.commands), "seed {seed}");
            }
        }
    }
    assert!(total > 100, "{total} cuts");
}

#[test]
fn the_cuts_of_late_positions_apply() {
    for seed in 0..20 {
        for state in random_positions(seed, League::Bronze, &[60, 80, 99]) {
            let gold = state.gold(state.to_act());
            for cut in &cuts(&state, 4, gold, 8) {
                apply_all(&state, &cut.commands);
            }
        }
    }
}

const OWN: CutOptions = CutOptions {
    rank_by_damage: false,
    through_own: true,
};

const DAMAGE: CutOptions = CutOptions {
    rank_by_damage: true,
    through_own: false,
};

/// Red holds (0, 0) and (1, 0), and (3, 0), which is cut off from its HQ by
/// blue's (2, 0). Blue's (4, 0) joins a dead end to the east (a mine, two
/// units) to its HQ through column 4. Training on (2, 0) joins (3, 0) to red,
/// and (4, 0) is next to it only: a chain to (4, 0) passes through the cell
/// the training reconnected.
fn through_own_cell() -> State {
    let column = "##X#X#######";
    Position {
        rows: [
            "OOXoXXXXXX##",
            column,
            column,
            column,
            column,
            column,
            column,
            column,
            column,
            column,
            column,
            "##XXXXXXXXXX",
        ],
        gold: [50, 20],
        buildings: &[(1, 1, 5, 0)],
        units: &[(1, 1, 2, 6, 0), (1, 2, 1, 7, 0)],
    }
    .state()
}

fn reaches(found: &[Cut], x: u8, y: u8) -> bool {
    found.iter().any(|cut| {
        cut.commands.iter().any(
            |command| matches!(*command, Command::Train { x: cx, y: cy, .. } if (cx, cy) == (x, y)),
        )
    })
}

#[test]
fn a_chain_passes_through_the_attackers_reconnected_cell_only_with_the_option() {
    let state = through_own_cell();
    let plain = cuts(&state, 3, 50, 1000);
    assert!(!reaches(&plain, 4, 0));
    let found = cuts_with(&state, 3, 50, 1000, OWN);
    assert!(reaches(&found, 4, 0));
    let cut = found
        .iter()
        .find(|cut| cut.commands == vec![train(1, 2, 0), train(1, 4, 0)])
        .expect("the chain through (3, 0)");
    assert_eq!(*cut, measure(&state, &cut.commands));
    assert!(cut.cells >= 5, "{cut:?}");
    // Everything the plain search found is still found.
    for cut in &plain {
        assert!(found.contains(cut) || found.iter().any(|f| f.commands == cut.commands));
    }
}

/// Blue's (2, 0) holds a level 3 unit, and a long dead end lies behind it: a
/// cut that costs 30 and removes ten cells and the unit. Behind (0, 2) there
/// are three cells with two level 2 units: a cut that costs 10 and removes
/// less, but scores higher.
fn level_three_cut() -> State {
    let mut rows = ["###########X"; 12];
    rows[0] = "OOXXXXXXXXXX";
    rows[1] = "O#X#########";
    rows[2] = "XXXXXXXXXXXX";
    rows[3] = "X##########X";
    rows[4] = "X##########X";
    rows[11] = "##XXXXXXXXXX";
    Position {
        rows,
        gold: [50, 20],
        buildings: &[],
        units: &[
            (1, 1, 3, 2, 0),
            (1, 2, 2, 0, 3),
            (1, 3, 2, 0, 4),
            (1, 4, 2, 6, 0),
            (1, 5, 2, 7, 0),
        ],
    }
    .state()
}

#[test]
fn ranking_by_damage_keeps_the_expensive_cut_that_removes_much() {
    let state = level_three_cut();
    let by_score = cuts(&state, 1, 50, 1);
    let by_damage = cuts_with(&state, 1, 50, 1, DAMAGE);
    assert_eq!(by_score.len(), 1);
    assert_eq!(by_damage.len(), 1);
    assert_eq!(by_score[0].commands, vec![train(1, 0, 2)], "{by_score:?}");
    assert_eq!(by_damage[0].commands, vec![train(3, 2, 0)], "{by_damage:?}");
    assert_eq!(by_damage[0].cost, 30);
    assert!(by_damage[0].cells >= 10);
    assert_eq!(by_damage[0], measure(&state, &by_damage[0].commands));
}

#[test]
fn no_options_is_cuts_and_the_options_give_legal_cuts() {
    let mut total = 0;
    for seed in 0..SEEDS {
        let league = LEAGUES[(seed % 4) as usize];
        for state in random_positions(seed, league, &PLIES) {
            let gold = state.gold(state.to_act());
            assert_eq!(
                cuts_with(&state, 3, gold, 8, CutOptions::default()),
                cuts(&state, 3, gold, 8),
                "seed {seed}"
            );
            let found = cuts_with(&state, 4, gold, 8, OWN);
            for cut in &found {
                total += 1;
                assert!(cut.cost <= gold, "seed {seed}");
                assert_eq!(*cut, measure(&state, &cut.commands), "seed {seed}");
            }
            let found = cuts_with(&state, 3, gold, 8, DAMAGE);
            let damage = |c: &Cut| 3 * c.cells + c.units + 10 * c.buildings + 2 * c.income;
            for pair in found.windows(2) {
                if pair[0].score < i64::MAX / 2 {
                    assert!(damage(&pair[0]) >= damage(&pair[1]), "seed {seed}");
                }
            }
            for cut in &found {
                assert_eq!(*cut, measure(&state, &cut.commands), "seed {seed}");
            }
        }
    }
    assert!(total > 100, "{total} cuts");
}
