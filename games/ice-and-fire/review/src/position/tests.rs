use ice_and_fire_engine::State;

use crate::bank::block_played;
use crate::replay::replay;
use crate::test_util::random_record;

use super::*;

/// A bank with a seat-0 and a seat-1 position, and their states.
fn bank() -> (String, State, State) {
    let game = replay("123", random_record(3, ["a", "b"]));
    let text = format!("{}{}", block_played(&game, 6), block_played(&game, 7));
    (
        text,
        game.steps[6].state.clone(),
        game.steps[7].state.clone(),
    )
}

#[test]
fn a_file_has_the_header_the_absolute_board_and_no_move_played() {
    let (text, red, blue) = bank();
    assert!(text.contains("played "));
    let made = files(&text, "spawn").expect("files");
    assert_eq!(made.len(), 2);
    let cases = [(6, &red, "red", "blue"), (7, &blue, "blue", "red")];
    for ((name, file), (ply, state, mover, other)) in made.iter().zip(cases) {
        assert_eq!(name, &format!("123-{ply}.txt"));
        let hq = |s: &str| if s == "red" { "(0, 0)" } else { "(11, 11)" };
        let head = format!(
            "POSITION game 123 ply {ply} game turn {}\nTO MOVE: {mover} (HQ at {}); opponent: {other} (HQ at {})\nAREA: spawn\n",
            state.game_turn(),
            hq(mover),
            hq(other)
        );
        assert!(file.starts_with(&head), "{file}");
        let rows: Vec<&str> = file.lines().collect();
        let at = rows.iter().position(|l| *l == "BOARD").expect("a board");
        assert!(rows[at + 2].starts_with(" 0 RH"), "{}", rows[at + 2]);
        assert!(rows[at + 13].ends_with("BH"), "{}", rows[at + 13]);
        assert!(!file.contains("played"));
        assert!(file.contains("\nUNITS\n") && file.contains("\nBUILDINGS\n"));
        assert!(file.contains("\nMINE SPOTS\n"));
        assert!(file.contains(&format!("{mover} HQ at {}, active", hq(mover))));
        for line in file.lines().filter(|l| l.contains(" id ")) {
            assert_eq!(
                line.starts_with(mover),
                line.ends_with("can move"),
                "{line}"
            );
            assert_eq!(line.starts_with(other), line.ends_with("not its turn"));
        }
    }
    assert_eq!(made, files(&text, "spawn").expect("files"));
}

#[test]
fn the_side_table_matches_the_input() {
    let (text, red, blue) = bank();
    let made = files(&text, "none").expect("files");
    for (file, state) in [(&made[0].1, &red), (&made[1].1, &blue)] {
        let cell = |name: &str, seat: usize| -> i64 {
            let line = file
                .lines()
                .find(|l| l.starts_with(name))
                .unwrap_or_else(|| panic!("a row {name}"));
            let numbers: Vec<i64> = line[name.len()..]
                .split_whitespace()
                .map(|n| n.parse().expect("a number"))
                .collect();
            numbers[seat]
        };
        for seat in 0..2 {
            let owned = i64::from(state.owned(seat).count());
            let active = i64::from(state.active(seat).count());
            let mines = i64::from((state.mines() & state.active(seat)).count());
            assert_eq!(cell("gold", seat), state.gold(seat));
            // The income as the rules define it, not the input's, which keeps a
            // side's old income on the turn its units died for lack of gold.
            assert_eq!(
                cell("income", seat),
                cell("gross income", seat) - cell("upkeep", seat)
            );
            assert_eq!(cell("active cells", seat), active);
            assert_eq!(cell("inactive cells", seat), owned - active);
            assert_eq!(cell("mines", seat), mines);
            assert_eq!(cell("gross income", seat), active + 4 * mines);
        }
    }
}

#[test]
fn a_block_that_is_not_one_is_refused() {
    assert!(files("position x\n", "none").is_err());
    assert!(files("position 1 2 3\n0\n", "none").is_err());
}

#[test]
fn a_bank_with_the_same_ply_twice_is_refused() {
    let (text, _, _) = bank();
    let twice = format!("{text}{text}");
    assert!(files(&twice, "none").is_err());
}
