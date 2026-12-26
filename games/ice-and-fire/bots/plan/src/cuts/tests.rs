use std::collections::HashSet;

use ice_and_fire_tactics::cut;

use super::*;
use crate::actions::{generate, CUT_LENGTH, MACRO_CUTS, MACRO_LENGTH};
use crate::tests::positions;

/// The positions that a climb asks about, one action apart, get the finder's
/// own answer, and most of them share it.
#[test]
fn the_cache_answers_as_the_finder() {
    let (mut asked, mut keys, mut found) = (0, HashSet::new(), 0);
    for seed in 0..8 {
        for state in positions(seed, &[8, 16, 24, 32]) {
            let mut actions = Vec::new();
            generate(&state, &mut actions, (CUT_LENGTH, MACRO_CUTS));
            let after = actions.iter().filter_map(|action| {
                let mut next = state.clone();
                let taken = action.commands().iter().all(|&command| next.apply(command));
                taken.then_some(next)
            });
            for next in after.chain([state.clone()]) {
                for (length, limit) in [(CUT_LENGTH, MACRO_CUTS), (MACRO_LENGTH, 2 * MACRO_CUTS)] {
                    let gold = next.gold(next.to_act());
                    let expected = cut::cuts(&next, length, gold, limit);
                    assert_eq!(
                        cuts(&next, length, limit),
                        expected,
                        "seed {seed}, {gold} gold"
                    );
                    asked += 1;
                    keys.insert(key(&next, length, limit));
                    found += expected.len();
                }
            }
        }
    }
    assert!(found > 500, "{found} cuts");
    assert!(
        asked > 3 * keys.len() / 2,
        "{asked} asked, {} keys",
        keys.len()
    );
}
