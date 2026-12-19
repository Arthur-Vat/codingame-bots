use super::*;
use crate::replay::replay;
use crate::test_util::random_record;

/// A game of random turns, replayed.
fn random_game(seed: u64) -> Game {
    replay("t", random_record(seed, ["a", "b"]))
}

/// The real-moves alternative gives the recorded state at the compared turn,
/// and refuses nothing.
#[test]
fn real_moves_reproduce_the_recorded_state() {
    for seed in 1..6 {
        for seat in [0, 1] {
            let game = random_game(seed);
            let turn = compared_turn(&game, seat);
            let (state, refused) = play_alternative(&game, seat, turn, Source::Real);
            let recorded = game
                .steps
                .iter()
                .find(|s| s.state.to_act() == seat && s.state.game_turn() == turn)
                .expect("the compared turn was played");
            assert!(
                state.same_position(&recorded.state),
                "seed {seed} seat {seat}"
            );
            assert_eq!(refused, 0);
        }
    }
}

/// Every alternative stops at our ply of the same game turn.
#[test]
fn every_alternative_is_measured_at_the_same_turn() {
    let game = random_game(3);
    let result = study(&game, 1, "b", Some(true));
    assert!((1..=CAP_TURN).contains(&result.turn));
    assert_eq!(result.rows.len(), alternatives().len());
    for row in &result.rows {
        assert_eq!(row.state.game_turn(), result.turn, "{}", row.name);
        assert_eq!(row.state.to_act(), 1, "{}", row.name);
    }
}

/// A game with no recorded opponent commands: the opponent passes.
#[test]
fn a_short_recording_does_not_stall() {
    let mut game = random_game(2);
    game.steps.truncate(4);
    let (state, _) = play_alternative(&game, 0, 5, Source::Portfolio(0, true));
    assert!(state.game_turn() >= 5 || state.outcome().is_some());
}

/// The z-scores are centred.
#[test]
fn scores_are_centred() {
    let game = random_game(4);
    let mut games = vec![study(&game, 0, "b", None)];
    score(&mut games);
    let mean: f64 = games[0].rows.iter().map(|r| r.score).sum::<f64>() / games[0].rows.len() as f64;
    assert!(mean.abs() < 1e-9);
    assert!(csv(&games).lines().count() == 1 + games[0].rows.len());
    assert!(readme(&games, 0).contains("## Examples"));
}
