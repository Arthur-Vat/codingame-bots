//! Positions for the tests: games of random turns on a map without holes.

use cg_core::rng::Rng;
use ice_and_fire_engine::{Bits, League, State, CELLS};

use crate::record::{Known, Record};

/// `count` records of random games; eight a start, as those of a playout.
pub fn records(count: usize, seed: u64) -> Vec<Record> {
    let mut rng = Rng::new(seed);
    let new = || {
        State::new(
            &[false; CELLS],
            &[(2, 1), (9, 10), (4, 3), (7, 8)],
            League::Bronze,
        )
    };
    // What half of the gold takes has draws of its own.
    let mut other = Rng::new(!seed);
    let (mut state, mut commands) = (new(), Vec::new());
    (0..count)
        .map(|i| {
            state.random_turn(&mut rng, &mut commands);
            state.play_turn(&commands);
            if state.outcome().is_some() || rng.below(40) == 0 {
                state = new();
            }
            let some = |rng: &mut Rng| {
                let cell = Bits::cell(rng.below(CELLS as u64) as usize);
                cell | cell.neighbours() | cell.neighbours().neighbours()
            };
            let reaches = [
                some(&mut rng) | some(&mut rng),
                some(&mut rng) | some(&mut rng),
            ];
            let cheap = reaches.map(|reach| reach & some(&mut other));
            let mut number = |from: i64, count: u64| from + rng.below(count) as i64;
            let known = Known {
                reaches,
                cheap,
                margins: [number(-250, 400), number(-250, 400)],
                cuts: [number(0, 100), number(0, 100)],
                wins: number(0, 20) == 0,
                threatened: number(0, 20) == 0,
            };
            // A score that a network can learn: the land and the income.
            let [me, you] = [state.to_act(), 1 - state.to_act()];
            let land = i64::from(state.owned(me).count()) - i64::from(state.owned(you).count());
            let score = 10 * land + 5 * (state.income(me) - state.income(you));
            let mut record = Record::new(&state, &known, score, i as u32 / 8);
            record.result = (score + number(-40, 81)).signum() as i8;
            record
        })
        .collect()
}
