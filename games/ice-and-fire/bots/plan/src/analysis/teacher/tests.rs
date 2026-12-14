use cg_core::rng::Rng;
use ice_and_fire_engine::{League, State};
use ice_and_fire_referee::map::generate;
use ice_and_fire_referee::League as RefereeLeague;

use super::*;

/// A bank of middle-game positions of random games, written to a file.
fn bank_file(tag: &str) -> std::path::PathBuf {
    let mut text = String::new();
    for seed in [41, 42] {
        let map = generate(seed, RefereeLeague::Bronze);
        let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
        let mut rng = Rng::new(seed ^ 0x9e37_79b9);
        let mut commands = Vec::new();
        for ply in 0..60 {
            if state.outcome().is_some() {
                break;
            }
            if ply >= 24 && ply % 8 == 0 {
                let seat = state.to_act();
                text.push_str(&format!(
                    "position g{seed}-{ply} {ply} {}\n{}turn\n{}end\n",
                    state.game_turn(),
                    state.initial_input(seat),
                    state.turn_input(seat)
                ));
            }
            state.random_turn(&mut rng, &mut commands);
            state.play_turn(&commands);
        }
    }
    let dir = std::env::temp_dir().join(format!("e155-teacher-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder");
    let path = dir.join("bank.txt");
    std::fs::write(&path, text).expect("written");
    path
}

fn args(bank: &std::path::Path, extra: &[&str]) -> Vec<String> {
    let mut out = vec![
        "--positions".to_string(),
        bank.display().to_string(),
        "--tries".to_string(),
        "120".to_string(),
        "--leaf-tries".to_string(),
        "30".to_string(),
        "--width".to_string(),
        "2".to_string(),
    ];
    out.extend(extra.iter().map(|s| s.to_string()));
    out
}

/// The rows of a run, the header apart, each split on commas.
fn rows(text: &str) -> Vec<Vec<String>> {
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some(header().as_str()));
    lines
        .map(|l| l.split(',').map(str::to_string).collect())
        .collect()
}

#[test]
fn the_header_names_the_terms_and_the_teachers_scores() {
    let header = header();
    let columns: Vec<&str> = header.split(',').collect();
    assert_eq!(columns.len(), 7 + TERMS + 6);
    assert_eq!(columns[7], "gold");
    assert_eq!(columns[7 + TERMS - 1], "flank");
    assert_eq!(
        columns[7 + TERMS..],
        [
            "today",
            "today_deep",
            "deep",
            "differs",
            "candidates",
            "leaves"
        ]
    );
}

#[test]
fn the_teacher_labels_every_position_the_same_way_twice() {
    let bank = bank_file("same");
    let first = teacher_run(&args(&bank, &[]));
    let again = teacher_run(&args(&bank, &[]));
    assert_eq!(first, again, "the rows repeat");
    let rows = rows(&first);
    let positions = read_bank(&std::fs::read_to_string(&bank).expect("read")).expect("a bank");
    assert!(!rows.is_empty());
    assert!(rows.len() <= positions.len());
    let mut deepened = 0;
    for row in &rows {
        assert_eq!(row.len(), 7 + TERMS + 6, "{row:?}");
        let number = |i: usize| row[i].parse::<i64>().expect("a number");
        let (today_deep, deep, differs) = (
            number(7 + TERMS + 1),
            number(7 + TERMS + 2),
            number(7 + TERMS + 3),
        );
        let (candidates, leaves) = (number(7 + TERMS + 4), number(7 + TERMS + 5));
        // Today's choice is a candidate: the best deep score is at least its.
        assert!(deep >= today_deep, "{row:?}");
        if differs == 0 {
            assert_eq!(deep, today_deep, "{row:?}");
        }
        if candidates > 0 {
            deepened += 1;
            assert!(
                candidates <= 3,
                "two best plans and today's at most: {row:?}"
            );
            assert!(leaves >= 0);
        } else {
            assert_eq!(differs, 0);
        }
    }
    assert!(deepened > 0, "some positions had a deep step");
    let _ = std::fs::remove_dir_all(bank.parent().expect("a folder"));
}

#[test]
fn the_parts_split_the_positions_between_them() {
    let bank = bank_file("parts");
    let all = rows(&teacher_run(&args(&bank, &["--every", "2"])));
    let first = rows(&teacher_run(&args(
        &bank,
        &["--every", "2", "--part", "0/2"],
    )));
    let second = rows(&teacher_run(&args(
        &bank,
        &["--every", "2", "--part", "1/2"],
    )));
    assert_eq!(first.len() + second.len(), all.len());
    let mut joined: Vec<Vec<String>> = first.into_iter().chain(second).collect();
    let mut all = all;
    joined.sort();
    all.sort();
    assert_eq!(joined, all, "the same rows, labelled alike");
    let _ = std::fs::remove_dir_all(bank.parent().expect("a folder"));
}

#[test]
fn bad_arguments_are_refused() {
    let bank = bank_file("bad");
    for extra in [
        &["--part", "2/2"][..],
        &["--part", "1"],
        &["--part", "0/0"],
        &["--every", "0"],
        &["--width", "0"],
        &["--leaf-tries", "0"],
        &["--nope", "1"],
        &["--tries"],
    ] {
        assert!(run(&args(&bank, extra)).is_err(), "{extra:?}");
    }
    assert!(
        run(&["--tries".to_string(), "5".to_string()]).is_err(),
        "no bank"
    );
    let _ = std::fs::remove_dir_all(bank.parent().expect("a folder"));
}

/// The rows `teacher` writes with these arguments, or why it stopped.
fn run(args: &[String]) -> Result<String, String> {
    let mut out = Vec::new();
    run_into(args, &mut out)?;
    Ok(String::from_utf8(out).expect("text"))
}

fn teacher_run(args: &[String]) -> String {
    run(args).expect("a run")
}
