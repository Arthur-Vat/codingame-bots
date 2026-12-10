use cg_core::rng::Rng;
use ice_and_fire_engine::{League, State};
use ice_and_fire_referee::map::generate;
use ice_and_fire_referee::League as RefereeLeague;

use super::*;

/// Middle-game positions of a random game, as bank blocks with `played`.
fn blocks(played: Option<&str>) -> String {
    let map = generate(41, RefereeLeague::Bronze);
    let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
    let mut rng = Rng::new(41 ^ 0x9e37_79b9);
    let mut commands = Vec::new();
    let mut text = String::new();
    for ply in 0..40 {
        if state.outcome().is_some() {
            break;
        }
        // Plies 24 and 36 are the first seat's turn, ply 25 the second's.
        if (ply >= 24 && ply % 12 == 0) || ply == 25 {
            let seat = state.to_act();
            text.push_str(&format!(
                "position g{ply} {ply} {}\n{}turn\n{}",
                state.game_turn(),
                state.initial_input(seat),
                state.turn_input(seat)
            ));
            if let Some(line) = played {
                text.push_str(&format!("played {line}\n"));
            }
            text.push_str("end\n");
        }
        state.random_turn(&mut rng, &mut commands);
        state.play_turn(&commands);
    }
    text
}

/// `line` without its wall time.
fn stable(line: &str) -> &str {
    line.split(",\"ms\":").next().expect("a line")
}

/// The number after `"key":` in `line`.
fn number(line: &str, key: &str) -> i64 {
    let start = line.find(&format!("\"{key}\":")).expect("a key") + key.len() + 3;
    let rest = &line[start..];
    let end = rest.find([',', '}']).unwrap_or(rest.len());
    rest[..end].parse().expect("a number")
}

#[test]
fn a_line_has_the_documented_keys_and_repeats() {
    let bank = read_bank(&blocks(Some("MOVE 3 4 5;TRAIN 1 2 2"))).expect("a bank");
    assert!(!bank.is_empty());
    let mut taught = 0;
    for position in &bank {
        let line = teach(position, (60, 2, 30));
        assert_eq!(stable(&line), stable(&teach(position, (60, 2, 30))));
        if line.contains("\"skipped\"") {
            continue;
        }
        taught += 1;
        let mut at = 0;
        for key in [
            "name",
            "turn",
            "teacher",
            "today",
            "played",
            "regret_today",
            "regret_played",
            "key",
            "cut_open",
            "leaves",
            "ms",
        ] {
            at += line[at..].find(&format!("\"{key}\":")).expect(key);
        }
        // `opp_cut` is on the teacher and today; `swing_cut` is not negative.
        assert_eq!(line.matches("\"opp_cut\":").count(), 3, "{line}");
        if line.contains("\"swing_cut\":") {
            assert!(number(&line, "swing_cut") >= 0, "{line}");
            assert!(line.contains("\"no_cut\":"), "{line}");
        }
        assert!(number(&line, "regret_today") >= 0, "{line}");
        assert!(number(&line, "regret_played") >= 0, "{line}");
        // Each key move is one of the teacher's commands.
        let teacher = line
            .split("\"teacher\":{\"commands\":\"")
            .nth(1)
            .and_then(|rest| rest.split('"').next())
            .expect("teacher commands");
        let parts: Vec<&str> = teacher.split(';').collect();
        let keys = line.split("\"key\":[").nth(1).expect("key");
        let keys = keys.split(']').next().expect("entries");
        for entry in keys.split("{\"command\":\"").skip(1) {
            let command = entry.split('"').next().expect("a command");
            assert!(parts.contains(&command), "{command} not in {teacher}");
        }
    }
    assert!(taught > 0);
}

#[test]
fn a_position_without_played_has_no_played_keys() {
    let bank = read_bank(&blocks(None)).expect("a bank");
    let line = teach(&bank[0], (60, 2, 30));
    if !line.contains("\"skipped\"") {
        assert!(!line.contains("\"played\""));
        assert!(!line.contains("regret_played"));
    }
}

#[test]
fn bad_arguments_are_errors() {
    assert!(run(&[]).is_err());
    assert!(run(&["--width".to_string()]).is_err());
    assert!(run(&["--nope".to_string()]).is_err());
}

#[test]
fn the_name_is_the_whole_name_line() {
    let bank = read_bank(&blocks(None)).expect("a bank");
    let p = &bank[0];
    let line = teach(p, (30, 2, 30));
    let whole = format!("\"name\":\"{} {} {}\"", p.name, p.ply, p.game_turn);
    assert!(line.contains(&whole), "{line}");
}

/// The labels are for the root: its game turn and its seat (both seats are
/// in the banks), even when the search's lean step runs leaf searches.
#[test]
fn the_labels_are_for_the_root_position() {
    let bank = read_bank(&blocks(None)).expect("a bank");
    let mut seats = [false; 2];
    for position in &bank {
        for tries in [20, 60, 600] {
            let Ok((state, mut opening)) = ready(position) else {
                continue;
            };
            set_teach(Some(Teach {
                width: 2,
                leaf_tries: 30,
                played: None,
            }));
            let limit = Limit {
                soft: None,
                hard: None,
                max_evals: tries,
                deep: None,
            };
            let _ = think(&state, limit, &mut opening);
            let Some(taught) = take_taught() else {
                continue;
            };
            assert_eq!(
                taught.turn,
                state.game_turn(),
                "{} at {tries}",
                position.name
            );
            assert_eq!(taught.me, state.to_act(), "{} at {tries}", position.name);
            seats[state.to_act()] = true;
        }
    }
    assert!(seats[0] && seats[1], "both seats taught: {seats:?}");
}
