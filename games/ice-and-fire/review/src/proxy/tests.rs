use super::*;
use crate::approach::play_alternative;
use crate::replay::{replay, Game};
use crate::test_util::random_record;
use ice_and_fire_engine::Command;

fn random_game(seed: u64) -> Game {
    replay("t", random_record(seed, ["a", "b"]))
}

/// The input a bot of seat 0 gets over its first `turns` turns of the game.
fn input_of(game: &Game, turns: usize) -> String {
    let mut text = game.steps[0].state.initial_input(0);
    for step in game
        .steps
        .iter()
        .filter(|s| s.state.to_act() == 0)
        .take(turns)
    {
        text.push_str(&step.state.turn_input(0));
    }
    text
}

/// The proxy's answers over `turns` turns, the child answering `CHILD`.
fn answers(opening: Opening, game: &Game, turns: usize) -> Vec<String> {
    let mut output = Vec::new();
    let child_out = "CHILD\n".repeat(turns);
    play(
        opening,
        &|_, _| None,
        input_of(game, turns).as_bytes(),
        &mut output,
        Vec::new(),
        child_out.as_bytes(),
    )
    .expect("a game");
    String::from_utf8(output)
        .expect("text")
        .lines()
        .map(str::to_string)
        .collect()
}

fn parse_command(text: &str) -> Command {
    let words: Vec<&str> = text.split(' ').collect();
    let n = |i: usize| words[i].parse::<u8>().expect("a number");
    match words[0] {
        "MOVE" => Command::Move {
            id: n(1).into(),
            x: n(2),
            y: n(3),
        },
        "TRAIN" => Command::Train {
            level: n(1),
            x: n(2),
            y: n(3),
        },
        "BUILD" if words[1] == "MINE" => Command::BuildMine { x: n(2), y: n(3) },
        "BUILD" => Command::BuildTower { x: n(2), y: n(3) },
        _ => Command::Wait,
    }
}

#[test]
fn opening_names_parse() {
    assert_eq!(parse_opening("pass"), Ok(Opening::Pass));
    assert_eq!(
        parse_opening("bot-asym"),
        Ok(Opening::Alternative(Source::Bot(false)))
    );
    assert_eq!(
        parse_opening("pf12-sym"),
        Ok(Opening::Alternative(Source::Portfolio(11, true)))
    );
    for bad in [
        "", "pf00-sym", "pf17-sym", "pf01", "bot", "pf1x-sym", "real-sym",
    ] {
        assert!(parse_opening(bad).is_err(), "{bad}");
    }
}

/// `pass` answers with the child's line every turn.
#[test]
fn pass_gives_the_childs_lines() {
    let game = random_game(3);
    let lines = answers(Opening::Pass, &game, 5);
    assert_eq!(lines, vec!["CHILD"; 5]);
}

/// Before the handover an alternative's line is the one `approach` plays from
/// the same state; from the handover turn on the child's.
#[test]
fn an_alternative_plays_before_the_handover_and_the_child_after() {
    let game = random_game(3);
    let source = Source::Portfolio(11, true);
    let lines = answers(Opening::Alternative(source), &game, 8);
    assert_eq!(lines.len(), 8);
    assert_ne!(lines[0], "CHILD");
    // The first line, from the start state: the state `approach` reaches at
    // turn 2 with the opponent passing.
    let one = game_with_one_step(&game);
    let (alt, _) = play_alternative(&one, 0, 2, source);
    let commands: Vec<Command> = lines[0]
        .split(';')
        .filter(|c| *c != "WAIT")
        .map(parse_command)
        .collect();
    let mut expected = game.steps[0].state.clone();
    expected.play_turn(&commands);
    expected.play_turn(&[]);
    assert!(alt.same_position(&expected));
    // From turn 7 on, the child's line.
    assert!(lines[6..].iter().all(|l| l == "CHILD"), "{lines:?}");
}

fn game_with_one_step(game: &Game) -> Game {
    let mut one = random_game(3);
    one.steps.truncate(1);
    assert!(one.steps[0].state.same_position(&game.steps[0].state));
    one
}

/// Once handed over, never back: the answers after the first `CHILD` are all
/// the child's.
#[test]
fn the_handover_is_for_good() {
    let game = random_game(5);
    let lines = answers(Opening::Alternative(Source::Portfolio(0, false)), &game, 8);
    let first = lines.iter().position(|l| l == "CHILD").expect("a handover");
    assert!(first <= 6);
    assert!(lines[first..].iter().all(|l| l == "CHILD"));
}

/// The alternative is made before the child's line is read: it would start
/// after its deadline otherwise, the child answering at the end of its time.
#[test]
fn the_alternative_is_made_before_the_childs_line_is_read() {
    use std::cell::RefCell;
    use std::io::Read;

    /// A child that gives one line per read and notes the reads.
    struct Child<'a> {
        events: &'a RefCell<Vec<&'static str>>,
        lines: usize,
    }
    impl Read for Child<'_> {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            if self.lines == 0 {
                return Ok(0);
            }
            self.lines -= 1;
            self.events.borrow_mut().push("read");
            let line = b"CHILD\n";
            buf[..line.len()].copy_from_slice(line);
            Ok(line.len())
        }
    }

    let game = random_game(3);
    let events = RefCell::new(Vec::new());
    let mut output = Vec::new();
    play(
        Opening::Alternative(Source::Portfolio(0, true)),
        &|_, _| {
            events.borrow_mut().push("think");
            None
        },
        input_of(&game, 3).as_bytes(),
        &mut output,
        Vec::new(),
        BufReader::new(Child {
            events: &events,
            lines: 3,
        }),
    )
    .expect("a game");
    assert_eq!(
        *events.borrow(),
        ["think", "read", "think", "read", "think", "read"]
    );
}
