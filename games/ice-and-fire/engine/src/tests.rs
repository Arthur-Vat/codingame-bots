use cg_arena::referee::{Answer, Outcome as RefereeOutcome, Referee};
use cg_core::rng::Rng;
use ice_and_fire_referee::map::generate;
use ice_and_fire_referee::{IceAndFireReferee, League as RefereeLeague};

use super::*;

const LEAGUES: [League; 4] = [League::Wood3, League::Wood2, League::Wood1, League::Bronze];

fn referee_league(league: League) -> RefereeLeague {
    match league {
        League::Wood3 => RefereeLeague::Wood3,
        League::Wood2 => RefereeLeague::Wood2,
        League::Wood1 => RefereeLeague::Wood1,
        League::Bronze => RefereeLeague::Bronze,
    }
}

/// A map with only the cells in `open` (and the corner blocks of both HQs)
/// not void.
fn state_with_voids(open: &[(usize, usize)], league: League) -> State {
    let mut void = [true; CELLS];
    for y in 0..3 {
        for x in 0..3 {
            void[y * SIZE + x] = false;
            void[(SIZE - 1 - y) * SIZE + SIZE - 1 - x] = false;
        }
    }
    for &(x, y) in open {
        void[y * SIZE + x] = false;
    }
    State::new(&void, &[], league)
}

/// A referee and an engine state on the same map, played in lockstep with
/// random turns of the engine.
struct Pair {
    referee: IceAndFireReferee,
    state: State,
}

impl Pair {
    fn new(seed: u64, league: League) -> Pair {
        let map = generate(seed, referee_league(league));
        Pair {
            referee: IceAndFireReferee::from_map(map.clone(), referee_league(league)),
            state: State::new(&map.void, &map.mine_spots, league),
        }
    }

    fn step(&mut self, rng: &mut Rng) {
        let mut commands = Vec::new();
        self.state.random_turn(rng, &mut commands);
        let seat = self.state.to_act();
        let answer = Answer {
            seat,
            lines: vec![answer_line(&commands)],
        };
        self.referee.play(&[answer]).expect("a valid answer");
        self.state.play_turn(&commands);
    }

    fn initial(&self) -> String {
        self.referee.initial_input(0)
    }
}

/// What a bot could tell two states apart by, except the unit counter.
fn assert_same_position(read: &State, state: &State, context: &str) {
    let seat = state.to_act();
    assert_eq!(read.to_act(), seat, "{context}");
    assert_eq!(read.game_turn(), state.game_turn(), "{context}");
    for owner in 0..2 {
        assert_eq!(read.gold(owner), state.gold(owner), "{context}");
        assert_eq!(read.income(owner), state.income(owner), "{context}");
        assert_eq!(read.owned(owner), state.owned(owner), "{context}");
        assert_eq!(read.active(owner), state.active(owner), "{context}");
        assert_eq!(read.units(owner), state.units(owner), "{context}");
        assert_eq!(read.turn_input(owner), state.turn_input(owner), "{context}");
    }
    assert_eq!(read.mine, state.mine, "{context}");
    assert_eq!(read.tower, state.tower, "{context}");
    assert_eq!(read.level, state.level, "{context}");
    assert_eq!(read.movable, state.units(seat), "{context}");
    assert_eq!(
        state.movable & state.units(seat),
        state.units(seat),
        "{context}"
    );
    assert!(read.next_unit_id() <= state.next_unit_id(), "{context}");
    assert_eq!(read.initial_input(0), state.initial_input(0), "{context}");
}

#[test]
fn answer_line_joins_with_semicolons() {
    assert_eq!(answer_line(&[]), "WAIT");
    assert_eq!(answer_line(&[Command::Wait]), "WAIT");
    assert_eq!(
        answer_line(&[
            Command::Move { id: 3, x: 4, y: 5 },
            Command::Train {
                level: 2,
                x: 0,
                y: 11
            },
            Command::BuildMine { x: 1, y: 0 },
            Command::BuildTower { x: 2, y: 2 },
        ]),
        "MOVE 3 4 5;TRAIN 2 0 11;BUILD MINE 1 0;BUILD TOWER 2 2"
    );
    assert!(!answer_line(&[Command::Wait, Command::Wait]).ends_with(';'));
}

#[test]
fn commands_have_the_texts_of_the_protocol() {
    assert_eq!(Command::Move { id: 3, x: 4, y: 5 }.to_text(), "MOVE 3 4 5");
    assert_eq!(
        Command::Train {
            level: 1,
            x: 1,
            y: 0
        }
        .to_text(),
        "TRAIN 1 1 0"
    );
    assert_eq!(
        Command::BuildMine { x: 9, y: 8 }.to_text(),
        "BUILD MINE 9 8"
    );
    assert_eq!(
        Command::BuildTower { x: 7, y: 6 }.to_text(),
        "BUILD TOWER 7 6"
    );
    assert_eq!(Command::Wait.to_text(), "WAIT");
}

#[test]
fn read_rebuilds_the_state_a_referee_sent_to_either_seat() {
    let mut rng = Rng::new(5);
    let mut compared = 0;
    for league in LEAGUES {
        for seed in 0..40 {
            let mut pair = Pair::new(seed, league);
            while pair.referee.outcome().is_none() {
                let seat = pair.state.to_act();
                let read = State::read(
                    &pair.initial(),
                    &pair.referee.turn_input(seat),
                    league,
                    pair.referee.game_turn(),
                )
                .unwrap_or_else(|error| panic!("{seed} {league:?}: {error}"));
                assert_same_position(&read, &pair.state, &format!("{seed} {league:?}"));
                compared += 1;
                pair.step(&mut rng);
            }
        }
    }
    assert!(compared > 4_000);
}

