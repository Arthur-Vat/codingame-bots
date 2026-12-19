use std::fs;

use serde_json::json;

use crate::test_util::temp_dir;

use super::*;

/// A real log: our seat 0 lost its HQ at answer 42 (a game of 20 turns or so).
const LOST: &str = include_str!("../../testdata/914386214.json");
/// A real log: seat 0 won, blue timed out on its first turn.
const WON: &str = include_str!("../../testdata/914333422.json");

fn game_of(text: &str) -> Game {
    let log = serde_json::from_str(text).expect("a log");
    let record = cg_arena::codingame::to_record::<crate::codingame::IceAndFire>(&log, "test")
        .expect("converts");
    replay("g", record)
}

#[test]
fn the_result_is_ours_from_seat_0() {
    assert_eq!(win_of(&game_of(LOST)), Some(0.0));
    assert_eq!(win_of(&game_of(WON)), Some(1.0));
}

#[test]
fn the_land_is_read_at_the_first_ply_of_the_turn_asked_and_later_it_is_read_at_the_first_ply_of_the_turn(
) {
    let game = game_of(LOST);
    let start = &game.steps[0].state;
    let first = f64::from(start.active(0).count()) - f64::from(start.active(1).count());
    assert_eq!(land_at(&game, 1), first);
    let step = game
        .steps
        .iter()
        .find(|s| s.state.game_turn() == 14)
        .expect("the game reaches turn 14");
    let by_hand = f64::from(step.state.active(0).count()) - f64::from(step.state.active(1).count());
    assert_eq!(land_at(&game, 14), by_hand);
}

#[test]
fn a_game_that_ended_before_the_turn_gives_its_final_position() {
    let game = game_of(WON);
    assert!(game.steps.iter().all(|s| s.state.game_turn() < 14));
    let end = f64::from(game.end.active(0).count()) - f64::from(game.end.active(1).count());
    assert_eq!(land_at(&game, 14), end);
    assert_eq!(land_at(&game, 99), end);
    let lost = game_of(LOST);
    let last = f64::from(lost.end.active(0).count()) - f64::from(lost.end.active(1).count());
    assert_eq!(land_at(&lost, 999), last);
}

fn played(bot: Bot, options: &str, win: f64, land: f64) -> Played {
    Played {
        bot,
        opponent: "zasmu".to_string(),
        options: options.to_string(),
        win,
        land,
    }
}

#[test]
fn only_the_maps_both_bots_played_are_paired() {
    let games = [
        played(Bot::Release, "seed=1", 0.0, -10.0),
        played(Bot::Candidate, "seed=1", 1.0, -4.0),
        played(Bot::Candidate, "seed=2", 0.0, 3.0),
        played(Bot::Release, "seed=3", 1.0, 5.0),
        played(Bot::Candidate, "seed=4", 1.0, 5.0),
        played(Bot::Release, "seed=4", 1.0, 5.0),
    ];
    let pairs = pairs(&games);
    assert_eq!(pairs.len(), 2);
    let mut lands: Vec<f64> = pairs.iter().map(|p| p.land).collect();
    lands.sort_by(f64::total_cmp);
    // An exact copy is a pair like another.
    assert_eq!(lands, [0.0, 6.0]);
    let wins: f64 = pairs.iter().map(|p| p.win).sum();
    assert_eq!(wins, 1.0);
}

#[test]
fn a_map_played_twice_pairs_the_nth_games() {
    let games = [
        played(Bot::Release, "seed=1", 0.0, 1.0),
        played(Bot::Release, "seed=1", 0.0, 2.0),
        played(Bot::Candidate, "seed=1", 0.0, 11.0),
        played(Bot::Candidate, "seed=1", 0.0, 22.0),
    ];
    let mut lands: Vec<f64> = pairs(&games).iter().map(|p| p.land).collect();
    lands.sort_by(f64::total_cmp);
    assert_eq!(lands, [10.0, 20.0]);
}

#[test]
fn the_interval_is_seeded_and_reproducible() {
    let values: Vec<f64> = (0..40).map(|i| f64::from(i % 7) - 2.0).collect();
    let a = percentile_interval(&values, 2000, 1);
    assert_eq!(a, percentile_interval(&values, 2000, 1));
    let (mean, _) = mean_sd(&values);
    assert!(a.0 < mean && mean < a.1, "{a:?} around {mean}");
    // No variation, no width.
    assert_eq!(percentile_interval(&[3.0; 5], 100, 1), (3.0, 3.0));
    assert!(percentile_interval(&[], 100, 1).0.is_nan());
}

