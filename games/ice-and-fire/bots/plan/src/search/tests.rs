use super::*;
use crate::tests::position;

/// A plan that plays nothing, whose own replies were searched or not.
fn plan(state: &State, searched: bool) -> Plan {
    Plan {
        commands: Vec::new(),
        end: state.clone(),
        first: None,
        own: searched.then(Vec::new),
    }
}

#[test]
fn the_deep_step_compares_the_choice_and_the_best_plans_whose_replies_were_searched() {
    let mut rows = ["............"; 12];
    rows[0] = "O...........";
    rows[11] = "...........X";
    let state = position(rows, [20, 20], &[]);
    let searched = [true, false, true, true, true];
    let plans: Vec<Plan> = searched.iter().map(|&own| plan(&state, own)).collect();
    // Plan 1 has the best score but no reply searched, plan 4 no score.
    let scores = [Some(5), Some(90), Some(10), Some(20), None];
    assert_eq!(lean_candidates(&plans, &scores, 0, 6), [0, 3, 2]);
    // The search's choice comes first whatever its score, and always.
    assert_eq!(lean_candidates(&plans, &scores, 2, 2), [2, 3]);
    assert_eq!(lean_candidates(&plans, &scores, 1, 0), [1]);
}
