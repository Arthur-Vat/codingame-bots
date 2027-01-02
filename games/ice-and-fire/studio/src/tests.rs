use ice_and_fire_engine::League;

use super::*;

type Unit5 = (u64, u64, u64, u64, u64);

fn setup(seed: u64) -> GameSetup {
    GameSetup {
        seed,
        opening_plies: 0,
    }
}

fn turn(seat: usize, line: &str) -> Vec<RecordedAnswer> {
    vec![RecordedAnswer {
        seat,
        lines: vec![line.to_string()],
        ms: 0.0,
    }]
}

/// A game on the map of `seed` in which the seats in `policy` play the
/// bots' greedy policy and the others wait, up to the end of the game or
/// `limit` turns.
fn policy_game(seed: u64, policy: [bool; 2], limit: usize) -> Vec<Vec<RecordedAnswer>> {
    let mut referee = IceAndFireReferee::new(&setup(seed));
    let initial = referee.initial_input(0);
    let mut turns = Vec::new();
    while referee.outcome().is_none() && turns.len() < limit {
        let seat = referee.players_to_act()[0];
        let line = if policy[seat] {
            ice_and_fire_policy::answer(
                &initial,
                &referee.turn_input(seat),
                League::Bronze,
                referee.game_turn(),
            )
        } else {
            "WAIT".to_string()
        };
        let recorded = turn(seat, &line);
        referee
            .play(&[Answer {
                seat,
                lines: recorded[0].lines.clone(),
            }])
            .unwrap();
        turns.push(recorded);
    }
    turns
}

fn frames_of(seed: u64, turns: &[Vec<RecordedAnswer>]) -> Vec<Value> {
    IceAndFire.frames(&setup(seed), turns).unwrap()
}

/// The sorted keys of a JSON object.
fn keys(value: &Value) -> Vec<&str> {
    let mut keys: Vec<&str> = value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    keys
}

/// The units of a frame as `(id, owner, level, x, y)`.
fn unit_list(frame: &Value) -> Vec<Unit5> {
    frame["units"]
        .as_array()
        .unwrap()
        .iter()
        .map(|unit| {
            let get = |key: &str| unit[key].as_u64().unwrap();
            (get("id"), get("owner"), get("level"), get("x"), get("y"))
        })
        .collect()
}

/// A scripted game on seed 1: red trains a unit, blue waits, red moves the
/// unit.
fn scripted() -> Vec<Vec<RecordedAnswer>> {
    vec![
        turn(0, "TRAIN 1 1 0"),
        turn(1, "WAIT"),
        turn(0, "MOVE 1 2 0"),
    ]
}

#[test]
fn info_names_the_game() {
    let info = IceAndFire.info();
    assert_eq!(info.id, "ice-and-fire");
    assert_eq!(info.name, "A Code of Ice and Fire");
    assert_eq!(IceAndFire.opening_turns(&setup(1)), 0);
}

#[test]
fn a_game_of_no_turns_is_frame_zero() {
    let frames = frames_of(1, &[]);
    assert_eq!(frames.len(), 1);
    assert_eq!(frames[0]["last"], Value::Null);
}

#[test]
fn frame_zero_on_seed_one_is_the_start() {
    let start = &frames_of(1, &[])[0];
    assert_eq!(
        start["buildings"],
        json!([
            {"owner": 0, "kind": "hq", "x": 0, "y": 0},
            {"owner": 1, "kind": "hq", "x": 11, "y": 11},
        ])
    );
    assert_eq!(start["units"], json!([]));
    // Blue also owns the cell next to its HQ, (11, 10).
    assert_eq!(start["owner"][0][0], json!(0));
    assert_eq!(start["owner"][11][11], json!(1));
    assert_eq!(start["owner"][10][11], json!(1));
    assert_eq!(start["owner"][0][1], Value::Null);
    let owned = start["owner"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|row| row.as_array().unwrap())
        .filter(|cell| !cell.is_null())
        .count();
    assert_eq!(owned, 3);
    // The HQs and blue's extra cell are active.
    assert_eq!(start["active"][0][0], json!(true));
    assert_eq!(start["active"][10][11], json!(true));
    assert_eq!(start["active"][0][1], json!(false));
    assert_eq!(start["void"][0][3], json!(true));
    assert_eq!(start["void"][0][0], json!(false));
    // Each seat starts with 20 gold; red's start of turn has paid its income
    // of 1 already.
    assert_eq!(start["gold"], json!([21, 20]));
    assert_eq!(start["income"], json!([1, 2]));
    assert_eq!(start["military"], json!([21, 20]));
    assert_eq!(start["turn"], json!(1));
    assert_eq!(start["to_move"], json!(0));
    assert_eq!(start["last"], Value::Null);
    assert_eq!(start["result"], Value::Null);
    let spots = start["mine_spots"].as_array().unwrap();
    assert_eq!(spots.len(), 12);
    assert_eq!(spots[0], json!([1, 0]));
    assert_eq!(spots[11], json!([10, 11]));
}

