//! The tests of the terms in the whole evaluation, which only the analysis
//! builds hold.
#![cfg(feature = "analysis")]

use ice_and_fire_engine::{Command, State};

use super::whole::{eval_with, strong_units, WIN_FIRST};
use super::TERMS;
use crate::tests::{position, position_at, position_with_spots, CORRIDOR, FAR};

#[cfg(feature = "analysis")]
/// The shared evaluation as the bot reads it: its margins count the moves
/// of the units of at least `MARGIN_MOVER_LEVEL` (E043), and the standing
/// threat on each HQ (E042) is added.
fn bot_shared(state: &State, seat: usize) -> i64 {
    use crate::eval::whole::standing;
    use crate::eval::MARGIN_MOVER_LEVEL;
    use ice_and_fire_engine::Bits;
    let movers = |side: usize| {
        let mut bits = Bits::EMPTY;
        for cell in (state.units(side) & state.active(side)).iter() {
            if state
                .unit_level(cell)
                .is_some_and(|level| level >= MARGIN_MOVER_LEVEL)
            {
                bits |= Bits::cell(cell);
            }
        }
        bits
    };
    let (score, margins) = ice_and_fire_tactics::eval::evaluate_with_movers(
        state,
        seat,
        [movers(seat), movers(1 - seat)],
    );
    score + standing(margins[0]) - standing(margins[1])
}

#[cfg(feature = "analysis")]
/// The standing threat term of `seat`'s score (E042): its own less the
/// enemy's.
fn standing_term(state: &State, seat: usize) -> i64 {
    use crate::eval::whole::standing;
    use ice_and_fire_tactics::eval::margin;
    standing(margin(state, seat)) - standing(margin(state, 1 - seat))
}

/// The evaluation with every term at its full weight (E116's `WEIGHTS` all
/// 100): the terms' own formulas, which the tests below check.
fn eval100(state: &State, seat: usize) -> i64 {
    eval_with(state, seat, &[100; TERMS])
}

/// E185's points for the side to act when it can pay now for its chain to
/// the other's HQ: `seat`'s share of them, as the evaluation counts it when
/// neither side is near losing (`WIN_FIRST`).
fn win_first_term(state: &State, seat: usize) -> i64 {
    use ice_and_fire_tactics::eval::can_take_hq_now;
    match WIN_FIRST {
        Some(points) if state.outcome().is_none() && can_take_hq_now(state, state.to_act()) => {
            if seat == state.to_act() {
                points
            } else {
                -points
            }
        }
        _ => 0,
    }
}

#[cfg(feature = "analysis")]
#[test]
fn a_level_two_unit_counts_less_than_its_cost() {
    // E020: red's level-2 unit counts LEVEL2_DISCOUNT less than the shared
    // evaluation's 20; a level-1 unit counts as it does there. Red can pay
    // its upkeep, so no debt is counted.
    let rows = [
        "OOO.........",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "...........X",
        "...........X",
    ];
    for (level, discount) in [(1, 0), (2, crate::eval::LEVEL2_DISCOUNT)] {
        let state = position(rows, [30, 20], &[(0, 1, level, 2, 0)]);
        let shared = bot_shared(&state, 0) + crate::eval::whole::shape(&state, 0);
        assert_eq!(eval100(&state, 0), shared - discount);
    }
}

#[cfg(feature = "analysis")]
#[test]
fn a_level_three_unit_is_charged_one_turn_of_upkeep() {
    use crate::eval::{LEVEL2_DISCOUNT, UPKEEP_TURNS};
    // E036: the shared evaluation charges three turns of upkeep through its
    // weight of income; a level-3 unit is charged one (its upkeep of 20
    // given back twice), a level-2 unit three, less E020's discount.
    assert_eq!(UPKEEP_TURNS, [3, 1]);
    let rows = [
        "OOOO........",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "...........X",
        "...........X",
    ];
    let units = |level: u8| position(rows, [100, 20], &[(0, 1, level, 2, 0)]);
    assert_eq!(strong_units(&units(1), 0), 0);
    assert_eq!(strong_units(&units(2), 0), -LEVEL2_DISCOUNT);
    assert_eq!(strong_units(&units(3), 0), 2 * 20);
    // Each side's term counts for it and against the other.
    let state = units(3);
    let shared =
        ice_and_fire_tactics::eval::evaluate(&state, 0) + crate::eval::whole::shape(&state, 0);
    assert_eq!(eval100(&state, 0) - shared, 2 * 20);
    assert_eq!(eval100(&state, 1) + shared, -2 * 20);
    // Only units on active cells pay upkeep (RULES.md, "Income"), so a
    // level-3 unit on a cell cut off from the HQ gets nothing back.
    let mut cut = rows;
    cut[0] = "OOOO.o......";
    let state = position(cut, [100, 20], &[(0, 1, 3, 5, 0)]);
    assert!(!state.active(0).test(5));
    assert_eq!(strong_units(&state, 0), 0);
}

