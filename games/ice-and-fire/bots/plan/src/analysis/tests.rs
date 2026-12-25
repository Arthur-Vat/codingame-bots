use cg_core::rng::Rng;
use ice_and_fire_engine::{Command, League, Outcome, State, HQ};
use ice_and_fire_referee::map::generate;
use ice_and_fire_referee::League as RefereeLeague;
use ice_and_fire_tactics::chain::cost_to;
use ice_and_fire_tactics::eval::{evaluate, WIN};

use crate::eval::whole::eval;

use super::*;

/// Positions of random games on the referee's maps, every ply up to 80.
fn random_states(seeds: std::ops::Range<u64>) -> Vec<State> {
    let mut out = Vec::new();
    for seed in seeds {
        let map = generate(seed, RefereeLeague::Bronze);
        let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
        let mut rng = Rng::new(seed ^ 0x9e37_79b9);
        let mut commands = Vec::new();
        for _ in 0..80 {
            if state.outcome().is_some() {
                break;
            }
            out.push(state.clone());
            state.random_turn(&mut rng, &mut commands);
            state.play_turn(&commands);
        }
    }
    out
}

/// The shared evaluation of a game not over, rebuilt from its parts: the
/// sides' holdings with the towers apart, the threat to the HQ, and the
/// pressure term of this module.
fn rebuilt(state: &State, seat: usize) -> i64 {
    let side = |s: usize| {
        let active = state.active(s);
        let units: i64 = (state.units(s) & active)
            .iter()
            .filter_map(|cell| state.unit_level(cell))
            .map(|level| 10 * i64::from(level))
            .sum();
        state.gold(s) + 3 * state.income(s) + 4 * i64::from(active.count()) + units
    };
    let mut score = side(seat) - side(1 - seat) + tower_term(state, seat);
    if seat == state.to_act() {
        let mut next = state.clone();
        next.end_turn();
        if next.outcome().is_none()
            && cost_to(&next, 1 - seat, true, HQ[seat]) <= next.gold(1 - seat)
        {
            score -= WIN / 2;
        }
    }
    score + pressure_term(state, seat)
}

#[test]
fn the_terms_removed_are_exactly_those_of_the_shared_evaluation() {
    let states = random_states(0..12);
    let mut with_towers = 0;
    let mut with_pressure = 0;
    for state in &states {
        if state.outcome().is_some() {
            continue;
        }
        for seat in 0..2 {
            assert_eq!(evaluate(state, seat), rebuilt(state, seat));
            with_towers += usize::from(tower_term(state, seat) != 0);
            with_pressure += usize::from(pressure_term(state, seat) != 0);
        }
    }
    assert!(states.len() > 500, "{} states", states.len());
    assert!(with_towers > 20, "{with_towers} with a tower term");
    assert!(with_pressure > 100, "{with_pressure} with a pressure term");
}

#[test]
fn each_variant_removes_its_term_from_the_bots_evaluation() {
    for state in random_states(20..24) {
        if state.outcome().is_some() {
            continue;
        }
        let seat = state.to_act();
        let full = eval(&state, seat);
        set_variant(Variant::NoPressure);
        let no_pressure = eval(&state, seat);
        set_variant(Variant::NoTowers);
        let no_towers = eval(&state, seat);
        set_variant(Variant::Full);
        assert_eq!(no_pressure, full - pressure_term(&state, seat));
        assert_eq!(no_towers, full - tower_term(&state, seat));
        assert_eq!(eval(&state, seat), full);
    }
}

#[test]
fn a_finished_game_keeps_its_score_in_every_variant() {
    let mut state = State::new(&[false; ice_and_fire_engine::CELLS], &[], League::Bronze);
    while state.outcome().is_none() {
        state.end_turn();
    }
    let full = eval(&state, 0);
    set_variant(Variant::NoPressure);
    assert_eq!(eval(&state, 0), full);
    set_variant(Variant::Full);
    assert!(matches!(
        state.outcome(),
        Some(Outcome::Win(_) | Outcome::Draw)
    ));
}

