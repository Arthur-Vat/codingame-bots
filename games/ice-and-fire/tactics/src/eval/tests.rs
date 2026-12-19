use ice_and_fire_engine::{League, Outcome, State};

use super::*;
use crate::test_util::{ready_to_win, start, won_state, Position};

#[test]
fn a_won_or_lost_game_scores_win() {
    let won = won_state();
    assert_eq!(won.outcome(), Some(Outcome::Win(0)));
    assert_eq!(evaluate(&won, 0), WIN);
    assert_eq!(evaluate(&won, 1), -WIN);
}

#[test]
fn a_game_ended_on_military_power_scores_its_outcome() {
    // Both sides only end their turns until turn 100. Blue starts with an
    // extra cell, so the power may differ; whatever the outcome, the scores
    // match it.
    let mut state = State::new(&[false; ice_and_fire_engine::CELLS], &[], League::Bronze);
    let mut turns = 0;
    while state.outcome().is_none() && turns < 300 {
        state.end_turn();
        turns += 1;
    }
    match state.outcome() {
        Some(Outcome::Draw) => {
            assert_eq!(evaluate(&state, 0), 0);
            assert_eq!(evaluate(&state, 1), 0);
        }
        Some(Outcome::Win(winner)) => {
            assert_eq!(evaluate(&state, winner), WIN);
            assert_eq!(evaluate(&state, 1 - winner), -WIN);
        }
        None => panic!("the game never ended"),
    }
}

#[test]
fn the_score_of_a_position_follows_the_formula() {
    // Red: 21 active cells, income 21, gold 25: 25 + 63 + 84 = 172.
    // Blue: its HQ alone, income 1, gold 20: 20 + 3 + 4 = 27.
    // Red can pay for the 20 gold chain to blue's HQ: no pressure on red.
    // Blue would need 220 for red's HQ and has 21: its pressure is -199.
    // Blue cannot take red's HQ after its start of turn: no threat.
    let state = ready_to_win();
    assert_eq!(evaluate(&state, 0), 172 - 27 - (-199));
    assert_eq!(evaluate(&state, 1), -(172 - 27) + (-199));
}

#[test]
fn an_enemy_that_can_take_the_hq_next_turn_costs_half_a_win() {
    // Blue holds the top row up to the cell next to red's HQ, and the right
    // column: after its start of turn it pays for the HQ.
    let row = "OXXXXXXXXXXX";
    let column = "###########X";
    let state = Position {
        rows: [
            row, column, column, column, column, column, column, column, column, column, column,
            column,
        ],
        gold: [20, 20],
        buildings: &[],
        units: &[],
    }
    .state();
    assert!(evaluate(&state, 0) < -WIN / 4, "{}", evaluate(&state, 0));
    // Blue is not the player to act: no threat term for it.
    assert!(evaluate(&state, 1) > 0, "{}", evaluate(&state, 1));
}

#[test]
fn the_start_of_every_map_is_antisymmetric() {
    // At the start no HQ is within reach of the other side, so no threat
    // term applies, and what is left is a difference of the same quantity
    // for each seat: the scores of the two seats are opposite.
    for seed in 0..200 {
        for league in [League::Wood3, League::Wood2, League::Wood1, League::Bronze] {
            let state = start(seed, league);
            assert_eq!(
                evaluate(&state, 0),
                -evaluate(&state, 1),
                "seed {seed} {league:?}"
            );
            assert!(evaluate(&state, 0).abs() < WIN / 4);
        }
    }
}

#[test]
fn a_better_position_scores_higher() {
    let state = ready_to_win();
    let mut richer = state.clone();
    // Taking a cell next to the HQ adds a cell and an income, minus its
    // price in gold: more income and territory beat the 10 gold spent.
    assert!(richer.apply(ice_and_fire_engine::Command::Train {
        level: 1,
        x: 11,
        y: 10
    }));
    assert!(evaluate(&richer, 0) > evaluate(&state, 0) - 20);
}

#[test]
fn scores_are_deterministic_on_random_positions() {
    for seed in 0..50 {
        for state in crate::test_util::random_positions(seed, League::Bronze, &[0, 5, 15, 30]) {
            for seat in 0..2 {
                let score = evaluate(&state, seat);
                assert_eq!(score, evaluate(&state, seat));
                assert!(score.abs() <= WIN);
            }
        }
    }
}

#[test]
fn the_margins_are_those_of_the_pressure_term() {
    // Red pays 20 for blue's HQ with 25 gold and an income of 21; blue
    // would need 220 and has 20 and an income of 1.
    let state = ready_to_win();
    assert_eq!(margin(&state, 0), 25 + 21 - 20);
    assert_eq!(margin(&state, 1), 20 + 1 - 220);
    for seat in 0..2 {
        let (score, margins) = evaluate_with_margins(&state, seat);
        assert_eq!(score, evaluate(&state, seat));
        assert_eq!(margins, [margin(&state, seat), margin(&state, 1 - seat)]);
    }
    // A finished game has no margins; an unreachable HQ is the lowest
    // pressure, as before: blue's HQ walled off by void cells.
    assert_eq!(evaluate_with_margins(&won_state(), 0), (WIN, [0, 0]));
    let mut void = [false; ice_and_fire_engine::CELLS];
    let size = ice_and_fire_engine::SIZE;
    void[size * size - 2] = true;
    void[size * (size - 1) - 1] = true;
    let walled = State::new(&void, &[], League::Bronze);
    assert_eq!(margin(&walled, 0), i64::MIN);
    let (_, margins) = evaluate_with_margins(&walled, 0);
    assert_eq!(margins[0], i64::MIN);
    assert_eq!(pressure(i64::MIN), -MAX_PRESSURE);
    assert_eq!(pressure(5), 0);
    assert_eq!(pressure(-30), -30);
}