#[cfg(feature = "analysis")]
#[test]
fn a_side_that_cannot_pay_its_upkeep_counts_its_units_as_lost() {
    // Red holds 3 cells and a level 3 unit: income 3 - 20 = -17, and 5 gold
    // cannot pay it, so the unit dies at red's next start of turn.
    let mut rows = [
        "OOO.........",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "...........X",
        "...........X",
    ];
    // The level-3 unit's upkeep beyond its turns (E036) is given back
    // whether or not it can be paid.
    let back = 2 * 20;
    let state = position(rows, [5, 20], &[(0, 1, 3, 2, 0)]);
    assert_eq!(state.income(0), -17);
    let shared = bot_shared(&state, 0) + crate::eval::whole::shape(&state, 0);
    assert_eq!(eval100(&state, 0), shared - 2 * 30 + back);
    // With the gold to pay it, nothing is taken.
    let state = position(rows, [17, 20], &[(0, 1, 3, 2, 0)]);
    let shared = bot_shared(&state, 0) + crate::eval::whole::shape(&state, 0);
    assert_eq!(eval100(&state, 0), shared + back);
    // Blue's debt counts for red; so does the discount of its level-2 unit
    // (E020).
    rows[0] = "O...........";
    let state = position(rows, [5, 0], &[(1, 1, 2, 11, 10)]);
    assert_eq!(state.income(1), 2 - 4);
    let shared = bot_shared(&state, 0) + crate::eval::whole::shape(&state, 0);
    assert_eq!(
        eval100(&state, 0),
        shared + 2 * 20 + crate::eval::LEVEL2_DISCOUNT
    );
}

#[cfg(feature = "analysis")]
#[test]
fn cells_the_enemy_can_take_next_turn_count_less() {
    use crate::eval::threatened;
    // E023: blue's chains along the corridor cost 10 for (11, 10), then 10
    // a cell of red's from (11, 9) up. With gold 20 and income 1 blue can
    // pay 20: it threatens (11, 9).
    let state = position(CORRIDOR, [0, 20], &[]);
    assert_eq!(threatened(&state, 0), 1);
    // With 10 gold more, (11, 8) too.
    let state = position(CORRIDOR, [0, 30], &[]);
    assert_eq!(threatened(&state, 0), 2);
    // Red (income 21) threatens blue's one cell, its HQ, for 20.
    assert_eq!(threatened(&state, 1), 1);
    // Each threatened cell costs its side THREAT_QUARTERS / 4 (E023: 7/4,
    // 0.25 of a cell's value of 7; E037: 5/4). Red's standing threat on
    // blue's HQ counts too (E042), and the opening's goal (E073).
    let shared = ice_and_fire_tactics::eval::evaluate(&state, 0)
        + crate::eval::whole::shape(&state, 0)
        + standing_term(&state, 0)
        + crate::eval::goal(&state, 0)
        + crate::eval::whole::flank(&state, 0);
    assert_eq!(
        eval100(&state, 0),
        shared + crate::eval::THREAT_QUARTERS * (1 - 2) / 4
    );
    // Far from each other, nothing is threatened.
    let rows = [
        "OOO.........",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "...........X",
        "...........X",
    ];
    let state = position(rows, [30, 20], &[]);
    assert_eq!((threatened(&state, 0), threatened(&state, 1)), (0, 0));
}