#[test]
fn the_statistics() {
    assert_eq!(mean_sd(&[1.0, 2.0, 3.0, 4.0]), (2.5, (5.0f64 / 3.0).sqrt()));
    assert_eq!(mean_sd(&[7.0]), (7.0, 0.0));
    let (low, high) = wilson(5.0, 10);
    assert!(low < 0.5 && 0.5 < high && low > 0.2 && high < 0.8);
    let (low, high) = wilson(0.0, 10);
    assert_eq!(low, 0.0);
    assert!(high < 0.35);
}

/// A data directory with the logs `ids` map to (a game id and the text of a
/// real log).
fn data_with(name: &str, logs: &[(u64, &str)]) -> std::path::PathBuf {
    let data = temp_dir(name);
    fs::create_dir_all(data.join("logs")).expect("logs");
    fs::create_dir_all(data.join("batches")).expect("batches");
    for (id, text) in logs {
        fs::write(data.join("logs").join(format!("{id}.json")), text).expect("a log");
    }
    data
}

fn entry(bot: &str, options: &str, id: Option<u64>) -> Value {
    json!({"opponent": "zasmu", "agent_id": 1, "game_options": options, "bot": bot,
           "status": if id.is_some() { "done" } else { "planned" }, "game_id": id})
}

#[test]
fn a_batch_is_read_paired_and_its_left_out_games_counted() {
    let data = data_with(
        "test-day",
        &[
            (11, LOST),
            (12, WON),
            (13, LOST),
            (14, WON),
            (15, "{not json"),
        ],
    );
    let batch = json!({
        "name": "day-toy", "release": "ice-and-fire-v038", "candidate": "E140",
        "games": [
            entry("release", "seed=1", Some(11)),
            entry("candidate", "seed=1", Some(12)),
            entry("candidate", "seed=2", Some(13)),
            entry("release", "seed=2", Some(14)),
            entry("release", "seed=3", Some(15)),
            entry("candidate", "seed=3", Some(16)),
            entry("release", "seed=4", None),
            entry("candidate", "seed=4", None),
        ]
    });
    fs::write(data.join("batches/day-toy.json"), batch.to_string()).expect("the batch");
    let (played, left) = read_games(&data, &batch, 14).expect("reads");
    assert_eq!(played.len(), 4);
    assert_eq!(left.total(), 4);
    assert_eq!(left.0[NOT_PLAYED].0, 2);
    assert_eq!(left.0[NO_LOG].0, 1);
    assert_eq!(left.0[UNREADABLE].0, 1);
    // Map 1: release lost (land L), candidate won (land at the end W);
    // map 2: the other way round.
    let pairs = pairs(&played);
    assert_eq!(pairs.len(), 2);
    assert_eq!(pairs[0].win, 1.0);
    assert_eq!(pairs[1].win, -1.0);
    assert_eq!(pairs[0].land, -pairs[1].land);

    let text = run(&data, "day-toy", 14, 500, 1).expect("a report");
    assert!(text.contains("# Test day: day-toy"));
    assert!(text.contains("- Candidate: E140"));
    assert!(text.contains("| release | 2 | 1 | 0 | 1 | 0.500 |"));
    assert!(text.contains("| candidate | 2 | 1 | 0 | 1 | 0.500 |"));
    assert!(text.contains("2 maps were played by both bots"));
    assert!(text.contains("Exact copies are not removed"));
    assert!(text.contains("## Games left out: 4"));
    assert!(text.contains("- 2: never played (no game_id)"));
    assert!(text.contains("- 1: no log in the data directory"));
    assert_eq!(text, run(&data, "day-toy", 14, 500, 1).expect("again"));
}

#[test]
fn a_batch_without_a_candidate_has_no_pairs() {
    let data = data_with("test-day-plain", &[(11, LOST)]);
    let batch = json!({"name": "plain", "release": "r", "games": [
        {"opponent": "zasmu", "game_options": "seed=1", "game_id": 11, "status": "done"}]});
    fs::write(data.join("batches/plain.json"), batch.to_string()).expect("the batch");
    let text = run(&data, "plain", 14, 100, 1).expect("a report");
    assert!(text.contains("| release | 1 | 0 | 0 | 1 |"));
    assert!(!text.contains("| candidate |"));
    assert!(text.contains("No map was played by both bots."));
}

#[test]
fn a_missing_or_odd_batch_is_an_error() {
    let data = data_with("test-day-missing", &[]);
    assert!(run(&data, "nothing", 14, 10, 1).is_err());
    assert!(run(&data, "../x", 14, 10, 1).is_err());
    let batch = json!({"games": [{"bot": "other", "game_id": 1}]});
    assert!(read_games(&data, &batch, 14).is_err());
}