#[test]
fn the_trusted_words_give_the_state_read() {
    let mut rng = Rng::new(6);
    let mut compared = 0;
    for seed in 0..40 {
        let mut pair = Pair::new(seed, League::Bronze);
        while pair.referee.outcome().is_none() {
            let seat = pair.state.to_act();
            let (initial, turn) = (pair.initial(), pair.referee.turn_input(seat));
            let game_turn = pair.referee.game_turn();
            let read = State::read(&initial, &turn, League::Bronze, game_turn);
            let read = read.unwrap_or_else(|error| panic!("{seed}: {error}"));
            let mut words = turn.split_whitespace().map(str::to_string);
            let trusted = State::trusted(read.map.spots, game_turn, &mut words);
            assert_eq!(words.next(), None, "{seed}");
            assert_same_position(&trusted, &pair.state, &format!("{seed}"));
            assert_eq!(trusted.map.void, read.map.void, "{seed}");
            assert_eq!(trusted.map.spots, read.map.spots, "{seed}");
            assert_eq!(trusted.next_id, read.next_id, "{seed}");
            assert_eq!(trusted.unit_id, read.unit_id, "{seed}");
            assert_eq!(trusted.marked, read.marked, "{seed}");
            assert_eq!(trusted.income_exact, read.income_exact, "{seed}");
            compared += 1;
            pair.step(&mut rng);
        }
    }
    assert!(compared > 1_000, "{compared}");
}

#[test]
fn a_state_read_plays_on_like_the_original() {
    let mut rng = Rng::new(6);
    for seed in 0..30 {
        let mut pair = Pair::new(seed, League::Bronze);
        for _ in 0..40 {
            pair.step(&mut rng);
        }
        if pair.referee.outcome().is_some() {
            continue;
        }
        let mut read = State::read(
            &pair.initial(),
            &pair.referee.turn_input(pair.state.to_act()),
            League::Bronze,
            pair.referee.game_turn(),
        )
        .unwrap();
        // The same commands on both give the same inputs (ids differ only in
        // the counter, which neither input shows).
        let mut commands = Vec::new();
        for _ in 0..20 {
            read.random_turn(&mut rng, &mut commands);
            pair.state.play_turn(&commands);
            read.play_turn(&commands);
            for seat in 0..2 {
                assert_eq!(read.turn_input(seat), pair.state.turn_input(seat), "{seed}");
            }
            if read.outcome().is_some() {
                break;
            }
        }
        assert_eq!(read.outcome(), pair.state.outcome(), "{seed}");
    }
}

fn valid_turn_input() -> (String, String) {
    let mut rng = Rng::new(9);
    let mut pair = Pair::new(3, League::Bronze);
    for _ in 0..30 {
        pair.step(&mut rng);
    }
    (pair.initial(), pair.referee.turn_input(pair.state.to_act()))
}

#[test]
fn truncated_or_damaged_text_is_an_error_and_never_a_panic() {
    let (initial, turn) = valid_turn_input();
    let read = |initial: &str, turn: &str| State::read(initial, turn, League::Bronze, 1);
    assert!(read(&initial, &turn).is_ok());

    // Every whole-line prefix is missing something.
    let lines: Vec<&str> = turn.lines().collect();
    for count in 0..lines.len() {
        let prefix = lines[..count].join("\n");
        assert!(read(&initial, &prefix).is_err(), "{count} lines");
    }
    let initial_lines: Vec<&str> = initial.lines().collect();
    for count in 0..initial_lines.len() {
        let prefix = initial_lines[..count].join("\n");
        assert!(read(&prefix, &turn).is_err(), "{count} initial lines");
    }

    // Every byte prefix, and every byte replaced by garbage, is an error or
    // a state, not a panic.
    for end in 0..=turn.len() {
        let _ = read(&initial, &turn[..end]);
    }
    for end in 0..=initial.len() {
        let _ = read(&initial[..end], &turn);
    }
    for at in 0..turn.len() {
        for garbage in ["-", "9", "x", " ", "\n", "é"] {
            let mut damaged = turn.clone();
            damaged.replace_range(at..=at, garbage);
            let _ = read(&initial, &damaged);
        }
    }
}

#[test]
fn read_names_what_is_wrong() {
    let (initial, turn) = valid_turn_input();
    let read = |initial: &str, turn: &str| State::read(initial, turn, League::Bronze, 1);
    assert!(read("", &turn).unwrap_err().contains("mine spot count"));
    assert!(read(&initial, "").unwrap_err().contains("gold"));
    assert!(read("7\n1 1\n", &turn).unwrap_err().contains("mine spot"));
    assert!(read("1\n12 0\n", &turn)
        .unwrap_err()
        .contains("off the map"));
    assert!(read("1\n-1 0\n", &turn)
        .unwrap_err()
        .contains("off the map"));
    assert!(read("1\n1 x\n", &turn)
        .unwrap_err()
        .contains("not an integer"));
    assert!(read("1000\n", &turn).unwrap_err().contains("out of range"));
    assert!(read(&format!("{initial}1 1\n"), &turn)
        .unwrap_err()
        .contains("extra"));
    assert!(read(&initial, &format!("{turn}0\n"))
        .unwrap_err()
        .contains("extra"));
    assert!(read(&initial, &turn.replacen('\n', " 1\n", 1)).is_err());
    assert!(read(&initial, &turn.replacen('O', "?", 1)).is_err());
    // A row is shorter.
    assert!(read(&initial, &turn.replacen('.', "", 1)).is_err());
}

/// The text of a turn for red, from a map and lists of buildings and units.
fn turn_text(map: [&str; 12], buildings: &[&str], units: &[&str]) -> String {
    let mut text = String::from("20\n5\n20\n5\n");
    for row in map {
        text.push_str(row);
        text.push('\n');
    }
    text.push_str(&format!("{}\n", buildings.len()));
    for line in buildings {
        text.push_str(line);
        text.push('\n');
    }
    text.push_str(&format!("{}\n", units.len()));
    for line in units {
        text.push_str(line);
        text.push('\n');
    }
    text
}

const OPEN_MAP: [&str; 12] = [
    "OO..........",
    "O...........",
    "............",
    "............",
    "............",
    "............",
    "............",
    "............",
    "............",
    "...........X",
    "..........XX",
    "........XXXX",
];

