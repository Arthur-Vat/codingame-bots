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
    assert_eq!(columns.len(), 7 + TERMS + 7);
    assert_eq!(columns[7], "gold");
    assert_eq!(columns[7 + TERMS - 1], "flank");
    assert_eq!(
        columns[7 + TERMS..7 + TERMS + 6],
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
        assert_eq!(row.len(), 7 + TERMS + 7, "{row:?}");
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
        &["--rows", "candidates", "--width", "0"],
        &["--rows", "all"],
        &["--leaf-tries", "0"],
        &["--nope", "1"],
        &["--weights", "100,100"],
        &["--weights", "a"],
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

/// The rows of a run of candidates, the header apart, each split on commas.
fn candidate_rows(text: &str) -> Vec<Vec<String>> {
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some(candidates_header().as_str()));
    lines
        .map(|l| l.split(',').map(str::to_string).collect())
        .collect()
}

#[test]
fn the_candidates_hold_todays_choice_and_the_teachers() {
    let bank = bank_file("candidates");
    let roots = rows(&teacher_run(&args(&bank, &[])));
    let all = candidate_rows(&teacher_run(&args(&bank, &["--rows", "candidates"])));
    let today = rows(&teacher_run(&args(&bank, &["--width", "0"])));
    assert_eq!(
        today.len(),
        roots.len(),
        "width 0 labels every position too"
    );
    let plan = 7 + TERMS + 6;
    let columns = 12 + TERMS + 1;
    let mut checked = 0;
    for (root, alone) in roots.iter().zip(&today) {
        assert_eq!(root[0], alone[0]);
        // Without a deep step, the three scores are today's.
        assert_eq!(alone[7 + TERMS + 4], "0");
        let cands: Vec<&Vec<String>> = all
            .iter()
            .filter(|c| c[0] == root[0] && c[1] == root[1])
            .collect();
        if root[7 + TERMS + 4] == "0" {
            assert!(cands.is_empty());
            continue;
        }
        for c in &cands {
            assert_eq!(c.len(), columns, "{c:?}");
            let deep: i64 = c[8].parse().expect("a number");
            assert!(deep <= root[7 + TERMS + 2].parse::<i64>().expect("a number"));
        }
        let teacher: Vec<&&Vec<String>> = cands.iter().filter(|c| c[6] == "1").collect();
        assert!(teacher.len() <= 1);
        if let Some(t) = teacher.first() {
            // The teacher plays the plan it marks, at the best deep score.
            assert_eq!(t[columns - 1], root[plan]);
            assert_eq!(t[8], root[7 + TERMS + 2]);
        }
        if let Some(d) = cands.iter().find(|c| c[5] == "1") {
            // Today's choice in the deep step is the best final score; the
            // search without one may play a near tie instead (E152), within
            // its margin.
            let best: i64 = d[7].parse().expect("a number");
            let played: i64 = alone[7 + TERMS].parse().expect("a number");
            assert!(played <= best && played >= best - 15, "{best} {played}");
            if d[columns - 1] == alone[plan] {
                assert_eq!(best, played);
            }
            checked += 1;
        }
    }
    assert!(checked > 0, "some positions compared");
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

#[test]
fn other_weights_move_todays_search_alone() {
    let bank = bank_file("weights");
    let plain = teacher_run(&args(&bank, &[]));
    let bots: Vec<String> = crate::eval::WEIGHTS.iter().map(i64::to_string).collect();
    let same = teacher_run(&args(&bank, &["--weights", &bots.join(",")]));
    assert_eq!(plain, same, "the bot's own weights change nothing");
    let flat = teacher_run(&args(&bank, &["--weights", &["100"; TERMS].join(",")]));
    let (plain, flat) = (rows(&plain), rows(&flat));
    assert_eq!(plain.len(), flat.len());
    // The position's evaluation (`threat` to the last term) is the bot's.
    let terms = 4..7 + TERMS;
    for (a, b) in plain.iter().zip(&flat) {
        assert_eq!(a[..4], b[..4]);
        assert_eq!(a[terms.clone()], b[terms.clone()], "{}", a[0]);
    }
    let _ = std::fs::remove_dir_all(bank.parent().expect("a folder"));
}
