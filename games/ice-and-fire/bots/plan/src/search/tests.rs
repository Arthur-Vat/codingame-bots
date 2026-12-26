use super::*;
use crate::tests::{position, positions};

/// A plan that plays nothing, whose own replies were searched or not.
fn plan(state: &State, searched: bool) -> Plan {
    Plan {
        commands: Vec::new(),
        end: state.clone(),
        first: None,
        own: searched.then(Vec::new),
        whole: searched,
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

/// The score of an action, some replies left out, is never below the worst
/// reply's and seldom above.
#[test]
fn the_replies_left_out_seldom_change_the_worst() {
    let (mut tried, mut same, mut near) = (0, 0, 0);
    let (mut fewer, mut replies) = (0, 0);
    for seed in 0..6 {
        for root in positions(seed, &[12, 20, 28]) {
            let limit = Limit {
                soft: None,
                hard: None,
                max_evals: u64::MAX,
            };
            let mut search = Search::new(root.to_act(), false, limit);
            let mut actions = Vec::new();
            generate(&root, &mut actions, (CUT_LENGTH, MACRO_CUTS));
            let ends: Vec<State> = (actions.iter())
                .filter_map(|action| {
                    let mut next = root.clone();
                    apply_all(&mut next, action.commands()).then_some(next)
                })
                .collect();
            let mut memory = search.answers(&root, &[], None).0;
            for end in ends.iter().step_by(10) {
                memory.extend(search.answers(end, &[], None).0);
            }
            memory.truncate(MEMORY_CAP);
            search.score(&root, &memory, i64::MIN, None);
            let known = search.values.borrow().clone();
            for end in &ends {
                if end.outcome().is_some() {
                    continue;
                }
                let turn = after_turn(end);
                let exact = memory.iter().map(|reply| {
                    let value = search.value(&then_reply(&turn, &reply.commands));
                    value + search.credit(end)
                });
                let exact = exact.min().unwrap();
                let score = search.score(end, &memory, i64::MIN, Some((&root, &known)));
                assert!(score >= exact, "seed {seed}: {score} for {exact}");
                tried += 1;
                same += usize::from(score == exact);
                near += usize::from(score <= exact + 10);
                let values = search.values.borrow();
                fewer += values.iter().zip(&known).filter(|(a, b)| a == b).count();
                replies += memory.len();
            }
        }
    }
    assert!(tried > 300, "{tried}");
    assert!(100 * same > 90 * tried, "{same} of {tried}");
    assert!(100 * near > 97 * tried, "{near} of {tried}");
    assert!(4 * fewer > replies, "{fewer} of {replies} left out");
}

/// A search of replies that stops early has found one that leaves the plan no
/// better than the bar, and most stop when the bar is the plan's own score.
#[test]
fn a_search_of_replies_stops_at_one_that_refutes_the_plan() {
    let (mut searched, mut stopped) = (0, 0);
    for seed in 0..4 {
        for root in positions(seed, &[12, 20, 28]) {
            let limit = Limit {
                soft: None,
                hard: None,
                max_evals: u64::MAX,
            };
            let search = Search::new(root.to_act(), false, limit);
            let worst = |replies: &[Reply]| search.rate(&root, replies, i64::MIN, None);
            let (all, whole) = search.answers(&root, &[], None);
            assert!(whole, "no bar stops a search");
            if all.is_empty() {
                continue;
            }
            for bar in [worst(&all), worst(&all) - 50] {
                let (found, whole) = search.answers(&root, &all, Some(bar));
                assert!(whole || worst(&found) <= bar, "seed {seed}: above {bar}");
                searched += 1;
                stopped += usize::from(!whole);
            }
        }
    }
    assert!(3 * stopped > searched, "{stopped} of {searched}");
    assert!(stopped < searched, "{stopped} of {searched}");
}