#[test]
fn read_checks_the_buildings_and_units() {
    let hqs = ["0 0 0 0", "1 0 11 11"];
    let read = |buildings: &[&str], units: &[&str]| {
        State::read(
            "0\n",
            &turn_text(OPEN_MAP, buildings, units),
            League::Bronze,
            1,
        )
    };
    assert!(read(&hqs, &[]).is_ok());
    assert!(read(&["1 0 11 11"], &[]).unwrap_err().contains("own HQ"));
    assert!(read(&["0 0 5 5"], &[]).is_err());
    assert!(read(&["0 0 11 11"], &[]).is_err());
    assert!(read(&["0 0 0 0", "1 0 0 0"], &[]).is_err());
    assert!(read(&["0 0 0 0", "0 3 1 0"], &[]).is_err());
    assert!(read(&["0 0 0 0", "0 1 5 5"], &[]).is_err());
    assert!(read(&["0 0 0 0", "0 1 1 0", "0 2 1 0"], &[]).is_err());
    assert!(read(&["0 0 0 0", "5 1 1 0"], &[]).is_err());
    assert!(read(&["0 0 0 0", "0 1 12 0"], &[]).is_err());
    assert!(read(&hqs, &["0 5 1 1 0"]).is_ok());
    assert!(read(&hqs, &["0 5 1 1 0", "0 6 1 1 0"]).is_err());
    assert!(read(&hqs, &["0 5 1 1 0", "0 5 1 0 1"]).is_err());
    assert!(read(&hqs, &["0 5 0 1 0"]).is_err());
    assert!(read(&hqs, &["0 5 4 1 0"]).is_err());
    assert!(read(&hqs, &["0 5 1 6 6"]).is_err());
    assert!(read(&hqs, &["2 5 1 1 0"]).is_err());
    assert!(read(&hqs, &["0 -5 1 1 0"]).is_err());
    assert!(read(&hqs, &["0 5 1 1"]).is_err());
}

#[test]
fn the_seat_comes_from_the_bots_own_hq() {
    let red = State::read(
        "0\n",
        &turn_text(OPEN_MAP, &["0 0 0 0", "1 0 11 11"], &[]),
        League::Bronze,
        7,
    )
    .unwrap();
    assert_eq!((red.to_act(), red.game_turn()), (0, 7));
    let blue_map = [
        "XX..........",
        "X...........",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "...........O",
        "..........OO",
        "........OOOO",
    ];
    let blue = State::read(
        "0\n",
        &turn_text(blue_map, &["1 0 0 0", "0 0 11 11"], &[]),
        League::Bronze,
        7,
    )
    .unwrap();
    assert_eq!(blue.to_act(), 1);
    assert_eq!(blue.gold(1), 20);
}

#[test]
fn the_unit_counter_follows_the_largest_id_seen() {
    let hqs = ["0 0 0 0", "1 0 11 11"];
    let read = |units: &[&str]| {
        State::read("0\n", &turn_text(OPEN_MAP, &hqs, units), League::Bronze, 1).unwrap()
    };
    assert_eq!(read(&[]).next_unit_id(), 1);
    let mut state = read(&["0 7 1 1 0", "1 42 1 10 11"]);
    assert_eq!(state.next_unit_id(), 43);
    assert!(state.apply(Command::Train {
        level: 1,
        x: 0,
        y: 2
    }));
    assert_eq!(state.next_unit_id(), 44);
    assert!(state.turn_input(0).contains("\n0 43 1 0 2\n"));
    // Ids may be large; the counter does not wrap.
    let state = read(&["0 2147483646 1 1 0"]);
    assert_eq!(state.next_unit_id(), 2_147_483_647);
    assert!(State::read(
        "0\n",
        &turn_text(OPEN_MAP, &hqs, &["0 4294967295 1 1 0"]),
        League::Bronze,
        1
    )
    .is_err());
}

#[test]
fn a_game_with_many_units_has_no_cap_to_overflow() {
    // Red owns and fills every cell it can: units on 130 cells.
    let rows: Vec<String> = (0..12)
        .map(|y| {
            (0..12)
                .map(|x| if x + y >= 20 { 'X' } else { 'O' })
                .collect()
        })
        .collect();
    let map: [&str; 12] = std::array::from_fn(|y| rows[y].as_str());
    let mut units = Vec::new();
    let mut id = 1;
    for y in 0..12 {
        for x in 0..12 {
            if x + y < 20 && (x, y) != (0, 0) {
                units.push(format!("0 {id} 1 {x} {y}"));
                id += 1;
            }
        }
    }
    let unit_lines: Vec<&str> = units.iter().map(String::as_str).collect();
    let text = turn_text(map, &["0 0 0 0", "1 0 11 11"], &unit_lines);
    let mut state = State::read("0\n", &text, League::Bronze, 1).unwrap();
    assert_eq!(state.unit_count(0), units.len());
    assert!(units.len() > 120);
    assert_eq!(state.military_power(0), 20 + 10 * units.len() as i64);
    for seat in 0..2 {
        let again = State::read("0\n", &state.turn_input(seat), League::Bronze, 1);
        assert!(again.is_ok() || seat == 1, "{:?}", again.err());
    }
    // Every unit on the move; no panic, and the counter keeps going.
    let mut rng = Rng::new(1);
    let mut commands = Vec::new();
    for _ in 0..4 {
        state.random_turn(&mut rng, &mut commands);
        state.play_turn(&commands);
    }
    assert!(state.unit_count(0) + state.unit_count(1) <= CELLS);
}

#[test]
fn a_game_that_runs_100_turns_ends_after_blues_hundredth() {
    for league in LEAGUES {
        let mut pair = Pair::new(1, league);
        for turn in 1..=200u32 {
            assert_eq!(pair.state.outcome(), None, "{league:?} turn {turn}");
            assert_eq!(pair.state.game_turn(), turn.div_ceil(2), "{league:?}");
            let answer = Answer {
                seat: pair.state.to_act(),
                lines: vec!["WAIT".to_string()],
            };
            pair.referee.play(&[answer]).unwrap();
            pair.state.play_turn(&[Command::Wait]);
        }
        let expected = pair.referee.outcome().map(|outcome| match outcome {
            RefereeOutcome::Win(seat) => Outcome::Win(seat),
            RefereeOutcome::Draw => Outcome::Draw,
        });
        assert!(expected.is_some());
        assert_eq!(pair.state.outcome(), expected, "{league:?}");
        assert_eq!(pair.state.game_turn(), 100);
        // Nothing happens once the game is over.
        let before = pair.state.turn_input(0);
        pair.state.play_turn(&[Command::Train {
            level: 1,
            x: 1,
            y: 0,
        }]);
        pair.state.end_turn();
        assert!(!pair.state.apply(Command::Train {
            level: 1,
            x: 1,
            y: 0
        }));
        assert_eq!(pair.state.turn_input(0), before);
    }
}