/// A bank of `states`, as `ice-and-fire-review bank` writes it.
fn bank_text(states: &[State]) -> String {
    let mut text = String::new();
    for (ply, state) in states.iter().enumerate() {
        let seat = state.to_act();
        text.push_str(&format!(
            "position game-{ply} {ply} {}\n{}turn\n{}end\n",
            state.game_turn(),
            state.initial_input(seat),
            state.turn_input(seat)
        ));
    }
    text
}

#[test]
fn a_bank_reads_back_the_positions_written() {
    let states: Vec<State> = random_states(30..31).into_iter().skip(20).take(5).collect();
    let bank = read_bank(&bank_text(&states)).expect("a bank");
    assert_eq!(bank.len(), states.len());
    for (position, state) in bank.iter().zip(&states) {
        let read = position.state().expect("a state");
        let seat = state.to_act();
        assert_eq!(read.turn_input(read.to_act()), state.turn_input(seat));
        assert_eq!(position.game_turn, state.game_turn());
    }
    assert!(read_bank("position a 1\n").is_err());
    assert!(read_bank("position a 1 2\n0\nturn\n").is_err());
}

#[test]
fn kinds_name_the_first_command() {
    let train = |level| Command::Train { level, x: 1, y: 0 };
    assert_eq!(kind(&[]), "nothing");
    assert_eq!(kind(&[train(2), train(1)]), "train 2");
    assert_eq!(kind(&[Command::BuildTower { x: 1, y: 1 }]), "tower");
    assert_eq!(kind(&[Command::Move { id: 3, x: 1, y: 1 }]), "move");
}

#[test]
fn the_bank_measures_every_variant_and_reports_them() {
    let states: Vec<State> = random_states(40..42)
        .into_iter()
        .filter(|s| s.game_turn() >= 12 && s.outcome().is_none())
        .step_by(7)
        .take(4)
        .collect();
    let bank = read_bank(&bank_text(&states)).expect("a bank");
    let measures: Vec<Measure> = bank
        .iter()
        .map(|p| measure(p, 30, 3).expect("a measure"))
        .collect();
    for (m, position) in measures.iter().zip(&bank) {
        assert_eq!(m.plans.len(), RUNS.len());
        // The full variant is the bot's own choice, each command accepted.
        let mut scratch = position.state().expect("a state");
        for &command in &m.plans[0] {
            assert!(scratch.apply(command), "{command:?}");
        }
    }
    // The same search twice gives the same plan.
    assert_eq!(
        plan(&bank[0], Variant::NoTowers, 30).expect("a plan"),
        measures[0].plans[3]
    );
    let text = report(&measures, 0, 30, 3);
    assert!(text.contains("| no pressure |"), "{text}");
    assert!(text.contains("## The evaluation's cost"), "{text}");
}

/// Middle-game positions of random games, as a bank.
fn speed_bank() -> Vec<Position> {
    let states: Vec<State> = random_states(40..42)
        .into_iter()
        .filter(|s| s.game_turn() >= 12 && s.outcome().is_none())
        .step_by(7)
        .take(3)
        .collect();
    read_bank(&bank_text(&states)).expect("a bank")
}

#[test]
fn speed_times_the_search_and_answers_alike_on_every_run() {
    for position in &speed_bank() {
        let a = speed::time(position, 40, 2).expect("timed");
        let b = speed::time(position, 40, 1).expect("timed");
        assert_eq!(a.answer, b.answer, "{}", position.name);
        assert!(a.evals <= 40 + 1, "{} tries", a.evals);
        assert!(a.micros > 0.0);
        // The answer is the plan the bank's own search chooses.
        let planned = plan(position, Variant::Full, 40).expect("a plan");
        assert_eq!(a.answer, ice_and_fire_engine::answer_line(&planned));
    }
}

#[test]
fn speed_compares_answers_line_by_line() {
    let got = vec!["a\t1\tWAIT".to_string(), "b\t2\tMOVE 1 2 3".to_string()];
    assert!(speed::compare(&got, "a\t1\tWAIT\nb\t2\tMOVE 1 2 3\n").is_empty());
    let differ = speed::compare(&got, "a\t1\tWAIT\nb\t2\tWAIT\nc\t3\tWAIT\n");
    assert_eq!(differ.len(), 2, "{differ:?}");
    assert!(differ[0].starts_with("line 2:"));
    assert!(differ[1].contains("missing"));
    assert_eq!(speed::compare(&got, "a\t1\tWAIT\n").len(), 1);
}