#[test]
fn the_mine_spots_are_the_initial_inputs() {
    let game = IceAndFireReferee::new(&setup(7));
    let spots: Vec<Value> = mine_spots(&game)
        .iter()
        .map(|&(x, y)| json!([x, y]))
        .collect();
    assert_eq!(frames_of(7, &[])[0]["mine_spots"], json!(spots));
    assert!(game
        .initial_input(0)
        .starts_with(&format!("{}\n", spots.len())));
}

#[test]
fn a_frame_has_the_fields_of_the_format() {
    let frames = frames_of(1, &scripted());
    let fields = [
        "active",
        "buildings",
        "chance",
        "gold",
        "income",
        "last",
        "military",
        "mine_spots",
        "owner",
        "result",
        "steps",
        "to_move",
        "turn",
        "units",
        "void",
    ];
    for frame in &frames {
        assert_eq!(keys(frame), fields);
        for grid in ["void", "owner", "active"] {
            let rows = frame[grid].as_array().unwrap();
            assert_eq!(rows.len(), 12);
            assert!(rows.iter().all(|row| row.as_array().unwrap().len() == 12));
        }
    }
    assert_eq!(frames[0]["last"], Value::Null);
    for frame in &frames[1..] {
        assert_eq!(
            keys(&frame["last"]),
            ["answer", "built", "moved", "removed", "seat", "trained"]
        );
    }
    // The shapes of the entries.
    assert_eq!(
        keys(&frames[1]["last"]["trained"][0]),
        ["id", "level", "x", "y"]
    );
    assert_eq!(keys(&frames[3]["last"]["moved"][0]), ["from", "id", "to"]);
    assert_eq!(
        keys(&frames[3]["units"][0]),
        ["id", "level", "owner", "x", "y"]
    );
    assert_eq!(
        keys(&frames[3]["buildings"][0]),
        ["kind", "owner", "x", "y"]
    );
}

#[test]
fn a_wait_turn_changes_nothing_on_the_board() {
    let frames = frames_of(1, &[turn(0, "WAIT"), turn(1, "WAIT")]);
    assert_eq!(frames.len(), 3);
    assert_eq!(
        frames[1]["last"],
        json!({"seat": 0, "answer": "WAIT", "moved": [], "trained": [],
               "built": [], "removed": []})
    );
    assert_eq!(frames[1]["to_move"], json!(1));
    assert_eq!(frames[1]["turn"], json!(1));
    assert_eq!(frames[2]["last"]["seat"], json!(1));
    assert_eq!(frames[2]["to_move"], json!(0));
    assert_eq!(frames[2]["turn"], json!(2));
    assert_eq!(frames[2]["owner"], frames[0]["owner"]);
    assert_eq!(frames[2]["units"], json!([]));
}

#[test]
fn a_train_then_a_move_show_in_their_turns() {
    let frames = frames_of(1, &scripted());
    assert_eq!(frames.len(), 4);
    assert_eq!(
        frames[1]["last"],
        json!({"seat": 0, "answer": "TRAIN 1 1 0", "moved": [],
               "trained": [{"id": 1, "level": 1, "x": 1, "y": 0}],
               "built": [], "removed": []})
    );
    assert_eq!(unit_list(&frames[1]), [(1, 0, 1, 1, 0)]);
    assert_eq!(frames[1]["owner"][0][1], json!(0));
    assert_eq!(frames[2]["last"]["trained"], json!([]));
    assert_eq!(frames[2]["last"]["moved"], json!([]));
    assert_eq!(
        frames[3]["last"],
        json!({"seat": 0, "answer": "MOVE 1 2 0",
               "moved": [{"id": 1, "from": [1, 0], "to": [2, 0]}],
               "trained": [], "built": [], "removed": []})
    );
    assert_eq!(unit_list(&frames[3]), [(1, 0, 1, 2, 0)]);
    assert_eq!(frames[3]["owner"][0][2], json!(0));
}

#[test]
fn a_build_shows_as_built() {
    // Red takes the mine spot (1, 0) with a unit, steps off it, saves gold
    // while blue waits, then builds a mine there.
    let mut turns = vec![
        turn(0, "TRAIN 1 1 0"),
        turn(1, "WAIT"),
        turn(0, "MOVE 1 1 1"),
    ];
    for _ in 0..4 {
        turns.push(turn(1, "WAIT"));
        turns.push(turn(0, "WAIT"));
    }
    turns.push(turn(1, "WAIT"));
    turns.push(turn(0, "BUILD MINE 1 0;MSG hello"));
    let frames = frames_of(1, &turns);
    let before = &frames[frames.len() - 2];
    let after = frames.last().unwrap();
    assert_eq!(after["last"]["answer"], json!("BUILD MINE 1 0;MSG hello"));
    assert_eq!(
        after["last"]["built"],
        json!([{"kind": "mine", "x": 1, "y": 0}])
    );
    assert_eq!(
        after["buildings"],
        json!([
            {"owner": 0, "kind": "hq", "x": 0, "y": 0},
            {"owner": 0, "kind": "mine", "x": 1, "y": 0},
            {"owner": 1, "kind": "hq", "x": 11, "y": 11},
        ])
    );
    assert_eq!(before["last"]["built"], json!([]));
    assert_eq!(before["buildings"].as_array().unwrap().len(), 2);
}