#[test]
fn equal_military_power_after_100_turns_is_a_draw() {
    // Both HQs walled in by void cells: nothing changes, and blue's extra
    // cell is the only difference, so make both equal by removing it.
    let mut void = [true; CELLS];
    for cell in [0, CELLS - 1] {
        void[cell] = false;
    }
    let mut state = State::new(&void, &[], League::Bronze);
    for _ in 0..200 {
        state.play_turn(&[]);
    }
    assert_eq!(state.outcome(), Some(Outcome::Draw));
    assert_eq!(state.military_power(0), state.military_power(1));
}

#[test]
fn a_wipe_out_kills_the_army_and_keeps_the_income_shown() {
    // Blue holds six cells, 60 gold of upkeep and no gold: at its start of
    // turn its income is 6 - 60, its gold would be below 0, and its units die.
    let map = [
        "OO..........",
        "O...........",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        ".........XXX",
        ".........XXX",
        ".........XXX",
    ];
    let mut text = turn_text(
        map,
        &["0 0 0 0", "1 0 11 11"],
        &["1 1 3 11 10", "1 2 3 10 11", "1 3 3 10 10"],
    );
    text = text.replacen("20\n5\n20\n5\n", "20\n5\n0\n-54\n", 1);
    let mut state = State::read("0\n", &text, League::Bronze, 1).unwrap();
    assert_eq!(state.military_power(1), 90);
    state.play_turn(&[]);
    assert_eq!(state.to_act(), 1);
    assert_eq!(state.unit_count(1), 0);
    assert_eq!(state.gold(1), 0);
    assert_eq!(state.income(1), 9 - 60);
    assert_eq!(state.military_power(1), 0);
    let input = state.turn_input(1);
    assert!(input.starts_with("0\n-51\n"), "{input}");
    assert!(input.ends_with("\n0\n"), "{input}");
}

#[test]
fn a_capture_that_cuts_territory_kills_the_units_there_at_their_owners_turn() {
    // Blue holds row 11 from x = 8, with a unit at its far end. Red's unit
    // takes (10, 11), which cuts (9, 11) and (8, 11) from the HQ.
    let map = [
        "OO..........",
        "O...........",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "............",
        "..........o.",
        "........XXXX",
    ];
    let text = turn_text(
        map,
        &["0 0 0 0", "1 0 11 11"],
        &["0 1 1 10 10", "1 2 1 8 11"],
    );
    let mut state = State::read("0\n", &text, League::Bronze, 1).unwrap();
    assert_eq!(state.unit_count(1), 1);
    assert!(state.apply(Command::Move {
        id: 1,
        x: 10,
        y: 11
    }));
    // The cut takes effect at once, the unit dies at blue's start of turn.
    assert_eq!(state.unit_count(1), 1);
    assert_eq!(state.active(1).count(), 1);
    // Blue's income at once: its HQ's cell, and no upkeep for the unit
    // left on a cell that is no longer active.
    assert_eq!(state.income(1), 1);
    state.end_turn();
    assert_eq!(state.to_act(), 1);
    assert_eq!(state.unit_count(1), 0);
    assert_eq!(state.income(1), 1);
}

#[test]
fn a_map_without_a_path_between_cells_still_plays() {
    // Only the two corner blocks are open: no path between the HQs.
    let mut state = state_with_voids(&[], League::Bronze);
    assert_eq!(state.map().distance(0, CELLS - 1), crate::map::NONE);
    let mut rng = Rng::new(3);
    let mut commands = Vec::new();
    for _ in 0..50 {
        state.random_turn(&mut rng, &mut commands);
        let mut replay = state.clone();
        for &command in &commands {
            assert!(replay.apply(command));
        }
        state.play_turn(&commands);
    }
    assert_eq!(state.outcome(), None);
}

#[test]
fn a_unit_does_not_move_toward_a_cell_it_has_no_path_to() {
    let mut state = state_with_voids(&[], League::Bronze);
    assert!(state.apply(Command::Train {
        level: 1,
        x: 1,
        y: 0
    }));
    state.end_turn();
    state.play_turn(&[]);
    assert_eq!(state.to_act(), 0);
    assert!(!state.apply(Command::Move {
        id: 1,
        x: 11,
        y: 11
    }));
    // A cell in its own block is reachable.
    assert!(state.apply(Command::Move { id: 1, x: 2, y: 2 }));
}

#[test]
fn an_hq_with_no_open_neighbour_has_no_command() {
    let mut void = [true; CELLS];
    for cell in [0, CELLS - 1] {
        void[cell] = false;
    }
    let mut state = State::new(&void, &[], League::Bronze);
    let mut rng = Rng::new(4);
    let mut commands = vec![Command::Wait];
    for _ in 0..10 {
        state.random_turn(&mut rng, &mut commands);
        assert!(commands.is_empty());
        assert_eq!(answer_line(&commands), "WAIT");
        state.play_turn(&commands);
    }
    assert!(!state.apply(Command::Train {
        level: 1,
        x: 1,
        y: 0
    }));
    // Both have 20 gold and an HQ, and earn 1 a turn: equal power.
    assert_eq!(state.random_playout(&mut rng), Outcome::Draw);
}

#[test]
fn a_command_that_fails_changes_nothing() {
    let mut rng = Rng::new(8);
    let mut failures = 0;
    for league in LEAGUES {
        for seed in 0..20 {
            let mut state = Pair::new(seed, league).state;
            let mut commands = Vec::new();
            while state.outcome().is_none() {
                state.random_turn(&mut rng, &mut commands);
                state.play_turn(&commands);
                for _ in 0..8 {
                    let command = match rng.below(4) {
                        0 => Command::Move {
                            id: rng.below(u64::from(state.next_unit_id()) + 2) as u32,
                            x: rng.below(14) as u8,
                            y: rng.below(14) as u8,
                        },
                        1 => Command::Train {
                            level: rng.below(5) as u8,
                            x: rng.below(14) as u8,
                            y: rng.below(14) as u8,
                        },
                        2 => Command::BuildMine {
                            x: rng.below(14) as u8,
                            y: rng.below(14) as u8,
                        },
                        _ => Command::BuildTower {
                            x: rng.below(14) as u8,
                            y: rng.below(14) as u8,
                        },
                    };
                    let before = state.clone();
                    if !state.apply(command) {
                        failures += 1;
                        for seat in 0..2 {
                            assert_eq!(state.turn_input(seat), before.turn_input(seat));
                        }
                        assert_eq!(state.movable, before.movable);
                        assert_eq!(state.outcome(), before.outcome());
                    } else {
                        state = before;
                    }
                }
            }
        }
    }
    assert!(failures > 1_000);
}