#[test]
fn speed_writes_answers_that_it_then_expects() {
    let dir = std::env::temp_dir().join(format!("plan-speed-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a directory");
    let states: Vec<State> = random_states(40..41)
        .into_iter()
        .filter(|s| s.game_turn() >= 12 && s.outcome().is_none())
        .take(2)
        .collect();
    let bank = dir.join("bank.txt");
    std::fs::write(&bank, bank_text(&states)).expect("written");
    let answers = dir.join("answers.txt");
    let arg = |s: &str| s.to_string();
    let path = |p: &std::path::Path| p.display().to_string();
    let (report, same) = speed::run(&[
        arg("--positions"),
        path(&bank),
        arg("--tries"),
        arg("30"),
        arg("--reps"),
        arg("1"),
        arg("--answers"),
        path(&answers),
    ])
    .expect("a run");
    assert!(same);
    assert!(report.contains("Tries a ms"), "{report}");
    let (report, same) = speed::run(&[
        arg("--positions"),
        path(&bank),
        arg("--tries"),
        arg("30"),
        arg("--reps"),
        arg("1"),
        arg("--expect"),
        path(&answers),
    ])
    .expect("a run");
    assert!(same, "{report}");
    assert!(report.contains("as expected"), "{report}");
    // The file names the tries: other tries never pass, even with the same
    // answers.
    assert!(std::fs::read_to_string(&answers)
        .expect("read")
        .starts_with("# tries 30\n"));
    let (_, same) = speed::run(&[
        arg("--positions"),
        path(&bank),
        arg("--tries"),
        arg("31"),
        arg("--reps"),
        arg("1"),
        arg("--expect"),
        path(&answers),
    ])
    .expect("a run");
    assert!(!same);
    // A changed file never passes.
    std::fs::write(&answers, "# tries 30\nx\t0\tWAIT\n").expect("written");
    let (_, same) = speed::run(&[
        arg("--positions"),
        path(&bank),
        arg("--tries"),
        arg("30"),
        arg("--expect"),
        path(&answers),
    ])
    .expect("a run");
    assert!(!same);
    assert!(speed::run(&[arg("--tries"), arg("0"), arg("--positions"), path(&bank)]).is_err());
    // An empty bank reads back as expected.
    let empty = dir.join("empty.txt");
    std::fs::write(&empty, "").expect("written");
    let (report, same) = speed::run(&[
        arg("--positions"),
        path(&empty),
        arg("--answers"),
        path(&answers),
    ])
    .expect("a run");
    assert!(same);
    assert!(!report.contains("-0.0"), "{report}");
    let (_, same) = speed::run(&[
        arg("--positions"),
        path(&empty),
        arg("--expect"),
        path(&answers),
    ])
    .expect("a run");
    assert!(same);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The evaluation as it was before the term weights (E116), copied, with
/// E121's unweighted charge for stuck level-1 units and E141's for crowded,
/// extra level-1 units and claimed spots, E163's level 3s at the front,
/// E185's points for a win now, E196's cut threat and E199's kill threat
/// and threats of the side not to act.
fn unweighted(state: &State, seat: usize) -> i64 {
    use crate::eval::whole::*;
    use crate::eval::*;
    let movers = [
        movers_from(state, seat, MARGIN_MOVER_LEVEL),
        movers_from(state, 1 - seat, MARGIN_MOVER_LEVEL),
    ];
    let (shared, margins) = ice_and_fire_tactics::eval::evaluate_with_movers(state, seat, movers);
    let score = shared + standing(margins[0]) - standing(margins[1]);
    if state.outcome().is_some() {
        return score;
    }
    // E185: the side to act that can take the other's HQ now loses the
    // threat on its own HQ and counts `WIN_FIRST` more.
    let first = terms::win_first(state, seat);
    let score = if first != 0 && seat == state.to_act() && shared <= -WIN / 4 {
        score + WIN / 2
    } else {
        score
    } + first;
    let ours = exposed(state, seat);
    let theirs = exposed(state, 1 - seat);
    score - stuck(state, seat) + stuck(state, 1 - seat) - crowd(state, seat)
        + crowd(state, 1 - seat)
        - crowd_back(state, seat)
        + crowd_back(state, 1 - seat)
        - over(state, seat)
        + over(state, 1 - seat)
        - surplus(state, seat)
        + surplus(state, 1 - seat)
        + spot_claim(state, seat, ours)
        - spot_claim(state, 1 - seat, theirs)
        - 2 * debt(state, seat)
        + 2 * debt(state, 1 - seat)
        + shape(state, seat)
        + strong_units(state, seat)
        - strong_units(state, 1 - seat)
        - idle(state, seat)
        + idle(state, 1 - seat)
        + threat_points(state, seat, ours, theirs)
        + if MOVER_LEVEL == MARGIN_MOVER_LEVEL {
            let reaches = [reach(state, seat), reach(state, 1 - seat)];
            killable_relief(state, seat, &movers, &reaches)
        } else {
            0
        }
        + mines(state, seat, ours)
        - mines(state, 1 - seat, theirs)
        + wall(state, seat)
        - wall(state, 1 - seat)
        + goal(state, seat)
        + voronoi(state, seat)
        + flank(state, seat)
        + terms::l3_front(state, seat)
        + cut_threat(state, seat, ours, theirs)
        + kill_threat(state, seat, ours, theirs)
}

#[test]
fn weights_of_100_leave_the_evaluation_as_it_was() {
    use crate::eval::whole::eval_with;
    use crate::eval::{TERMS, WEIGHTS};
    let mut seen = 0;
    for state in random_states(0..40) {
        for seat in 0..2 {
            let before = unweighted(&state, seat);
            assert_eq!(eval_with(&state, seat, &[100; TERMS]), before);
            assert_eq!(eval(&state, seat), eval_with(&state, seat, &WEIGHTS));
            seen += 1;
        }
    }
    assert!(seen > 1000);
}

#[test]
fn the_terms_add_up_to_the_evaluation_and_each_weight_scales_its_own() {
    use crate::eval::whole::eval_with;
    use crate::eval::TERMS;
    use ice_and_fire_tactics::eval::WIN;
    let mut rng = Rng::new(116);
    for state in random_states(0..30) {
        if state.outcome().is_some() {
            continue;
        }
        let seat = state.to_act();
        let terms = terms::raw(&state, seat);
        let rest = terms::fixed(&state, seat);
        let sum: i64 = terms.iter().sum::<i64>() + rest;
        let threat = eval_with(&state, seat, &[100; TERMS]) - sum;
        assert!(threat == 0 || threat == -WIN / 2, "{threat}");
        let mut w = [100; TERMS];
        for x in w.iter_mut() {
            *x = 25 + rng.below(276) as i64;
        }
        let weighted: i64 = terms.iter().zip(w).map(|(t, w)| t * w / 100).sum();
        assert_eq!(eval_with(&state, seat, &w), weighted + rest + threat);
    }
}

#[test]
fn terms_prints_one_line_a_position() {
    let states = random_states(0..2);
    let dir = std::env::temp_dir().join(format!("e116-terms-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder");
    let bank = dir.join("bank.txt");
    std::fs::write(&bank, bank_text(&states)).expect("written");
    let args = |every: &str| {
        vec![
            "--positions".to_string(),
            bank.display().to_string(),
            "--every".to_string(),
            every.to_string(),
        ]
    };
    let all = terms::run(&args("1")).expect("a run");
    assert_eq!(all.lines().count(), states.len());
    assert!(all.lines().all(|l| l.contains("\"terms\":{\"gold\":")));
    let some = terms::run(&args("3")).expect("a run");
    assert_eq!(some.lines().count(), states.len().div_ceil(3));
    assert!(terms::run(&args("0")).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

/// `explain`'s terms add up to the evaluation it explains.
#[test]
fn the_terms_explained_add_up_to_the_evaluation() {
    for state in random_states(0..6) {
        for seat in 0..2 {
            let terms = explain::terms(&state, seat);
            let sum: i64 = terms.iter().map(|&(_, value)| value).sum();
            assert_eq!(sum, eval(&state, seat));
        }
    }
}