#[test]
fn a_building_replaced_on_its_cell_is_built() {
    let empty = Position::read(&IceAndFireReferee::new(&setup(1)));
    let building = |owner, kind| Building {
        owner,
        kind,
        x: 3,
        y: 3,
    };
    let mut before = empty.clone();
    before.buildings.push(building(0, "mine"));
    let mut kept = empty.clone();
    kept.buildings.push(building(0, "mine"));
    let mut replaced = empty;
    replaced.buildings.push(building(1, "tower"));
    assert_eq!(last_json(0, "WAIT", &before, &kept)["built"], json!([]));
    assert_eq!(
        last_json(1, "WAIT", &before, &replaced)["built"],
        json!([{"kind": "tower", "x": 3, "y": 3}])
    );
}

/// `last` of `after` lists exactly the units that differ from `before`.
fn check_last_against_units(before: &Value, after: &Value) {
    let (before_units, after_units) = (unit_list(before), unit_list(after));
    let last = &after["last"];
    let ids = |key: &str| -> Vec<u64> {
        last[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|unit| unit["id"].as_u64().unwrap())
            .collect()
    };
    let old = |id: u64| before_units.iter().find(|unit| unit.0 == id);
    let new = |id: u64| after_units.iter().find(|unit| unit.0 == id);
    let trained: Vec<u64> = after_units
        .iter()
        .filter(|unit| old(unit.0).is_none())
        .map(|unit| unit.0)
        .collect();
    let moved: Vec<u64> = after_units
        .iter()
        .filter(|unit| old(unit.0).is_some_and(|old| (old.3, old.4) != (unit.3, unit.4)))
        .map(|unit| unit.0)
        .collect();
    let removed: Vec<u64> = before_units
        .iter()
        .filter(|unit| new(unit.0).is_none())
        .map(|unit| unit.0)
        .collect();
    assert_eq!(ids("trained"), trained);
    assert_eq!(ids("moved"), moved);
    assert_eq!(ids("removed"), removed);
    for gone in last["removed"].as_array().unwrap() {
        let id = gone["id"].as_u64().unwrap();
        let old = old(id).unwrap();
        let get = |key: &str| gone[key].as_u64().unwrap();
        assert_eq!((id, get("owner"), get("level"), get("x"), get("y")), *old);
    }
}

#[test]
fn units_that_are_killed_show_as_removed() {
    // Both seats play the policy: their units meet and kill each other.
    let turns = policy_game(2, [true, true], 400);
    let frames = frames_of(2, &turns);
    let mut removed = 0;
    for pair in frames.windows(2) {
        check_last_against_units(&pair[0], &pair[1]);
        removed += pair[1]["last"]["removed"].as_array().unwrap().len();
    }
    assert!(removed > 0, "the game has kills");
}

#[test]
fn a_game_won_by_hq_capture_ends_the_frames() {
    // Blue captures red's HQ on seed 1, red captures blue's on seed 2.
    for (seed, winner, (loser_x, loser_y)) in [(1, 1, (0, 0)), (2, 0, (11, 11))] {
        let turns = policy_game(seed, [true, true], 400);
        let frames = frames_of(seed, &turns);
        assert_eq!(frames.len(), 1 + turns.len());
        let (last, before) = frames.split_last().unwrap();
        assert_eq!(last["result"], json!({"winner": winner, "end": "hq"}));
        assert_eq!(last["to_move"], Value::Null);
        assert_eq!(last["owner"][loser_y][loser_x], json!(winner));
        assert_eq!(last["last"]["seat"], json!(winner));
        for frame in before {
            assert_eq!(frame["result"], Value::Null);
            assert!(frame["to_move"].is_u64());
        }
    }
}

#[test]
fn a_game_played_to_the_100th_turn_ends_by_military_power() {
    // Nobody does anything: 100 game turns, 200 answers.
    let turns = policy_game(1, [false, false], 1000);
    assert_eq!(turns.len(), 200);
    let frames = frames_of(1, &turns);
    assert_eq!(frames.len(), 201);
    // Blue's extra cell gives it the larger income, so the larger military
    // power.
    let last = &frames[200];
    assert_eq!(last["turn"], json!(100));
    assert_eq!(last["to_move"], Value::Null);
    assert_eq!(last["result"], json!({"winner": 1, "end": "turns"}));
    let military: Vec<i64> = last["military"]
        .as_array()
        .unwrap()
        .iter()
        .map(|power| power.as_i64().unwrap())
        .collect();
    assert!(military[1] > military[0]);
    // One answer earlier it is still going on.
    assert_eq!(frames[199]["to_move"], json!(1));
    assert_eq!(frames[199]["turn"], json!(100));
    assert_eq!(frames[199]["result"], Value::Null);
    // Nothing more can be played.
    let mut more = turns;
    more.push(turn(0, "WAIT"));
    assert_eq!(IceAndFire.frames(&setup(1), &more).unwrap_err().turn, 200);
}

#[test]
fn a_draw_has_no_winner_and_ends_by_turns() {
    let position = Position::read(&IceAndFireReferee::new(&setup(1)));
    assert_eq!(
        result_json(Outcome::Draw, &position),
        json!({"winner": null, "end": "turns"})
    );
    // The loser's HQ is still its own: the winner won on military power.
    assert_eq!(
        result_json(Outcome::Win(0), &position),
        json!({"winner": 0, "end": "turns"})
    );
}

