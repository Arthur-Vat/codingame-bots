use super::*;
use crate::tests::{position, positions};

/// A plan that plays nothing, whose own replies were searched or not.
fn plan(state: &State, searched: bool) -> Plan {
    Plan {
        commands: Vec::new(),
        end: state.clone(),
        first: None,
        own: searched.then(Vec::new),
        tried: (0, 0),
        probed: false,
    }
}

#[test]
fn short_games_compare_the_choice_and_the_best_plans_whose_replies_were_searched() {
    let mut rows = ["............"; 12];
    rows[0] = "O...........";
    rows[11] = "...........X";
    // A position of its own for each plan, but for plans 5 and 6.
    let searched = [true, false, true, true, true, true, true, true, true];
    let gold = [20, 21, 22, 23, 24, 25, 25, 26, 27];
    let plans: Vec<Plan> = (searched.iter().zip(gold))
        .map(|(&own, gold)| plan(&position(rows, [gold, 20], &[]), own))
        .collect();
    // Plan 1 has the best score but no reply searched, plan 4 no score.
    let scores = [5, 90, 10, 20, 0, 40, 30, 7, 6].map(Some);
    let mut scores = scores.to_vec();
    scores[4] = None;
    // The search's choice comes first whatever its score; plan 6 ends as plan 5.
    assert_eq!(compared(&plans, &scores, 0), [0, 5, 3, 2, 7]);
    assert_eq!(compared(&plans, &scores, 6), [6, 3, 2, 7, 8]);
    assert_eq!(compared(&plans[..2], &scores[..2], 1), [1, 0]);
}