/// Each seat's income from its active cells, mines and units, as RULES.md
/// ("Income") gives it.
fn income_by_the_rules(state: &State, seat: usize) -> i64 {
    let active = state.active[seat];
    let units = active & state.units[seat];
    let mut income = i64::from(active.count()) + 4 * i64::from((active & state.mine).count());
    // Upkeep 1, 4 and 20 by level (RULES.md, "Income").
    for (level, upkeep) in [1, 4, 20].into_iter().enumerate() {
        income -= upkeep * i64::from((units & state.level[level]).count());
    }
    income
}

#[test]
fn both_incomes_are_those_of_the_rules_after_every_command() {
    // The engine recomputes only the mover's income after a command that
    // takes no cell of the opponent's (E126): both must still be those of
    // the rules after every command that succeeds, random or not.
    let mut rng = Rng::new(12);
    let mut commands = Vec::new();
    let mut checked = 0;
    for league in LEAGUES {
        for seed in 0..15 {
            let mut state = Pair::new(seed, league).state;
            while state.outcome().is_none() {
                state.random_turn(&mut rng, &mut commands);
                for &command in &commands {
                    assert!(state.apply(command));
                    for seat in 0..2 {
                        assert_eq!(state.income(seat), income_by_the_rules(&state, seat));
                    }
                    checked += 1;
                }
                for _ in 0..6 {
                    let command = match rng.below(3) {
                        0 => Command::Move {
                            id: rng.below(u64::from(state.next_unit_id()) + 2) as u32,
                            x: rng.below(12) as u8,
                            y: rng.below(12) as u8,
                        },
                        1 => Command::Train {
                            level: 1 + rng.below(3) as u8,
                            x: rng.below(12) as u8,
                            y: rng.below(12) as u8,
                        },
                        _ => Command::BuildMine {
                            x: rng.below(12) as u8,
                            y: rng.below(12) as u8,
                        },
                    };
                    if state.apply(command) {
                        for seat in 0..2 {
                            assert_eq!(state.income(seat), income_by_the_rules(&state, seat));
                        }
                        checked += 1;
                    }
                }
                state.end_turn();
            }
        }
    }
    assert!(checked > 10_000, "{checked} commands");
}

#[test]
fn random_turns_only_hold_commands_that_succeed() {
    let mut rng = Rng::new(10);
    let mut commands = Vec::new();
    let mut kinds = [0u32; 4];
    for league in LEAGUES {
        for seed in 0..30 {
            let mut state = Pair::new(seed, league).state;
            while state.outcome().is_none() {
                state.random_turn(&mut rng, &mut commands);
                let mut replay = state.clone();
                for &command in &commands {
                    assert!(replay.apply(command), "{seed} {league:?} {command:?}");
                    kinds[match command {
                        Command::Move { .. } => 0,
                        Command::Train { .. } => 1,
                        Command::BuildMine { .. } => 2,
                        Command::BuildTower { .. } => 3,
                        Command::Wait => unreachable!("random_turn never waits"),
                    }] += 1;
                }
                state.play_turn(&commands);
            }
        }
    }
    assert!(kinds.iter().all(|&count| count > 0), "{kinds:?}");
}

#[test]
fn an_unknown_or_foreign_move_is_dropped_but_a_trained_unit_cannot_move() {
    let text = turn_text(
        OPEN_MAP,
        &["0 0 0 0", "1 0 11 11"],
        &["0 5 1 1 0", "1 6 1 10 11"],
    );
    let mut state = State::read("0\n", &text, League::Bronze, 1).unwrap();
    let before = state.turn_input(0);
    // The opponent's unit, an unknown id, and the id the next unit will get.
    state.play_turn(&[
        Command::Move { id: 6, x: 9, y: 11 },
        Command::Move { id: 99, x: 5, y: 5 },
        Command::Train {
            level: 1,
            x: 0,
            y: 2,
        },
        Command::Move { id: 7, x: 5, y: 5 },
    ]);
    let after = state.turn_input(0);
    assert_ne!(before, after);
    assert!(after.contains("\n0 7 1 0 2\n"), "{after}");
    assert!(after.contains("\n1 6 1 10 11\n"), "{after}");
}

/// Red's turn on `OPEN_MAP` with (0, 1) a mine spot, 40 gold and the income 5
/// that the input shows (the cells really pay 3, so a recomputation shows).
fn red_with_a_mine_spot() -> State {
    let text = turn_text(OPEN_MAP, &["0 0 0 0", "1 0 11 11"], &[]).replacen(
        "20\n5\n20\n5\n",
        "40\n5\n20\n5\n",
        1,
    );
    let state = State::read("1\n0 1\n", &text, League::Bronze, 1).unwrap();
    assert_eq!((state.gold(0), state.income(0)), (40, 5));
    state
}

#[test]
fn incomes_are_recomputed_after_a_build() {
    let mut state = red_with_a_mine_spot();
    assert!(state.apply(Command::BuildMine { x: 0, y: 1 }));
    // Three active cells and a mine on an active one.
    assert_eq!(state.income(0), 3 + 4);
    assert_eq!(state.gold(0), 25);
}

#[test]
fn incomes_are_recomputed_after_a_training() {
    let mut state = red_with_a_mine_spot();
    // A level 2 unit on an active cell costs 4 a turn at once.
    assert!(state.apply(Command::Train {
        level: 2,
        x: 1,
        y: 0
    }));
    assert_eq!(state.income(0), 3 - 4);
    // Taking a neutral cell adds 1 and a level 1 unit's upkeep takes 1.
    assert!(state.apply(Command::Train {
        level: 1,
        x: 2,
        y: 0
    }));
    assert_eq!(state.income(0), 4 - 4 - 1);
}