#[test]
fn a_turn_the_referee_rejects_is_an_error_with_its_index() {
    let mut turns = scripted();
    turns.push(turn(1, "JUMP 3 4"));
    let error = IceAndFire.frames(&setup(1), &turns).unwrap_err();
    assert_eq!(error.turn, 3);
    assert_eq!(error.invalid.seat, 1);
    assert!(
        error.invalid.reason.contains("unrecognised command"),
        "{}",
        error.invalid.reason
    );
    // The turns before it are fine.
    assert_eq!(frames_of(1, &turns[..3]).len(), 4);
}

#[test]
fn the_frames_from_one_on_are_the_end_of_all_the_frames() {
    let turns = policy_game(3, [true, true], 60);
    let all = frames_of(3, &turns);
    for from in 0..=all.len() + 1 {
        assert_eq!(
            IceAndFire.frames_from(&setup(3), &turns, from).unwrap(),
            all[from.min(all.len())..],
            "from {from}"
        );
    }
    // The turns before the first frame asked for are judged all the same.
    let mut broken = turns;
    broken[1] = turn(0, "WAIT");
    let error = IceAndFire.frames_from(&setup(3), &broken, 50).unwrap_err();
    assert_eq!(error.turn, 1);
}

#[test]
fn turns_from_the_wrong_seats_are_errors() {
    let frames = |turns: &[Vec<RecordedAnswer>]| IceAndFire.frames(&setup(1), turns);
    // Blue cannot start.
    assert_eq!(frames(&[turn(1, "WAIT")]).unwrap_err().turn, 0);
    // Red cannot play twice in a row.
    assert_eq!(
        frames(&[turn(0, "WAIT"), turn(0, "WAIT")])
            .unwrap_err()
            .turn,
        1
    );
    // A turn needs exactly one answer.
    assert_eq!(frames(&[Vec::new()]).unwrap_err().turn, 0);
    let both = vec![turn(0, "WAIT")[0].clone(), turn(1, "WAIT")[0].clone()];
    assert_eq!(frames(&[both]).unwrap_err().turn, 0);
}

#[test]
fn odd_answers_never_panic() {
    let lines = [
        "",
        " ",
        ";",
        ";;WAIT;;",
        "MOVE",
        "MOVE 1 2",
        "MOVE -1 0 0",
        "MOVE 99999999999999999999 0 0",
        "MOVE 1 99 99",
        "TRAIN 4 0 1",
        "TRAIN 1 0 0",
        "BUILD TOWER 0 1",
        "BUILD MINE 11 11",
        "TRAIN 1 1 0;TRAIN 1 1 0;TRAIN 1 1 0",
        "wait",
        "\u{0}\u{1f980}",
    ];
    for line in lines {
        match IceAndFire.frames(&setup(1), &[turn(0, line)]) {
            Ok(frames) => assert_eq!(frames.len(), 2, "{line:?}"),
            Err(error) => assert_eq!(error.turn, 0, "{line:?}"),
        }
    }
    // An answer without lines is an empty answer line, which the referee
    // does not recognise.
    let no_lines = vec![RecordedAnswer {
        seat: 0,
        lines: Vec::new(),
        ms: 0.0,
    }];
    assert_eq!(
        IceAndFire.frames(&setup(1), &[no_lines]).unwrap_err().turn,
        0
    );
}

#[test]
fn the_frames_are_deterministic_for_a_seed() {
    let turns = policy_game(5, [true, true], 60);
    let first = frames_of(5, &turns);
    assert_eq!(first, frames_of(5, &turns));
    assert_eq!(first.len(), 1 + turns.len());
    assert_ne!(first[0], frames_of(6, &[])[0]);
    // A prefix of the turns gives the prefix of the frames.
    assert_eq!(frames_of(5, &turns[..10])[..], first[..11]);
}

#[test]
fn humans_play_with_free_turns_and_no_listed_moves() {
    assert!(IceAndFire.human_play());
    assert!(IceAndFire.free_turns());
    for seat in 0..2 {
        assert!(IceAndFire
            .human_moves(&setup(1), &[], seat)
            .unwrap()
            .is_empty());
        assert!(IceAndFire
            .human_moves(&setup(1), &scripted(), seat)
            .unwrap()
            .is_empty());
    }
    // Broken turns are still an error.
    let error = IceAndFire
        .human_moves(&setup(1), &[turn(1, "WAIT")], 0)
        .unwrap_err();
    assert_eq!(error.turn, 0);
}

/// A non-void neighbour of red's HQ, in frame 0 of `seed`.
fn step_from_red_hq(seed: u64) -> (usize, usize) {
    let frame = &frames_of(seed, &[])[0];
    [(1usize, 0usize), (0, 1)]
        .into_iter()
        .find(|&(x, y)| frame["void"][y][x] == json!(false))
        .expect("red's HQ has a neighbour")
}

fn commands_of(preview: &Value) -> Vec<(String, bool, Option<String>)> {
    preview["commands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|command| {
            (
                command["text"].as_str().unwrap().to_string(),
                command["ok"].as_bool().unwrap(),
                command["reason"].as_str().map(str::to_string),
            )
        })
        .collect()
}

