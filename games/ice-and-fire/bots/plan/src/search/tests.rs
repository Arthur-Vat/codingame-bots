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
fn short_games_compare_the_choice_and_the_best_plans_whose_replies_were_searched() {
    let mut rows = ["............"; 12];
    rows[0] = "O...........";
    rows[11] = "...........X";
    // A position of its own for each plan, but for the last two.
    let searched = [true, false, true, true, true, true, true];
    let gold = [20, 21, 22, 23, 24, 25, 25];
    let plans: Vec<Plan> = (searched.iter().zip(gold))
        .map(|(&own, gold)| plan(&position(rows, [gold, 20], &[]), own))
        .collect();
    // Plan 1 has the best score but no reply searched, plan 4 no score.
    let scores = [5, 90, 10, 20, 0, 40, 30].map(Some);
    let mut scores = scores.to_vec();
    scores[4] = None;
    // The search's choice comes first whatever its score; plan 6 ends as plan 5.
    assert_eq!(compared(&plans, &scores, 0), [0, 5, 3]);
    assert_eq!(compared(&plans, &scores, 6), [6, 3, 2]);
    assert_eq!(compared(&plans[..2], &scores[..2], 1), [1, 0]);
}