#[test]
fn incomes_are_recomputed_after_a_move() {
    let text = turn_text(OPEN_MAP, &["0 0 0 0", "1 0 11 11"], &["0 5 1 1 0"]);
    let mut state = State::read("0\n", &text, League::Bronze, 1).unwrap();
    assert_eq!(state.income(0), 5);
    // The unit takes the neutral (2, 0): one more cell, same upkeep.
    assert!(state.apply(Command::Move { id: 5, x: 2, y: 0 }));
    assert_eq!(state.income(0), 4 - 1);
}

#[test]
fn gold_and_income_beyond_a_billion_are_refused() {
    let (initial, turn) = valid_turn_input();
    let read = |turn: &str| State::read(&initial, turn, League::Bronze, 1);
    for value in ["9223372036854775807", "-9223372036854775807", "1000000001"] {
        for line in 0..4 {
            let mut lines: Vec<&str> = turn.lines().collect();
            lines[line] = value;
            let error = read(&lines.join("\n")).unwrap_err();
            assert!(error.contains("out of range"), "{error}");
        }
    }
    // The bound itself is fine, and playing on from it does not overflow.
    let mut lines: Vec<&str> = turn.lines().collect();
    lines[0] = "1000000000";
    lines[2] = "1000000000";
    let mut state = read(&lines.join("\n")).unwrap();
    state.play_turn(&[]);
    state.play_turn(&[]);
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "has no mine spots")]
fn mine_spots_in_a_wood_league_are_refused_by_a_debug_build() {
    State::new(&[false; CELLS], &[(1, 0), (10, 11)], League::Wood2);
}

#[test]
fn accessors_show_units_and_buildings() {
    let buildings = ["0 0 0 0", "0 2 0 1", "1 0 11 11"];
    let text = turn_text(OPEN_MAP, &buildings, &["0 5 2 1 0"]);
    let state = State::read("1\n3 3\n", &text, League::Bronze, 1).unwrap();
    assert_eq!(state.unit_level(1), Some(2));
    assert_eq!(state.unit_id(1), Some(5));
    assert_eq!((state.unit_level(0), state.unit_id(0)), (None, None));
    assert_eq!(
        (state.unit_level(CELLS), state.unit_id(CELLS)),
        (None, None)
    );
    assert_eq!(state.towers(), Bits::cell(SIZE));
    assert!(state.mines().is_empty());
}

#[test]
fn marks_read_otherwise_are_flooded_again_as_before() {
    // E100: a position whose active cells are not those joined to its HQ
    // (as a doctored input could give) keeps them until a capture or its
    // next start of turn floods them from the HQs, as before; once marked,
    // the cells stay marked through captures and starts of turn.
    let mut state = State::new(&[false; CELLS], &[], League::Bronze);
    assert!(state.marked);
    let stray = 6 * SIZE + 6;
    state.own[0].set(stray);
    state.active[0].set(stray);
    state.marked = false;
    // A training next to red's HQ land: the stray cell is not joined to it.
    assert!(state.apply(Command::Train {
        level: 1,
        x: 1,
        y: 0
    }));
    assert_eq!(state.active[0], crate::state::flood(state.own[0], HQ[0]));
    assert!(!state.active[0].test(stray));
    state.end_turn();
    assert!(state.marked);
    assert_eq!(
        state.active,
        [
            crate::state::flood(state.own[0], HQ[0]),
            crate::state::flood(state.own[1], HQ[1])
        ]
    );
    // From a start of turn on, captures grow the marks.
    let mut rng = Rng::new(3);
    for _ in 0..40 {
        if state.outcome().is_some() {
            break;
        }
        let mut commands = Vec::new();
        state.random_turn(&mut rng, &mut commands);
        state.play_turn(&commands);
        assert_eq!(
            state.active,
            [
                crate::state::flood(state.own[0], HQ[0]),
                crate::state::flood(state.own[1], HQ[1])
            ]
        );
    }
}

#[test]
fn units_of_level_holds_the_units_of_that_level_after_every_command() {
    // E124: the search reads the units of a level as one bitboard between
    // the commands of a turn, so it must match each unit's level there too.
    let check = |state: &State, context: &str| {
        let units = state.units(0) | state.units(1);
        for level in 1..=3u8 {
            let mut expected = Bits::EMPTY;
            for cell in units.iter() {
                if state.unit_level(cell) == Some(level) {
                    expected.set(cell);
                }
            }
            assert_eq!(
                state.units_of_level(level),
                expected,
                "{context} level {level}"
            );
        }
    };
    let mut rng = Rng::new(124);
    let mut checked = 0;
    for league in LEAGUES {
        for seed in 0..20 {
            let mut state = Pair::new(seed, league).state;
            while state.outcome().is_none() {
                let mut commands = Vec::new();
                state.random_turn(&mut rng, &mut commands);
                for &command in &commands {
                    state.apply(command);
                    check(
                        &state,
                        &format!("{seed} {league:?} turn {}", state.game_turn()),
                    );
                    checked += 1;
                    if state.outcome().is_some() {
                        break;
                    }
                }
                state.end_turn();
                check(&state, &format!("{seed} {league:?} end of turn"));
            }
        }
    }
    assert!(checked > 5_000, "{checked} commands checked");
}

/// The cells `(x, y)` as a set.
fn cells_at(cells: &[(usize, usize)]) -> Bits {
    let mut bits = Bits::EMPTY;
    for &(x, y) in cells {
        bits.set(y * SIZE + x);
    }
    bits
}

#[test]
fn a_cell_splits_nothing_when_its_neighbours_stay_joined_around_it() {
    use crate::state::joined_around;
    let at = |x: usize, y: usize| y * SIZE + x;
    // A line: the middle cell joins its two ends.
    assert!(!joined_around(
        cells_at(&[(4, 5), (5, 5), (6, 5)]),
        at(5, 5)
    ));
    // A square: the corner's two neighbours stay joined by the third cell.
    assert!(joined_around(
        cells_at(&[(5, 5), (6, 5), (5, 6), (6, 6)]),
        at(5, 5)
    ));
    // A single neighbour, or none: nothing to split.
    assert!(joined_around(cells_at(&[(5, 5), (6, 5)]), at(5, 5)));
    assert!(joined_around(cells_at(&[(5, 5)]), at(5, 5)));
    // The cell in a full block.
    let block: Vec<_> = (4..7).flat_map(|x| (4..7).map(move |y| (x, y))).collect();
    assert!(joined_around(cells_at(&block), at(5, 5)));
    // The grid's corner: its two neighbours are joined only through (1, 1).
    assert!(!joined_around(
        cells_at(&[(0, 0), (1, 0), (0, 1)]),
        at(0, 0)
    ));
    assert!(joined_around(
        cells_at(&[(0, 0), (1, 0), (0, 1), (1, 1)]),
        at(0, 0)
    ));
    // A side neighbour and a corner touching only it: nothing to split.
    assert!(joined_around(cells_at(&[(5, 5), (5, 4), (6, 6)]), at(5, 5)));
    // Two arcs, each with a side neighbour: split.
    assert!(!joined_around(
        cells_at(&[(5, 5), (5, 4), (6, 4), (5, 6), (4, 6)]),
        at(5, 5)
    ));
}