#[test]
fn a_preview_shows_the_position_after_the_commands_before_the_turn_ends() {
    let (x, y) = step_from_red_hq(1);
    let start = &frames_of(1, &[])[0];
    let gold = start["gold"][0].as_i64().unwrap();
    let answer = format!("TRAIN 1 {x} {y};WAIT");
    let preview = IceAndFire.preview(&setup(1), &[], 0, &answer).unwrap();
    assert_eq!(
        commands_of(&preview),
        vec![
            (format!("TRAIN 1 {x} {y}"), true, None),
            ("WAIT".to_string(), true, None)
        ]
    );
    let frame = &preview["frame"];
    assert_eq!(frame["to_move"], json!(0), "the turn did not end");
    assert_eq!(frame["turn"], start["turn"]);
    assert_eq!(frame["gold"], json!([gold - 10, start["gold"][1]]));
    assert_eq!(frame["units"].as_array().unwrap().len(), 1);
    assert_eq!(frame["owner"][y][x], json!(0));
    assert_eq!(frame["last"]["seat"], json!(0));
    assert_eq!(frame["last"]["answer"], json!(answer));
    assert_eq!(
        frame["last"]["trained"],
        json!([{ "id": 1, "level": 1, "x": x, "y": y }])
    );
    // The preview does not play: the same position again gives the same answer.
    assert_eq!(
        preview,
        IceAndFire.preview(&setup(1), &[], 0, &answer).unwrap()
    );
    // A preview of what the answer would play ends up where the game does,
    // for the cells and the buildings.
    let played = frames_of(1, &[turn(0, &answer)]);
    for key in ["owner", "active", "buildings"] {
        assert_eq!(frame[key], played[1][key], "{key}");
    }
}

#[test]
fn a_preview_gives_the_reason_of_a_command_the_rules_ignore() {
    let (x, y) = step_from_red_hq(1);
    let answer = format!("TRAIN 3 {x} {y};TRAIN 1 {x} {y};MOVE 9 5 5;BUILD MINE 5 5");
    let preview = IceAndFire.preview(&setup(1), &[], 0, &answer).unwrap();
    let commands = commands_of(&preview);
    let gold = frames_of(1, &[])[0]["gold"][0].as_i64().unwrap();
    assert_eq!(
        commands[0],
        (
            format!("TRAIN 3 {x} {y}"),
            false,
            Some(format!("needs 30 gold, {gold} left"))
        )
    );
    assert!(commands[1].1);
    assert!(!commands[2].1);
    assert_eq!(commands[2].2.as_deref(), Some("you have no unit 9"));
    assert!(!commands[3].1);
    assert_eq!(
        commands[3].2.as_deref(),
        Some("the cell is not on or next to your active land")
    );
    // The refused commands changed nothing: one unit, one price.
    assert_eq!(preview["frame"]["units"].as_array().unwrap().len(), 1);
    assert_eq!(preview["frame"]["gold"][0], json!(gold - 10));
}

#[test]
fn a_preview_shows_the_land_a_move_cuts_off() {
    // Over bot games, find a turn whose commands cut enemy land off: more
    // cells that have an owner but are not active after than before.
    let cut = |frame: &Value, seat: usize| -> usize {
        let (owner, active) = (&frame["owner"], &frame["active"]);
        (0..SIZE)
            .flat_map(|y| (0..SIZE).map(move |x| (x, y)))
            .filter(|&(x, y)| owner[y][x] == json!(seat) && active[y][x] == json!(false))
            .count()
    };
    let mut found = false;
    'seeds: for seed in 1..=30 {
        let turns = policy_game(seed, [true, true], 120);
        let frames = frames_of(seed, &turns);
        for (index, played) in turns.iter().enumerate() {
            let seat = played[0].seat;
            let answer = &played[0].lines[0];
            let preview = IceAndFire
                .preview(&setup(seed), &turns[..index], seat, answer)
                .unwrap();
            let (before, after) = (&frames[index], &preview["frame"]);
            // What the game's frame shows for the cells is what the preview did.
            assert_eq!(after["owner"], frames[index + 1]["owner"], "seed {seed}");
            assert_eq!(after["active"], frames[index + 1]["active"], "seed {seed}");
            if cut(after, 1 - seat) > cut(before, 1 - seat) {
                found = true;
                break 'seeds;
            }
        }
    }
    assert!(found, "no bot game cuts land off in the first 30 seeds");
}