/// The score of an action, some replies left out, is never below the worst
/// reply's and seldom above.
/// On many positions: on the 18 of six seeds, chance alone moved the shares by more
/// than the limits leave (E229).
#[test]
fn the_replies_left_out_seldom_change_the_worst() {
    let (mut tried, mut same, mut near) = (0, 0, 0);
    let (mut fewer, mut replies) = (0, 0);
    for seed in 0..60 {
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
            let mut memory = search.answers(&root, &[]);
            for end in ends.iter().step_by(10) {
                memory.extend(search.answers(end, &[]));
            }
            memory.truncate(MEMORY_CAP);
            if memory.is_empty() {
                // No reply is kept, so none is left out.
                continue;
            }
            search.score(&root, &memory, i64::MIN, None);
            let known = search.values.borrow().clone();
            for end in &ends {
                if end.outcome().is_some() {
                    continue;
                }
                let turn = after_turn(end);
                let exact = memory
                    .iter()
                    .map(|reply| search.value(&then_reply(&turn, &reply.commands)));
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

/// The replies found to the plan that ends in `end`, or the opponent's pass when none
/// is worth playing: the plan has all but won, and its score without a reply is that of
/// another moment, before the opponent's turn.
fn answers_or_pass(search: &Search, end: &State) -> Vec<Reply> {
    let mut found = search.answers(end, &[]);
    if found.is_empty() {
        found.push(search.reply(&after_turn(end), Vec::new()));
    }
    found
}

/// Looking further for replies to the best plan only ever lowers the plans, ends
/// on its own, and says yes when the best plan fell.
#[test]
fn deeper_replies_lower_the_best_plan() {
    let (mut positions_seen, mut fell) = (0, 0);
    for seed in 0..6 {
        for root in positions(seed, &[12, 20, 28]) {
            let limit = Limit {
                soft: None,
                hard: None,
                max_evals: u64::MAX,
            };
            let mut search = Search::new(root.to_act(), false, limit);
            let mut plans = vec![search.climb(&root, &[], &[], true), plan(&root, false)];
            let mut memory = search.answers(&plans[0].end, &[]);
            let before = search.best(&plans, &memory).unwrap().0;
            let yes = search.deepen(&mut plans, &mut memory, usize::MAX);
            let after = search.best(&plans, &memory).unwrap().0;
            assert!(after <= before, "seed {seed}: {before} then {after}");
            assert!(!yes || after < before, "seed {seed}: {before} then {after}");
            assert!(memory.len() <= MEMORY_CAP);
            positions_seen += 1;
            fell += usize::from(yes);
        }
    }
    assert!(
        fell > 0 && fell < positions_seen,
        "{fell} of {positions_seen}"
    );
}

/// The opponent's whole search only ever lowers the plans, finds what the climbs
/// of the replies did not, and answers a plan once.
#[test]
fn the_opponents_whole_search_answers_the_best_plan_once() {
    let (mut positions_seen, mut fell) = (0, 0);
    for seed in 0..6 {
        for root in positions(seed, &[12, 20, 28]) {
            let limit = Limit {
                soft: None,
                hard: None,
                max_evals: 2_000,
            };
            let mut search = Search::new(root.to_act(), false, limit);
            let mut plans = vec![search.climb(&root, &[], &[], true), plan(&root, false)];
            let mut memory = answers_or_pass(&search, &plans[0].end);
            let (before, best) = search.best(&plans, &memory).unwrap();
            let yes = search.probed(&mut plans, &mut memory, limit);
            let (after, _) = search.best(&plans, &memory).unwrap();
            assert!(after <= before, "seed {seed}: {before} then {after}");
            assert!(!yes || after < before, "seed {seed}: {before} then {after}");
            assert!(plans[best].probed && memory.len() <= MEMORY_CAP);
            // Again only for a plan that has become the best.
            for _ in 1..plans.len() {
                search.probed(&mut plans, &mut memory, limit);
            }
            let (_, best) = search.best(&plans, &memory).unwrap();
            assert!(plans[best].probed);
            assert!(!search.probed(&mut plans, &mut memory, limit));
            positions_seen += 1;
            fell += usize::from(yes);
        }
    }
    assert!(
        fell > 0 && fell < positions_seen,
        "{fell} of {positions_seen}"
    );
}

/// A plan refilled from nothing plays by the rules to the end it gives, and is no worse
/// than doing nothing or any one action.
#[test]
fn a_refilled_plan_is_better_than_any_one_action() {
    for seed in 0..6 {
        for root in positions(seed, &[12, 20, 28]) {
            let limit = Limit {
                soft: None,
                hard: None,
                max_evals: u64::MAX,
            };
            let mut search = Search::new(root.to_act(), false, limit);
            let plan = search.refill(root.clone(), Vec::new(), 0, &[]);
            let mut end = root.clone();
            assert!(apply_all(&mut end, &plan.commands), "seed {seed}");
            let words = |state: &State| eval_words(state, root.to_act());
            assert_eq!(words(&end), words(&plan.end), "seed {seed}");
            let score = search.score(&plan.end, &[], i64::MIN, None);
            assert!(score >= search.score(&root, &[], i64::MIN, None));
            let mut actions = Vec::new();
            generate(&root, &mut actions, (MACRO_LENGTH, MACRO_CUTS));
            for action in actions {
                let mut next = root.clone();
                if apply_all(&mut next, action.commands()) {
                    let alone = search.score(&next, &[], i64::MIN, None);
                    assert!(score >= alone, "seed {seed}: {score} under {alone}");
                }
            }
        }
    }
}

/// A mended plan plays by the rules to the end it gives, begins with the rest
/// of the best plan, does not only put back what was taken out, and is no
/// worse than that rest; each command is taken out once.
#[test]
fn a_mended_plan_goes_on_from_the_rest_of_the_best() {
    let (mut mended, mut longer) = (0, 0);
    for seed in 0..4 {
        for root in positions(seed, &[12, 20, 28]) {
            let limit = Limit {
                soft: None,
                hard: None,
                max_evals: u64::MAX,
            };
            let mut search = Search::new(root.to_act(), false, limit);
            let plans = vec![search.climb(&root, &[], &[], true)];
            let memory = answers_or_pass(&search, &plans[0].end);
            let old = plans[0].commands.clone();
            let mut place = (0, 0);
            for at in 0..old.len() {
                let Some(plan) = search.mended(&root, &plans, &memory, &mut place) else {
                    continue;
                };
                let (mut rest, mut kept) = (root.clone(), Vec::new());
                for (index, &command) in old.iter().enumerate() {
                    if index != at && rest.apply(command) {
                        kept.push(command);
                    }
                }
                assert!(plan.commands.starts_with(&kept), "seed {seed}");
                assert_ne!(plan.commands[kept.len()..], old[at..=at], "seed {seed}");
                let mut end = root.clone();
                assert!(apply_all(&mut end, &plan.commands), "seed {seed}");
                let words = |state: &State| eval_words(state, root.to_act());
                assert_eq!(words(&end), words(&plan.end), "seed {seed}");
                let of = |state: &State| {
                    let turn = after_turn(state);
                    let after = memory
                        .iter()
                        .map(|reply| then_reply(&turn, &reply.commands));
                    after.map(|state| search.value(&state)).min().unwrap()
                };
                // The scores that the beam compares leave a few points out.
                assert!(of(&plan.end) >= of(&rest) - 10, "seed {seed}");
                mended += 1;
                longer += usize::from(plan.commands.len() > kept.len());
            }
            assert!(search.mended(&root, &plans, &memory, &mut place).is_none());
        }
    }
    assert!(mended > 50 && longer > mended / 2, "{longer} of {mended}");
}

/// A plan given two actions more keeps its own, plays by the rules to the end it
/// gives, and scores more than it did; each best plan is asked once.
#[test]
fn a_plan_given_two_actions_more_scores_more() {
    let (mut asked, mut found) = (0, 0);
    for seed in 0..8 {
        for root in positions(seed, &[12, 20, 28]) {
            let limit = Limit {
                soft: None,
                hard: None,
                max_evals: u64::MAX,
            };
            let mut search = Search::new(root.to_act(), false, limit);
            let plans = vec![search.climb(&root, &[], &[], true)];
            let memory = answers_or_pass(&search, &plans[0].end);
            let mut seen = Vec::new();
            asked += 1;
            if let Some(plan) = search.paired(&plans, &memory, &mut seen) {
                found += 1;
                let old = &plans[0].commands;
                assert!(plan.commands.starts_with(old), "seed {seed}");
                assert!(plan.commands.len() > old.len(), "seed {seed}");
                let mut end = root.clone();
                assert!(apply_all(&mut end, &plan.commands), "seed {seed}");
                let words = |state: &State| eval_words(state, root.to_act());
                assert_eq!(words(&end), words(&plan.end), "seed {seed}");
                let mut of = |state: &State| search.score(state, &memory, i64::MIN, None);
                assert!(of(&plan.end) > of(&plans[0].end), "seed {seed}");
            }
            assert!(search.paired(&plans, &memory, &mut seen).is_none());
        }
    }
    assert!(found > 2, "{found} of {asked}");
}

/// Of two searches from the same position, the short one's answer gives way to
/// the long one's when that one is better against the replies of both.
#[test]
fn a_short_game_takes_the_better_answer_found_in_another() {
    let limit = |max_evals| Limit {
        soft: None,
        hard: None,
        max_evals,
    };
    let mut changed = 0;
    let mut answered = 0;
    for root in positions(3, &[10, 16, 22]) {
        let found = [10, 400].map(|tries| {
            let mut start = Start::default();
            think_in(&root, limit(tries), &mut start, None);
            (root.clone(), start)
        });
        let search = Search::new(root.to_act(), false, limit(u64::MAX));
        let mut memory = Vec::new();
        for (_, start) in &found {
            remember(&start.memory, &mut memory);
        }
        let rated = |commands: &[Command]| {
            let mut end = root.clone();
            assert!(apply_all(&mut end, commands));
            search.rate(&end, &memory, i64::MIN, None)
        };
        let own = found[0].1.commands.clone();
        let (score, commands) = search.crossed(&root, own.clone(), &found, &[]);
        assert_eq!(score, rated(&commands));
        assert!(score >= rated(&own));
        changed += u32::from(commands != own);
        // Scored against what the other side plays next too.
        let after = then_reply(&root, &commands);
        let mut start = Start::default();
        think_in(&after, limit(2000), &mut start, None);
        let next = [(0, after, start.commands)];
        let (again, _) = search.crossed(&root, own, &found, &next);
        assert!(again <= score);
        answered += u32::from(again < score);
    }
    assert!(changed > 0 && answered > 0);
}

/// A plan mended against the answer of the opponent's search is better than it was
/// against that answer and against the replies found for either.
#[test]
fn a_plan_that_the_opponents_answer_hurts_is_mended_against_it() {
    let limit = |max_evals| Limit {
        soft: None,
        hard: None,
        max_evals,
    };
    let mut mended = 0;
    for root in positions(3, &[10, 16, 22]) {
        let me = root.to_act();
        let mut search = Search::new(me, false, limit(u64::MAX));
        search.salt = salt();
        let mut plan = search.climb(&root, &[], &[], false);
        plan.own = Some(search.answers(&plan.end, &[]));
        let after = after_turn(&plan.end);
        let mut start = Start::default();
        think_in(&after, limit(2000), &mut start, None);
        let answer = search.reply(&after, start.commands.clone());
        let found = [(after, start)];
        let score = (search.final_score(&plan, &[])).min(search.rate(
            &plan.end,
            std::slice::from_ref(&answer),
            i64::MIN,
            None,
        ));
        let new = search.repaired((&root, &[]), (&plan, score), &found, limit(2000));
        if let Some((new, better)) = new {
            assert!(better > score);
            // Not beside no reply at all, which would score it before the opponent's turn.
            let own = new.own.clone().unwrap();
            assert!(search.final_score(&new, &own) >= better);
            assert!(search.rate(&new.end, &[answer], i64::MIN, None) >= better);
            mended += 1;
        }
    }
    assert!(mended > 0);
}