/// [`crate::state::joined_around`] the plain way: the runs of `land` among
/// the eight cells walked round `cell`.
fn plain_joined_around(land: Bits, cell: usize) -> bool {
    const RING: [(i32, i32); 8] = [
        (0, -1),
        (1, -1),
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
        (-1, -1),
    ];
    let size = SIZE as i32;
    let (x, y) = ((cell % SIZE) as i32, (cell / SIZE) as i32);
    let held = RING.map(|(dx, dy)| {
        let (nx, ny) = (x + dx, y + dy);
        (0..size).contains(&nx) && (0..size).contains(&ny) && land.test((ny * size + nx) as usize)
    });
    let Some(start) = held.iter().position(|&on| !on) else {
        return true;
    };
    let mut sides = Vec::new();
    let mut in_run = false;
    for step in 1..=8 {
        let at = (start + step) % 8;
        if held[at] {
            if !in_run {
                sides.push(false);
            }
            if at % 2 == 0 {
                *sides.last_mut().unwrap() = true;
            }
        }
        in_run = held[at];
    }
    sides.iter().filter(|&&side| side).count() <= 1
}

#[test]
fn the_table_of_the_cells_around_agrees_with_walking_round_them() {
    use crate::state::joined_around;
    let size = SIZE as i32;
    for cell in 0..CELLS {
        let (x, y) = ((cell % SIZE) as i32, (cell / SIZE) as i32);
        let ring: Vec<usize> = (-1..=1)
            .flat_map(|dy| (-1..=1).map(move |dx| (x + dx, y + dy)))
            .filter(|&(nx, ny)| {
                (nx, ny) != (x, y) && (0..size).contains(&nx) && (0..size).contains(&ny)
            })
            .map(|(nx, ny)| (ny * size + nx) as usize)
            .collect();
        for held in 0..1u32 << ring.len() {
            // Also with every other cell of the map held, which counts for
            // nothing.
            for mut land in [Bits::EMPTY, Bits::ALL] {
                for (i, &next) in ring.iter().enumerate() {
                    if held >> i & 1 != 0 {
                        land.set(next);
                    } else {
                        land.clear(next);
                    }
                }
                land.set(cell);
                assert_eq!(
                    joined_around(land, cell),
                    plain_joined_around(land, cell),
                    "cell {cell}, around {held:b}"
                );
            }
        }
    }
}

#[test]
fn applying_and_ending_the_turn_is_each_command_then_the_end() {
    let mut rng = Rng::new(31);
    let mut commands = Vec::new();
    let mut checked = 0;
    for league in LEAGUES {
        for seed in 0..15 {
            let mut state = Pair::new(seed, league).state;
            while state.outcome().is_none() {
                state.random_turn(&mut rng, &mut commands);
                // Random commands too, most of them refused, among them.
                for _ in 0..4 {
                    let at = rng.below(commands.len() as u64 + 1) as usize;
                    let (x, y) = (rng.below(12) as u8, rng.below(12) as u8);
                    let command = match rng.below(3) {
                        0 => Command::Move {
                            id: rng.below(u64::from(state.next_unit_id()) + 2) as u32,
                            x,
                            y,
                        },
                        1 => Command::Train {
                            level: 1 + rng.below(3) as u8,
                            x,
                            y,
                        },
                        _ => Command::BuildMine { x, y },
                    };
                    commands.insert(at, command);
                }
                let mut one_by_one = state.clone();
                for &command in &commands {
                    one_by_one.apply(command);
                }
                one_by_one.end_turn();
                state.apply_and_end_turn(&commands);
                assert!(state.same_position(&one_by_one), "{seed} {league:?}");
                checked += 1;
            }
        }
    }
    assert!(checked > 1_000, "{checked} turns checked");
}

#[test]
fn a_cell_looked_at_alone_can_be_entered_as_on_the_whole_board() {
    let mut rng = Rng::new(53);
    let mut commands = Vec::new();
    let mut of = [0u32; 2];
    for league in LEAGUES {
        for seed in 0..5 {
            let mut state = Pair::new(seed, league).state;
            while state.outcome().is_none() {
                for seat in 0..2 {
                    let all = state.enterable_by_level(seat);
                    for (level, enterable) in (1..).zip(all) {
                        for cell in 0..CELLS {
                            let alone = state.can_enter(seat, level, cell);
                            assert_eq!(
                                alone,
                                enterable.test(cell),
                                "{league:?}, seed {seed}, seat {seat}, level {level}, cell {cell}"
                            );
                            of[usize::from(alone)] += 1;
                        }
                    }
                }
                state.random_turn(&mut rng, &mut commands);
                state.apply_and_end_turn(&commands);
            }
        }
    }
    assert!(of.iter().all(|&count| count > 100_000), "{of:?}");
}

#[test]
fn a_land_that_gains_and_loses_cells_is_the_land_flooded_again() {
    use crate::state::{flood, Land};
    let mut rng = Rng::new(59);
    let (mut gains, mut losses, mut splits) = (0, 0, 0);
    for walk in 0..200 {
        let hq = HQ[walk % 2];
        let own = Bits::cell(hq);
        let mut land = Land { own, active: own };
        for _ in 0..400 {
            // `gain` takes a cell next to an active one; `lose` any cell but
            // the HQ, joined to it or not. More gains than losses while the
            // land is small, so that it grows and winds.
            let near = land.active.neighbours().and_not(land.own);
            let lost = land.own.and_not(own);
            let gaining = rng.below(CELLS as u64) as u32 > land.own.count();
            let from = if gaining { near } else { lost };
            let Some(cell) = from
                .iter()
                .nth(rng.below(u64::from(from.count().max(1))) as usize)
            else {
                continue;
            };
            if gaining {
                land.gain(cell);
                gains += 1;
            } else {
                let before = land.active.count();
                land.lose(cell, hq);
                losses += 1;
                splits += u32::from(land.active.count() + 1 < before);
            }
            assert_eq!(land.active, flood(land.own, hq), "walk {walk}, cell {cell}");
        }
    }
    assert!(
        gains > 10_000 && losses > 10_000 && splits > 1_000,
        "{gains} {losses} {splits}"
    );
}