#[test]
fn a_preview_refuses_another_seat_a_finished_game_and_a_broken_record() {
    let not_allowed = |result: Result<Value, PreviewError>| match result {
        Err(PreviewError::NotAllowed(message)) => message,
        other => panic!("not refused as expected: {other:?}"),
    };
    assert_eq!(
        not_allowed(IceAndFire.preview(&setup(1), &[], 1, "WAIT")),
        "it is not seat 1's turn"
    );
    assert_eq!(
        not_allowed(IceAndFire.preview(&setup(1), &[turn(0, "WAIT")], 0, "WAIT")),
        "it is not seat 0's turn"
    );
    let over = policy_game(2, [true, true], 400);
    assert!(
        IceAndFire.frames(&setup(2), &over).unwrap().last().unwrap()["result"].is_object(),
        "the game ends"
    );
    for seat in 0..2 {
        assert_eq!(
            not_allowed(IceAndFire.preview(&setup(2), &over, seat, "WAIT")),
            "the game is over"
        );
    }
    match IceAndFire.preview(&setup(1), &[turn(1, "WAIT")], 0, "WAIT") {
        Err(PreviewError::Broken(error)) => assert_eq!(error.turn, 0),
        other => panic!("not a broken record: {other:?}"),
    }
    match IceAndFire.preview(&setup(1), &[], 0, "TRAIN 1 1 0;DANCE") {
        Err(PreviewError::BadAnswer(message)) => {
            assert_eq!(message, "unrecognised command \"DANCE\"");
        }
        other => panic!("not a bad answer: {other:?}"),
    }
}

#[test]
fn the_referee_of_the_adapter_is_the_bronze_one() {
    let from_adapter = IceAndFire.new_referee(&setup(3));
    let bronze = IceAndFireReferee::new(&setup(3));
    assert_eq!(from_adapter.initial_input(0), bronze.initial_input(0));
    assert_eq!(from_adapter.turn_input(0), bronze.turn_input(0));
}

/// `frame` with `step` carried out, as a reader of the format rebuilds it.
fn after_step(frame: &Value, step: &Value) -> Value {
    let mut next = frame.clone();
    for cell in step["cells"].as_array().unwrap() {
        let (x, y) = (cell[0].as_u64().unwrap(), cell[1].as_u64().unwrap());
        next["owner"][y as usize][x as usize] = cell[2].clone();
        next["active"][y as usize][x as usize] = cell[3].clone();
    }
    let has = |list: &Value, item: &Value| list.as_array().unwrap().contains(item);
    let units = next["units"].as_array_mut().unwrap();
    units.retain(|unit| {
        let changed = step["units"].as_array().unwrap();
        !has(&step["gone"], &unit["id"]) && !changed.iter().any(|new| new["id"] == unit["id"])
    });
    units.extend(step["units"].as_array().unwrap().iter().cloned());
    units.sort_by_key(|unit| unit["id"].as_u64());
    let buildings = next["buildings"].as_array_mut().unwrap();
    buildings.retain(|b| !has(&step["razed"], &json!([b["x"], b["y"]])));
    buildings.extend(step["built"].as_array().unwrap().iter().cloned());
    buildings.sort_by_key(|b| (b["y"].as_u64(), b["x"].as_u64()));
    for key in ["gold", "income", "military"] {
        next[key] = step[key].clone();
    }
    next
}

/// The keys of a frame that a step changes.
const STEPPED: [&str; 7] = [
    "owner",
    "active",
    "units",
    "buildings",
    "gold",
    "income",
    "military",
];

/// The texts of a frame's steps.
fn step_texts(frame: &Value) -> Vec<&str> {
    let steps = frame["steps"].as_array().unwrap();
    steps.iter().map(|s| s["text"].as_str().unwrap()).collect()
}

#[test]
fn each_step_rebuilds_the_position_after_its_command() {
    let (mut several, mut ended_apart, mut gone, mut razed) = (0, 0, 0, 0);
    for seed in 1..=8 {
        let turns = policy_game(seed, [true, true], 400);
        let frames = frames_of(seed, &turns);
        assert_eq!(frames[0]["steps"], json!([]));
        let mut game = IceAndFireReferee::new(&setup(seed));
        for (index, played) in turns.iter().enumerate() {
            let (seat, line) = (played[0].seat, &played[0].lines[0]);
            let (before, after) = (&frames[index], &frames[index + 1]);
            let steps = after["steps"].as_array().unwrap();
            let mut left = steps.iter().peekable();
            let mut position = before.clone();
            // The whole line cut after each command, on a new clone each time.
            let commands: Vec<&str> = line.split(';').collect();
            for k in 1..=commands.len() {
                let mut cut = game.clone();
                cut.run_answer(seat, &commands[..k].join(";")).unwrap();
                let real = frame(
                    &cut,
                    &Position::read(&cut),
                    &[],
                    Value::Null,
                    Vec::new(),
                    None,
                );
                if STEPPED.iter().any(|&key| real[key] != position[key]) {
                    let step = left.next().expect("a command that changes something");
                    assert_eq!(step["text"], json!(commands[k - 1].trim()));
                    position = after_step(&position, step);
                    gone += step["gone"].as_array().unwrap().len();
                    razed += step["razed"].as_array().unwrap().len();
                }
                for key in STEPPED {
                    assert_eq!(position[key], real[key], "seed {seed}, turn {index}, {key}");
                }
            }
            assert!(left.next().is_none(), "a step for each change and no more");
            several += usize::from(steps.len() > 1);

            // The end of the turn pays the next seat and kills its cut-off
            // units; it changes nothing else.
            let next = 1 - seat;
            for key in ["owner", "active", "buildings"] {
                assert_eq!(
                    position[key], after[key],
                    "seed {seed}, turn {index}, {key}"
                );
            }
            assert_eq!(position["gold"][seat], after["gold"][seat]);
            for unit in position["units"].as_array().unwrap() {
                if !after["units"].as_array().unwrap().contains(unit) {
                    ended_apart += 1;
                    assert_eq!(unit["owner"], json!(next));
                }
            }
            assert!(after["units"]
                .as_array()
                .unwrap()
                .iter()
                .all(|unit| position["units"].as_array().unwrap().contains(unit)));
            game.play(&answers_of(played)).unwrap();
        }
    }
    // The games show every case.
    assert!(several > 0 && ended_apart > 0 && gone > 0 && razed > 0);
}