#[cfg(feature = "analysis")]
#[test]
fn a_mine_counts_more_with_a_larger_territory() {
    use crate::eval::threatened;
    use crate::eval::whole::mine_bonus;
    // E033: a mine counts one more than its income for every
    // MINE_PER_CELLS active cells of its side: 4 in E033, 3 since E189.
    assert_eq!(crate::eval::whole::MINE_PER_CELLS, 3);
    assert_eq!(
        [2, 3, 4, 21, 36, 48].map(mine_bonus),
        [0, 1, 1, 7, 12, 16],
        "the bonus by territory"
    );
    // What the bot's evaluation adds to the shared one, the shape term and
    // the opening's goal (E073, early turns).
    let own = |state: &State, seat: usize| {
        eval100(state, seat)
            - ice_and_fire_tactics::eval::evaluate(state, seat)
            - crate::eval::whole::shape(state, seat)
            - standing_term(state, seat)
            - crate::eval::goal(state, seat)
            - crate::eval::whole::flank(state, seat)
            - win_first_term(state, seat)
    };
    // Red holds 21 cells of the corridor and blue its HQ alone. Blue (20
    // gold, income 1) reaches (11, 9) for 20, and red blue's HQ: one
    // threatened cell each, so without a mine the bot's terms add nothing.
    let spots = "2\n5 0\n11 9\n";
    let start = position_with_spots(spots, CORRIDOR, [30, 20], &[]);
    assert_eq!((threatened(&start, 0), threatened(&start, 1)), (1, 1));
    assert_eq!(own(&start, 0), 0);
    // A mine on (5, 0), out of blue's reach: the shared evaluation counts
    // what it changes (15 gold less, 4 of income more), the bot's own adds
    // the bonus of a side with 21 cells (7), and E058's 4 (6 before E189)
    // since the position is read early in the game (by turn 15), and takes
    // as much from blue's score.
    let mut state = start.clone();
    let income = state.income(0);
    assert!(state.apply(Command::BuildMine { x: 5, y: 0 }));
    assert_eq!((state.gold(0), state.income(0)), (15, income + 4));
    assert_eq!((threatened(&state, 0), threatened(&state, 1)), (1, 1));
    assert_eq!(own(&state, 0), 7 + 4);
    assert_eq!(own(&state, 1), -(7 + 4));
    // A mine on (11, 9), which blue can take at its next turn, adds
    // E142's share of the bonus: nothing in v039.
    let mut state = start.clone();
    assert!(state.apply(Command::BuildMine { x: 11, y: 9 }));
    assert_eq!((threatened(&state, 0), threatened(&state, 1)), (1, 1));
    assert_eq!(
        own(&state, 0),
        (7 + 4) * crate::eval::whole::MINE_EXPOSED_SHARE / 100
    );
    // On a territory of 2 cells E033's bonus is nothing: the mine counts
    // only E058's 4 early in the game.
    let rows = [
        "OO..........",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "...........X",
        "...........X",
    ];
    let mut state = position_with_spots("1\n1 0\n", rows, [30, 20], &[]);
    assert!(state.apply(Command::BuildMine { x: 1, y: 0 }));
    assert_eq!(own(&state, 0), 4);
}

#[cfg(feature = "analysis")]
#[test]
fn an_enemy_unit_of_level_two_moves_toward_our_hq() {
    use crate::eval::whole::{cut_threat, kill_threat, shape};
    use crate::eval::{exposed, threat_points};
    use ice_and_fire_engine::{Bits, SIZE};
    use ice_and_fire_tactics::eval::{margin, margin_moving};
    // E043: blue's level-2 unit on (6, 11) steps first onto red's (5, 11),
    // which makes blue's chain to red's HQ 10 cheaper; its margin stays
    // within the pressure term's 200, so the term changes too.
    let rows = [
        "OOOOOO......",
        "OOOOOO......",
        "OOOOOO......",
        "OOOOOO......",
        "OOOOOO......",
        "OOOOOO......",
        "OOOOOO......",
        "OOOOOO......",
        "OOOOOO......",
        "OOOOOO......",
        "OOOOOO......",
        "OOOOOOXXXXXX",
    ];
    let state = position(rows, [0, 0], &[(1, 1, 2, 6, 11)]);
    let unit = Bits::cell(11 * SIZE + 6);
    let still = margin(&state, 1);
    assert_eq!(margin_moving(&state, 1, unit), still + 10);
    assert!((-200..-10).contains(&still), "{still}");
    // The bot's evaluation is the shared one with both sides' movers and the
    // terms these positions hold (no debt, no mine), the opening's goal
    // included (E073), and E196's and E199's threats of the side to act.
    let (ours, theirs) = (exposed(&state, 0), exposed(&state, 1));
    let expected = bot_shared(&state, 0) + shape(&state, 0) + strong_units(&state, 0)
        - strong_units(&state, 1)
        + threat_points(&state, 0, ours, theirs)
        + crate::eval::goal(&state, 0)
        + crate::eval::whole::flank(&state, 0)
        + cut_threat(&state, 0, ours, theirs)
        + kill_threat(&state, 0, ours, theirs);
    assert_eq!(eval100(&state, 0), expected);
}