#[test]
fn a_move_steps_to_the_first_enterable_neighbour_nearest_its_target() {
    // `apply` goes to a neighbour aimed at without weighing the others: the
    // step must still be the plain one, the first neighbour in the seat's
    // order that is nearer to the target than any before it.
    let mut rng = Rng::new(47);
    let mut commands = Vec::new();
    let mut moved = 0;
    for league in LEAGUES {
        for seed in 0..5 {
            let mut state = Pair::new(seed, league).state;
            while state.outcome().is_none() {
                let seat = state.to_act();
                for from in state.movable_units().iter() {
                    let (id, level) = state.unit_at(from).unwrap();
                    for &next in &state.map().neighbours[seat][from] {
                        if usize::from(next) >= CELLS {
                            continue;
                        }
                        for target in [usize::from(next), rng.below(CELLS as u64) as usize] {
                            let mut best = state.map().distance(from, target);
                            let mut destination = None;
                            for &step in &state.map().neighbours[seat][from] {
                                let step = usize::from(step);
                                if step >= CELLS {
                                    break;
                                }
                                let distance = state.map().distance(step, target);
                                if distance < best && state.can_enter(seat, level, step) {
                                    best = distance;
                                    destination = Some(step);
                                }
                            }
                            let (x, y) = ((target % SIZE) as u8, (target / SIZE) as u8);
                            // The rules refuse a neighbour aimed at that
                            // cannot be entered, whatever else is near it.
                            if state.map().neighbours[seat][from].contains(&(target as u8))
                                && !state.can_enter(seat, level, target)
                            {
                                destination = None;
                            }
                            let mut after = state.clone();
                            let applied = after.apply(Command::Move { id, x, y });
                            if state.map().void.test(target) {
                                continue;
                            }
                            assert_eq!(applied, destination.is_some(), "{seed} {league:?}");
                            if let Some(destination) = destination {
                                assert_eq!(after.unit_id(destination), Some(id));
                                moved += 1;
                            }
                        }
                    }
                }
                state.random_turn(&mut rng, &mut commands);
                state.play_turn(&commands);
            }
        }
    }
    assert!(moved > 1_000, "{moved} moves");
}

#[test]
fn a_flood_holds_what_one_step_at_a_time_reaches() {
    use crate::state::flood;
    let mut rng = Rng::new(5);
    for case in 0..20_000 {
        // Land from sparse to dense, so that paths wind.
        let share = 1 + case % 9;
        let mut own = Bits::EMPTY;
        for cell in 0..CELLS {
            if rng.below(10) < share {
                own.set(cell);
            }
        }
        let hq = rng.below(CELLS as u64) as usize;
        let mut plain = own & Bits::cell(hq);
        loop {
            let next = (plain | plain.neighbours()) & own;
            if next == plain {
                break;
            }
            plain = next;
        }
        assert_eq!(flood(own, hq), plain, "case {case}");
    }
}

#[test]
fn applying_and_ending_the_turn_is_playing_the_turn() {
    // `play_turn` stops at the command that takes an HQ, and drops what the
    // rules drop on reading: the commands after a win must change nothing.
    let mut rng = Rng::new(31);
    let mut commands = Vec::new();
    let mut won_early = 0;
    for league in LEAGUES {
        for seed in 0..15 {
            let mut state = Pair::new(seed, league).state;
            while state.outcome().is_none() {
                state.random_turn(&mut rng, &mut commands);
                // Trainings all over the map, tried after the others.
                for cell in (0..CELLS).step_by(7) {
                    let (x, y) = ((cell % SIZE) as u8, (cell / SIZE) as u8);
                    commands.push(Command::Train { level: 1, x, y });
                }
                let mut played = state.clone();
                played.play_turn(&commands);
                state.apply_and_end_turn(&commands);
                assert!(state.same_position(&played), "{seed} {league:?}");
                won_early += u32::from((0..2).any(|seat| !state.owned(seat).test(HQ[seat])));
            }
        }
    }
    assert!(won_early > 10, "{won_early} games won by an HQ");
}

#[test]
fn a_start_that_keeps_only_pays_the_income() {
    let mut rng = Rng::new(31);
    let mut commands = Vec::new();
    let (mut kept, mut changed) = (0, 0);
    for league in LEAGUES {
        for seed in 0..15 {
            let mut state = Pair::new(seed, league).state;
            while state.outcome().is_none() {
                state.random_turn(&mut rng, &mut commands);
                let mut now = state.clone();
                for &command in &commands {
                    now.apply(command);
                    let other = 1 - now.to_act();
                    let last = other == 0 && now.game_turn() >= 100;
                    let paid = now.gold(other) + now.income(other);
                    // No start follows the end of the game, and a debt wipes
                    // the units whatever `start_keeps` says.
                    if now.outcome().is_some() || last || paid < 0 {
                        continue;
                    }
                    let mut next = now.clone();
                    next.end_turn();
                    let same = next.own == now.own
                        && next.active == now.active
                        && next.units == now.units
                        && next.income(other) == now.income(other)
                        && next.gold(other) == paid;
                    assert_eq!(now.start_keeps(other), same, "{seed} {league:?}");
                    kept += u32::from(same);
                    changed += u32::from(!same);
                }
                state.play_turn(&commands);
            }
        }
    }
    assert!(kept > 1_000 && changed > 100, "{kept} kept, {changed} not");
}

#[test]
fn a_start_does_not_keep_marks_or_an_income_read_otherwise() {
    let mut state = Pair::new(1, League::Bronze).state;
    assert!(state.start_keeps(1));
    state.income_exact[1] = false;
    assert!(!state.start_keeps(1));
    state.income_exact[1] = true;
    state.marked = false;
    assert!(!state.start_keeps(1));
}