#[test]
fn a_step_has_the_fields_of_the_format() {
    let frames = frames_of(1, &scripted());
    assert_eq!(
        frames[1]["steps"],
        json!([{
            "text": "TRAIN 1 1 0",
            "cells": [[1, 0, 0, true]],
            "gone": [],
            "units": [{"id": 1, "owner": 0, "level": 1, "x": 1, "y": 0}],
            "razed": [],
            "built": [],
            "gold": [11, 20],
            "income": [1, 2],
            "military": [21, 20],
        }])
    );
}

#[test]
fn the_chance_is_red_s_from_the_start_to_the_result() {
    let chance_of = |value: &Value| value["chance"].as_f64().unwrap();
    let mut wins = [0, 0];
    for seed in 1..=6 {
        // One side waits, so that the other takes its HQ.
        let winner = seed as usize % 2;
        let turns = policy_game(seed, [winner == 0, winner == 1], 400);
        let frames = IceAndFire.frames_once_over(&setup(seed), &turns).unwrap();
        let (last, played) = frames.split_last().unwrap();
        assert_eq!(last["result"]["winner"], json!(winner), "seed {seed}");
        wins[winner] += 1;
        assert_eq!(chance_of(last), if winner == 0 { 1.0 } else { 0.0 });
        // An even start; near the end the networks know who wins.
        assert_eq!(chance_of(&frames[0]), 0.5, "seed {seed}");
        let before = chance_of(played.last().unwrap());
        let ahead = if winner == 0 { before } else { 1.0 - before };
        assert!(ahead > 0.9, "seed {seed}: {ahead}");
        for frame in &frames {
            // In thousandths, and one a turn: its actions have none.
            let thousandths = chance_of(frame) * 1000.0;
            assert!((thousandths - thousandths.round()).abs() < 1e-9);
            for step in frame["steps"].as_array().unwrap() {
                assert!(step.get("chance").is_none(), "seed {seed}");
            }
        }
    }
    assert_eq!(wins, [3, 3]);
}

/// Both positions of a turn have the same winner, so the side to act has half of the
/// chances on average. Else the bar goes back and forth at each player's turn. The
/// policy's games show it in turns 1 to 3, the bots' up to turn 7. When new networks
/// break this test, look at how long they favour one side: `LEVELLED` may need to change.
#[test]
fn the_chance_favours_neither_side_to_act_in_the_first_turns() {
    const TURNS: usize = 7;
    const GAMES: u64 = 40;
    let (mut sums, mut moved) = ([0.0; TURNS], 0.0);
    for seed in 1..=GAMES {
        let turns = policy_game(seed, [true, true], 2 * TURNS);
        let frames = IceAndFire.frames_once_over(&setup(seed), &turns).unwrap();
        let red: Vec<f64> = frames
            .iter()
            .map(|frame| frame["chance"].as_f64().unwrap())
            .collect();
        for (sum, both) in sums.iter_mut().zip(red.chunks_exact(2)) {
            *sum += (both[0] + 1.0 - both[1]) / 2.0;
        }
        let moves = red[..7].windows(2).map(|two| (two[0] - two[1]).abs());
        moved += moves.sum::<f64>() / 6.0;
    }
    let means = sums.map(|sum| sum / GAMES as f64);
    assert!(
        means.iter().all(|mean| (mean - 0.5).abs() < 0.03),
        "{means:?}"
    );
    let moved = moved / GAMES as f64;
    assert!(moved < 0.04, "{moved} a turn in turns 1 to 3");
}

/// The frames from one on are those of the whole game.
#[test]
fn the_chances_do_not_depend_on_the_first_frame_asked() {
    let turns = policy_game(3, [true, true], 20);
    let of = |from| IceAndFire.frames_of(&setup(3), &turns, from, true).unwrap();
    let all = of(0);
    assert_eq!(all.len(), 21);
    for from in [1, 2, 3, 13, 15, 16, 20] {
        assert_eq!(of(from), all[from..], "from {from}");
    }
}

#[test]
fn nobody_is_told_the_chances_while_playing() {
    // The frames of a game that is over are those of the game played, and the chances.
    let turns = scripted();
    let mut over = IceAndFire.frames_once_over(&setup(1), &turns).unwrap();
    assert!(over.len() > 1);
    for frame in &mut over {
        assert!(frame["chance"].take().is_f64());
    }
    assert_eq!(frames_of(1, &turns), over);
    let preview = IceAndFire
        .preview(&setup(1), &[], 0, "TRAIN 1 1 0")
        .unwrap();
    assert_eq!(preview["frame"]["chance"], Value::Null);
}

