use cg_core::rng::Rng;
use ice_and_fire_engine::League;
use ice_and_fire_referee::map::generate;

use super::*;

/// Positions of the game on `seed`'s Bronze map after `plies` random turns,
/// one after each of `plies`, until the game ends (as the tactics crate's
/// tests draw them).
fn random_positions(seed: u64, league: League, plies: &[u32]) -> Vec<State> {
    let map = generate(seed, ice_and_fire_referee::League::Bronze);
    let mut state = State::new(&map.void, &map.mine_spots, league);
    let mut rng = Rng::new(seed ^ 0x07ac_71c5);
    let mut commands = Vec::new();
    let mut positions = Vec::new();
    let mut played = 0;
    for &until in plies {
        while played < until && state.outcome().is_none() {
            state.random_turn(&mut rng, &mut commands);
            state.play_turn(&commands);
            played += 1;
        }
        if state.outcome().is_some() {
            break;
        }
        positions.push(state.clone());
    }
    positions
}

#[test]
fn every_wall_plays_as_reported() {
    // Each wall's commands are legal in order, cost what it says within the
    // budget and the least cost, and remove the cells and units it reports.
    let mut found = 0;
    for seed in 0..15 {
        for state in random_positions(seed, League::Bronze, &[10, 20, 30]) {
            if state.outcome().is_some() {
                continue;
            }
            let me = state.to_act();
            let budget = state.gold(me);
            for moves in [Moves::None, Moves::Front, Moves::All] {
                for min_cost in [0, budget * 6 / 10] {
                    for wall in walls_spending(&state, budget, 50, moves, min_cost) {
                        let before = holdings(&state, 1 - me);
                        let mut after = state.clone();
                        let mut spent = 0;
                        for &command in &wall.commands {
                            assert!(after.apply(command), "{command:?} of {wall:?}");
                            if let Command::Train { level, .. } = command {
                                spent += 10 * i64::from(level);
                            }
                        }
                        let now = holdings(&after, 1 - me);
                        assert_eq!(spent, wall.cost);
                        assert!(wall.cost <= budget && wall.cost >= min_cost);
                        assert_eq!(before.cells - now.cells, wall.cells);
                        assert_eq!(before.units - now.units, wall.units);
                        assert!(wall.cells > 0 || wall.units > 0);
                        found += 1;
                    }
                }
            }
        }
    }
    assert!(found > 200, "{found} walls");
}

#[test]
fn walls_are_sorted_and_limited() {
    for seed in 0..5 {
        for state in random_positions(seed, League::Bronze, &[20]) {
            let budget = state.gold(state.to_act());
            let all = walls(&state, budget, usize::MAX, Moves::All);
            let some = walls(&state, budget, 2, Moves::All);
            assert!(some.len() <= 2);
            assert_eq!(some, all.iter().take(2).cloned().collect::<Vec<_>>());
            assert!(all.windows(2).all(|w| w[0].score >= w[1].score));
        }
    }
}