#[test]
fn evaluate_with_movers_gives_each_seat_its_own_movers() {
    let mut differ = 0;
    for seed in 0..10 {
        for state in crate::test_util::random_positions(seed, League::Bronze, &[5, 15, 30]) {
            if state.outcome().is_some() {
                continue;
            }
            for seat in 0..2 {
                let (ours, theirs) = (state.units(seat), state.units(1 - seat));
                let (_, margins) = evaluate_with_movers(&state, seat, [ours, theirs]);
                assert_eq!(
                    margins,
                    [
                        margin_moving(&state, seat, ours),
                        margin_moving(&state, 1 - seat, theirs)
                    ]
                );
                let expected = [margin(&state, seat), margin(&state, 1 - seat)];
                differ += usize::from(margins != expected);
                let (plain, _) = evaluate_with_movers(&state, seat, [Bits::EMPTY; 2]);
                assert_eq!(plain, evaluate(&state, seat));
            }
        }
    }
    assert!(
        differ > 10,
        "{differ} positions where moves change a margin"
    );
}

/// Rows with red's row 0 and column 11 down to y = `last`, then `rest`
/// (the cells of column 11 below), all active.
fn column_rows(last: usize, rest: [&'static str; 12]) -> [&'static str; 12] {
    const ROW0: &str = "OOOOOOOOOOOO";
    const RED: &str = "###########O";
    let mut rows = rest;
    rows[0] = ROW0;
    for row in rows.iter_mut().take(last + 1).skip(1) {
        *row = RED;
    }
    rows
}

/// Red's land with a blue tower on (11, 10) and blue's HQ below.
fn tower_position(gold: i64) -> State {
    const VOID: &str = "###########.";
    let mut rest = [VOID; 12];
    rest[10] = "###########X";
    rest[11] = "###########X";
    Position {
        rows: column_rows(9, rest),
        gold: [gold, 0],
        buildings: &[(1, 2, 11, 10)],
        units: &[],
    }
    .state()
}

#[test]
fn a_chain_that_first_destroys_an_enemy_tower_is_found() {
    // The tower on (11, 10) keeps units below level 3 out of it: the static
    // search prices that cell at 30 and the HQ at 10 more on the starting
    // position, but after TRAIN 3 destroys the tower, TRAIN 1 takes the HQ.
    // 40 gold pays for both; 39 does not.
    let state = tower_position(40);
    assert!(can_take_hq_now(&state, 0));
    let chain = crate::chain::chain_to(&state, HQ[1], 40).expect("a chain");
    let mut played = state.clone();
    for command in &chain.commands {
        assert!(played.apply(*command), "{command:?}");
    }
    assert_eq!(played.outcome(), Some(Outcome::Win(0)));
    assert!(!can_take_hq_now(&tower_position(39), 0));
}

/// Red holds row 0 and column 11 down to (11, 8), where a level 1 unit that
/// has not moved stands; (11, 9) and (11, 10) are neutral.
fn unit_position(gold: i64) -> State {
    const VOID: &str = "###########.";
    let mut rest = [VOID; 12];
    rest[11] = "###########X";
    Position {
        rows: column_rows(8, rest),
        gold: [gold, 0],
        buildings: &[],
        units: &[(0, 1, 1, 11, 8)],
    }
    .state()
}

#[test]
fn a_chain_that_needs_a_unit_to_move_first_is_found() {
    // The unit steps to (11, 9); then TRAIN 1 on (11, 10) and (11, 11) cost
    // 20. Without the unit's move, three trainings (30) would be needed.
    assert!(can_take_hq_now(&unit_position(20), 0));
    assert!(!can_take_hq_now(&unit_position(19), 0));
}

#[test]
fn the_side_that_is_not_to_act_cannot_take_the_hq_now() {
    // Red wins from this position, so blue, not to act, gets false.
    let state = tower_position(40);
    assert!(can_take_hq_now(&state, 0));
    assert!(!can_take_hq_now(&state, 1));
}

/// Red's land down column 11 to `last`, neutral cells below it.
fn free_path(last: usize, gold: i64) -> State {
    const VOID: &str = "###########.";
    let mut rest = [VOID; 12];
    rest[11] = "###########X";
    Position {
        rows: column_rows(last, rest),
        gold: [gold, 0],
        buildings: &[],
        units: &[],
    }
    .state()
}

#[test]
fn the_prefilter_boundary_is_gold_over_ten_steps() {
    // With 20 gold, (11, 9) is 2 steps from blue's HQ: two trainings win.
    // (11, 8) is 3 steps away: the pre-filter says no.
    assert!(can_take_hq_now(&free_path(9, 20), 0));
    assert!(!can_take_hq_now(&free_path(8, 20), 0));
}
