use cg_core::rng::Rng;
use ice_and_fire_engine::{League, State, SIZE};
use ice_and_fire_referee::map::generate;
use ice_and_fire_referee::League as RefereeLeague;

use super::*;

/// Middle-game positions of a random game, as bank blocks.
fn blocks() -> String {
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
                "position g{ply} {ply} {}\n{}turn\n{}end\n",
                state.game_turn(),
                state.initial_input(seat),
                state.turn_input(seat)
            ));
        }
        state.random_turn(&mut rng, &mut commands);
        state.play_turn(&commands);
    }
    text
}

const SMALL: Settings = (2, 60, 2, 30);

/// `line` without its wall time.
fn stable(line: &str) -> &str {
    line.split(",\"ms\":").next().expect("a line")
}

/// The text of the last value of `key`, up to the next key.
fn value<'a>(line: &'a str, key: &str) -> &'a str {
    let rest = line
        .rsplit(&format!(",\"{key}\":"))
        .next()
        .unwrap_or_else(|| panic!("{key} in {line}"));
    rest.split(",\"").next().expect("a value")
}

/// The numbers of `text`, in order.
fn numbers(text: &str) -> Vec<u32> {
    text.split(|c: char| !c.is_ascii_digit())
        .filter(|w| !w.is_empty())
        .map(|w| w.parse().expect("a number"))
        .collect()
}

#[test]
fn a_line_has_the_keys_repeats_and_alternates() {
    let bank = read_bank(&blocks()).expect("a bank");
    assert!(!bank.is_empty());
    let mut played = 0;
    for position in &bank {
        let text = line(position, SMALL);
        assert_eq!(stable(&text), stable(&line(position, SMALL)));
        if text.contains("\"skipped\"") {
            continue;
        }
        played += 1;
        let mut at = 0;
        for key in [
            "name", "turn", "half", "region", "mines", "trains", "max_cut", "ended", "ms",
        ] {
            at += text[at..].find(&format!("\"{key}\":")).expect(key);
        }
        // P and O alternate, starting with P; two turns end after P's second.
        let sides: Vec<&str> = text
            .split("\"side\":\"")
            .skip(1)
            .map(|s| s.split('"').next().expect("a side"))
            .collect();
        let ended = value(&text, "ended") != "null";
        for (i, side) in sides.iter().enumerate() {
            assert_eq!(*side, if i % 2 == 0 { "P" } else { "O" }, "{text}");
        }
        if !ended {
            assert_eq!(sides.len(), 3, "{text}");
        }
        // The region was neutral at the root.
        let root = position.state().expect("a state");
        for pair in numbers(value(&text, "region")).chunks(2) {
            let cell = usize::from(pair[1] as u8) * SIZE + usize::from(pair[0] as u8);
            assert!(!root.owned(0).test(cell) && !root.owned(1).test(cell));
        }
        // Every training of the line is in a half-turn's trains.
        let halves = text.split("\"half\":").nth(1).expect("half");
        let trains = value(&text, "trains");
        let all = numbers(trains);
        let in_halves: Vec<u32> = halves
            .split("\"trains\":")
            .skip(1)
            .flat_map(|rest| numbers(rest.split("],\"gold_after\"").next().expect("trains")))
            .collect();
        for train in all.chunks(3) {
            assert!(in_halves.windows(3).any(|w| w == train), "{text}");
        }
    }
    assert!(played > 0);
}

#[test]
fn bad_arguments_are_errors() {
    assert!(run(&[]).is_err());
    assert!(run(&["--turns".to_string()]).is_err());
    assert!(run(&["--nope".to_string()]).is_err());
}