#[cfg(feature = "analysis")]
#[test]
fn a_safe_mine_counts_more_early_in_the_middle_game() {
    use crate::eval::threatened;
    use crate::eval::whole::{EARLY_MINE_BONUS, EARLY_MINE_PER_CELLS, EARLY_MINE_TURN};
    // E058: until game turn 15 a safe mine counts 6 more than E033's bonus,
    // 4 since E189.
    assert_eq!((EARLY_MINE_TURN, EARLY_MINE_BONUS), (15, 4));
    assert_eq!(EARLY_MINE_PER_CELLS, crate::eval::whole::MINE_PER_CELLS);
    // As in `a_mine_counts_more_with_a_larger_territory`: a mine on (5, 0),
    // out of blue's reach, with red's 21 cells: 21 / 3 + 4 = 11 until game
    // turn 15, E033's 21 / 3 = 7 alone from turn 16.
    let own = |state: &State, seat: usize| {
        eval100(state, seat)
            - ice_and_fire_tactics::eval::evaluate(state, seat)
            - crate::eval::whole::shape(state, seat)
            - standing_term(state, seat)
            - win_first_term(state, seat)
    };
    let spots = "2\n5 0\n11 9\n";
    for (turn, bonus) in [(15, 21 / 3 + 4), (16, 21 / 3)] {
        let start = position_at(turn, spots, CORRIDOR, [30, 20], &[]);
        assert_eq!(start.game_turn(), turn);
        let mut state = start.clone();
        assert!(state.apply(Command::BuildMine { x: 5, y: 0 }));
        assert_eq!((threatened(&state, 0), threatened(&state, 1)), (1, 1));
        assert_eq!(own(&state, 0) - own(&start, 0), bonus, "turn {turn}");
        assert_eq!(own(&state, 1) - own(&start, 1), -bonus, "turn {turn}");
    }
    // On a territory of 2 cells E033's bonus is nothing: the mine counts 4
    // at turn 15 and nothing at turn 16.
    let rows = [
        "OO..........",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "...........X",
        "...........X",
    ];
    for (turn, bonus) in [(15, 4), (16, 0)] {
        let start = position_at(turn, "1\n1 0\n", rows, [30, 20], &[]);
        let mut state = start.clone();
        assert!(state.apply(Command::BuildMine { x: 1, y: 0 }));
        assert_eq!(own(&state, 0) - own(&start, 0), bonus, "turn {turn}");
    }
}

#[cfg(feature = "analysis")]
#[test]
fn a_unit_far_from_land_to_take_costs_its_side() {
    use crate::eval::whole::{IDLE_CAP, IDLE_LEVEL, IDLE_STEP};
    // E060: each unit costs its side 2 for every step beyond the first to
    // the nearest cell that is not its side's, counted up to 4 steps; 1 up
    // to 3 steps since E189.
    assert_eq!((IDLE_STEP, IDLE_CAP, IDLE_LEVEL), (1, 3, 3));
    // Red's corridor: the nearest cell not red's is the neutral (11, 10). A
    // unit on (11, 7) is 3 steps from it (2 x 1 = 2); one on (5, 0) is far
    // beyond 3 steps (3 x 1 = 3). Neither changes what blue can take, nor
    // anything else the evaluation counts.
    let near = position(CORRIDOR, [0, 20], &[(0, 1, 1, 11, 7)]);
    let far = position(CORRIDOR, [0, 20], &[(0, 1, 1, 5, 0)]);
    assert_eq!(eval100(&near, 0) - eval100(&far, 0), 3 - 2);
    assert_eq!(eval100(&near, 1) - eval100(&far, 1), -(3 - 2));
}

#[cfg(feature = "analysis")]
#[test]
fn level_one_units_beyond_four_cost_four_each_from_game_turn_eight() {
    use crate::eval::whole::over;
    use crate::eval::whole::{L1_FREE, L1_OVER};
    use crate::eval::SPAWN_FROM;
    // E141: beyond five, six each from game turn 9; E189: beyond four, four
    // each from game turn 8.
    assert_eq!((L1_FREE, L1_OVER, SPAWN_FROM), (4, 4, 8));
    let mut rows = FAR;
    rows[0] = "OOOOOOOOO...";
    // Six level-1 units of red and a level-2 one, which does not count.
    let units = [
        (0, 1, 1, 1, 0),
        (0, 2, 1, 2, 0),
        (0, 3, 1, 3, 0),
        (0, 4, 1, 4, 0),
        (0, 5, 1, 5, 0),
        (0, 6, 1, 6, 0),
        (0, 7, 2, 7, 0),
    ];
    assert_eq!(
        over(&position_at(8, "1\n8 0\n", rows, [20, 20], &units), 0),
        2 * 4
    );
    assert_eq!(
        over(&position_at(7, "1\n8 0\n", rows, [20, 20], &units), 0),
        0
    );
    // Five level-1 units cost four; four cost nothing.
    assert_eq!(
        over(&position_at(8, "1\n8 0\n", rows, [20, 20], &units[1..]), 0),
        4
    );
    assert_eq!(
        over(&position_at(8, "1\n8 0\n", rows, [20, 20], &units[2..]), 0),
        0
    );
}