#[test]
fn refused_and_idle_commands_give_no_step() {
    let line = " WAIT ;TRAIN 3 1 0;MSG hi; TRAIN 1 1 0 ;MOVE 9 5 5;WAIT;";
    let frames = frames_of(1, &[turn(0, line), turn(1, "WAIT"), turn(0, "MSG a;WAIT")]);
    assert_eq!(step_texts(&frames[1]), ["TRAIN 1 1 0"]);
    assert_eq!(frames[2]["steps"], json!([]));
    assert_eq!(frames[3]["steps"], json!([]));
    // Neither does a preview list steps: it lists its commands.
    let preview = IceAndFire.preview(&setup(1), &[], 0, line).unwrap();
    assert_eq!(preview["frame"]["steps"], json!([]));
}

#[test]
fn the_step_that_takes_the_hq_is_the_turn_s_last() {
    let turns = policy_game(2, [true, true], 400);
    let frames = frames_of(2, &turns);
    let (last, before) = frames.split_last().unwrap();
    assert_eq!(last["result"]["end"], json!("hq"));
    let steps = last["steps"].as_array().unwrap();
    let position = steps
        .iter()
        .fold(before.last().unwrap().clone(), |p, s| after_step(&p, s));
    for key in STEPPED {
        assert_eq!(position[key], last[key], "{key}");
    }
    let taken = &steps.last().unwrap()["cells"];
    assert!(taken
        .as_array()
        .unwrap()
        .iter()
        .any(|cell| cell[0] == json!(11) && cell[1] == json!(11) && cell[2] == json!(0)));
}

/// The strings of a preview's list, sorted.
fn sorted_commands(preview: &Value, key: &str) -> Vec<String> {
    let mut commands: Vec<String> = preview[key]
        .as_array()
        .unwrap()
        .iter()
        .map(|command| command.as_str().unwrap().to_string())
        .collect();
    commands.sort_unstable();
    commands
}

/// Every command tried on its own after `answer`, each on a fresh clone: the
/// ones accepted and the ones refused for the gold, sorted. Moves are those
/// of every unit id to every cell next to it.
fn tried_one_by_one(
    seed: u64,
    turns: &[Vec<RecordedAnswer>],
    seat: usize,
    answer: &str,
) -> (Vec<String>, Vec<String>) {
    let mut game = IceAndFireReferee::new(&setup(seed));
    for turn in turns {
        game.play(&answers_of(turn)).unwrap();
    }
    game.run_answer(seat, answer).unwrap();
    let position = Position::read(&game);
    let mut commands = Vec::new();
    for y in 0..SIZE {
        for x in 0..SIZE {
            for unit in &position.units {
                if x.abs_diff(unit.x) + y.abs_diff(unit.y) == 1 {
                    commands.push(format!("MOVE {} {x} {y}", unit.id));
                }
            }
            for level in 1..=3 {
                commands.push(format!("TRAIN {level} {x} {y}"));
            }
            commands.push(format!("BUILD MINE {x} {y}"));
            commands.push(format!("BUILD TOWER {x} {y}"));
        }
    }
    let (mut legal, mut short) = (Vec::new(), Vec::new());
    for command in commands {
        let verdicts = game.clone().run_answer(seat, &command);
        let Ok(verdicts) = verdicts else {
            continue;
        };
        match verdicts[0].result {
            Ok(()) => legal.push(command),
            Err(Refusal::NotEnoughGold { .. }) => short.push(command),
            Err(_) => {}
        }
    }
    legal.sort_unstable();
    short.sort_unstable();
    (legal, short)
}

#[test]
fn a_preview_lists_what_the_referee_accepts_and_refuses_for_gold() {
    let seed = 1;
    let turns = policy_game(seed, [true, true], 200);
    let mut kinds = [false; 3];
    for upto in (0..turns.len()).step_by(7) {
        let next = &turns[upto];
        let seat = next[0].seat;
        // The turn's start, and the middle of the turn that was played.
        let played: Vec<&str> = next[0].lines[0].split(';').take(2).collect();
        for answer in ["WAIT".to_string(), played.join(";")] {
            let preview = IceAndFire
                .preview(&setup(seed), &turns[..upto], seat, &answer)
                .unwrap();
            let (legal, short) = tried_one_by_one(seed, &turns[..upto], seat, &answer);
            let at = format!("turn {upto}, after {answer}");
            assert_eq!(sorted_commands(&preview, "legal"), legal, "{at}");
            assert_eq!(sorted_commands(&preview, "short"), short, "{at}");
            for (kind, word) in ["MOVE", "TRAIN", "BUILD"].iter().enumerate() {
                kinds[kind] |= legal.iter().any(|command| command.starts_with(word));
            }
        }
    }
    assert_eq!(kinds, [true; 3], "the game offers every kind of command");
}

#[test]
fn a_preview_marks_far_cells_and_gives_a_trained_unit_no_move() {
    let preview = IceAndFire
        .preview(&setup(1), &[], 0, "TRAIN 1 1 0")
        .unwrap();
    let legal = sorted_commands(&preview, "legal");
    assert!(
        !legal.iter().any(|command| command.starts_with("MOVE")),
        "{legal:?}"
    );
    let far = preview["far"].as_array().unwrap();
    assert!(far.contains(&json!([11, 11])), "{far:?}");
    assert!(!far.contains(&json!([0, 1])), "{far:?}");
}
