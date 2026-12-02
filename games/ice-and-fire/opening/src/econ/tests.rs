use ice_and_fire_engine::{Bits, Command, League, State, CELLS, HQ, SIZE};
use ice_and_fire_referee::map::generate;
use ice_and_fire_referee::League as RefereeLeague;

use crate::test_util::Position;

use super::{
    distances, gap, hq_spot, rules_turn_with, side_index, turn, turn_with, unit_return, Buy,
    Params, GAP,
};

/// The HQ spot weight the test tries.
const HQ_SPOT_TEST: i64 = 6;

/// The start of the game on the referee's Bronze map of `seed`.
fn start(seed: u64) -> State {
    let map = generate(seed, RefereeLeague::Bronze);
    State::new(&map.void, &map.mine_spots, League::Bronze)
}

/// The cell of `(x, y)`.
fn at(x: u8, y: u8) -> usize {
    usize::from(y) * SIZE + usize::from(x)
}

/// Plays the opening for both sides from the start of the map of `seed`,
/// calling `check` on each state and the opening's commands for it, until the
/// opening ends. Returns the state at which it ended.
fn play_opening(seed: u64, mut check: impl FnMut(&State, &[Command])) -> State {
    let mut state = start(seed);
    while let Some(commands) = turn(&state) {
        check(&state, &commands);
        state.play_turn(&commands);
        assert!(
            state.game_turn() <= 30,
            "seed {seed}: the opening never ends"
        );
    }
    state
}

#[test]
fn every_command_of_the_opening_is_accepted_in_order() {
    for seed in 1..=60 {
        play_opening(seed, |state, commands| {
            let mut scratch = state.clone();
            for &command in commands {
                assert!(
                    scratch.apply(command),
                    "seed {seed}, turn {}: {command:?} refused",
                    state.game_turn()
                );
            }
        });
    }
}

#[test]
fn the_opening_ends_when_the_territories_are_near() {
    for seed in 1..=60 {
        let end = play_opening(seed, |state, _| assert!(gap(state) > GAP));
        assert!(
            end.outcome().is_some() || gap(&end) <= GAP,
            "seed {seed}: the opening stopped at a gap of {}",
            gap(&end)
        );
        assert!(turn(&end).is_none());
    }
}

#[test]
fn units_take_free_cells_and_never_the_same_one() {
    for seed in 1..=60 {
        play_opening(seed, |state, commands| {
            let me = state.to_act();
            let free = state.map().valid.and_not(state.owned(0) | state.owned(1));
            let mut scratch = state.clone();
            let mut taken = Bits::EMPTY;
            for &command in commands {
                let before = scratch.owned(me);
                scratch.apply(command);
                let new = scratch.owned(me).and_not(before);
                assert!((new & taken).is_empty(), "seed {seed}: a cell taken twice");
                assert_eq!(
                    new.and_not(free),
                    Bits::EMPTY,
                    "seed {seed}: a cell not free"
                );
                taken |= new;
            }
            // A unit with a free neighbour at the start of the turn moves,
            // unless the turn's other commands took all its free neighbours.
            for from in state.movable_units().iter() {
                let options = (Bits::cell(from).neighbours() & free).and_not(taken);
                if !options.is_empty() {
                    let (id, _) = state.unit_at(from).expect("a unit");
                    assert!(
                        commands
                            .iter()
                            .any(|c| matches!(c, Command::Move { id: moved, .. } if *moved == id)),
                        "seed {seed}, turn {}: unit {id} stayed beside a free cell",
                        state.game_turn()
                    );
                }
            }
        });
    }
}

#[test]
fn the_opening_trains_level_1_only_and_keeps_its_income() {
    for seed in 1..=60 {
        play_opening(seed, |state, commands| {
            for command in commands {
                if let Command::Train { level, .. } = command {
                    assert_eq!(*level, 1, "seed {seed}");
                }
            }
            let me = state.to_act();
            let mut scratch = state.clone();
            for &command in commands {
                scratch.apply(command);
            }
            assert!(scratch.income(me) >= 0, "seed {seed}: income below 0");
            assert!(scratch.gold(me) >= 0, "seed {seed}");
        });
    }
}

#[test]
fn the_first_turn_trains_two_units_next_to_the_start() {
    for seed in 1..=20 {
        let mut state = start(seed);
        for (seat, hq) in HQ.into_iter().enumerate() {
            let commands = turn(&state).expect("the opening plays the first turn");
            let cells: Vec<usize> = commands
                .iter()
                .filter_map(|c| match *c {
                    Command::Train { level: 1, x, y } => Some(at(x, y)),
                    _ => None,
                })
                .collect();
            assert_eq!(cells.len(), 2, "seed {seed}, seat {seat}: {commands:?}");
            for cell in cells {
                // Within two steps of the HQ (a training may follow another),
                // one more for blue, which starts on (11, 10) as well.
                assert!(
                    state.map().distance(hq, cell) <= 2 + seat as u8,
                    "seed {seed}, seat {seat}: a training at {cell}"
                );
            }
            state.play_turn(&commands);
        }
    }
}

#[test]
fn a_mine_is_built_next_to_the_hq_when_the_opening_lasts() {
    // On most maps the mine spot next to the HQ, (1, 0) for red and
    // (10, 11) for blue, gets its mine before the opening ends.
    let mut built = 0;
    for seed in 1..=60 {
        let end = play_opening(seed, |_, _| {});
        for (seat, (x, y)) in [(0, (1, 0)), (1, (10, 11))] {
            if (end.mines() & end.owned(seat)).test(at(x, y)) {
                built += 1;
            }
        }
    }
    assert!(built >= 30, "{built} mines of 120 next to the HQs");
}

#[test]
fn a_unit_pays_back_after_five_turns_of_new_cells() {
    // A unit that takes k cells, one a turn, returns k*h - k(k+1)/2 - 10.
    assert_eq!(unit_return(10, 0), -10);
    assert_eq!(unit_return(10, 1), -1);
    assert_eq!(unit_return(5, 4), 0);
    assert_eq!(unit_return(6, 5), 5);
    // At most h - 1 cells count before the horizon.
    assert_eq!(unit_return(5, 9), unit_return(5, 4));
}

#[test]
fn distances_and_gap_count_steps_over_the_map() {
    let state = start(1);
    let from_red = distances(&state, Bits::cell(HQ[0]));
    assert_eq!(from_red[HQ[0]], 0);
    assert_eq!(from_red[at(1, 0)], 1);
    assert_eq!(
        from_red[HQ[1]],
        state.map().distance(HQ[0], HQ[1]),
        "the same distance as the map's"
    );
    // At the start, red owns its HQ and blue (11, 11) and (11, 10).
    assert_eq!(gap(&state), state.map().distance(HQ[0], at(11, 10)));
}

#[test]
fn the_crowd_term_spreads_the_units() {
    // E051: each of our units next to a cell lowers its value by `crowd`,
    // so that units stand next to each other less often. Both sides play
    // the opening's rules with the plan bot's usual shape weights for 6
    // turns each on 40 maps.
    let next_to_share = |crowd: i64| {
        let params = Params {
            crowd,
            ..Params::V003.with_shape(2, 3, 0).with_course(4, 1)
        };
        let (mut next_to, mut units) = (0usize, 0usize);
        for seed in 1..=40 {
            let mut state = start(seed);
            for _ in 0..12 {
                if state.outcome().is_some() || gap(&state) <= GAP {
                    break;
                }
                let me = state.to_act();
                state.play_turn(&turn_with(&state, &params, Buy::Payback));
                let ours = state.units(me);
                units += ours.count() as usize;
                next_to += ours
                    .iter()
                    .filter(|&cell| !(Bits::cell(cell).neighbours() & ours).is_empty())
                    .count();
            }
        }
        (next_to, units)
    };
    let (spread, spread_units) = next_to_share(2);
    let (packed, packed_units) = next_to_share(0);
    assert!(spread_units > 0 && packed_units > 0);
    // spread / spread_units < packed / packed_units, without division.
    assert!(
        spread * packed_units < packed * spread_units,
        "crowd 2: {spread} of {spread_units}, crowd 0: {packed} of {packed_units}"
    );
}

// --- E130: symmetric ties and the HQ spot ---

/// `cell` after the half-turn of the map, (x, y) to (11 - x, 11 - y).
fn mirror(cell: usize) -> usize {
    CELLS - 1 - cell
}

fn mirrored(cells: Bits) -> Bits {
    let mut out = Bits::EMPTY;
    for c in cells.iter() {
        out.set(mirror(c));
    }
    out
}

/// The positions after `turns` turns of the side `seat` alone, the other
/// side passing, with the opening's `params`, from the start of the map.
fn alone(seed: u64, seat: usize, params: &Params, turns: usize) -> Vec<State> {
    let mut state = start(seed);
    let mut out = Vec::new();
    for _ in 0..turns {
        for side in 0..2 {
            let commands = if side == seat {
                rules_turn_with(&state, params)
            } else {
                Vec::new()
            };
            state.play_turn(&commands);
        }
        out.push(state.clone());
    }
    out
}

/// A position of the referee's map of `seed` that its half-turn maps to
/// itself with the seats swapped: red holds the cells within `radius` steps
/// of its HQ along the rows (x + y at most `radius`) and blue the mirror,
/// each with a unit on `unit` if it is not void, and the gold that makes
/// blue's turn start with the same as red's, and the map's
/// mine spots. Red is to act in the first state, blue in the second, after
/// red passes: each sees the other's half-turn mirror.
fn symmetric_position(seed: u64, radius: usize, unit: Option<(usize, usize)>) -> (State, State) {
    let map = generate(seed, RefereeLeague::Bronze);
    // The cells connected to the HQ within the radius.
    let mut held = vec![0usize];
    let mut next = 0;
    while next < held.len() {
        let (x, y) = (held[next] % SIZE, held[next] / SIZE);
        next += 1;
        let around = [
            (x + 1, y),
            (x, y + 1),
            (x.wrapping_sub(1), y),
            (x, y.wrapping_sub(1)),
        ];
        for (nx, ny) in around {
            let cell = ny.wrapping_mul(SIZE).wrapping_add(nx);
            if nx < SIZE
                && ny < SIZE
                && nx + ny <= radius
                && !map.void[cell]
                && !held.contains(&cell)
            {
                held.push(cell);
            }
        }
    }
    let mut rows = Vec::new();
    for y in 0..SIZE {
        let mut row = String::new();
        for x in 0..SIZE {
            let near = held.contains(&(y * SIZE + x));
            let far = held.contains(&((SIZE - 1 - y) * SIZE + SIZE - 1 - x));
            row.push(if map.void[y * SIZE + x] {
                '#'
            } else if near {
                'O'
            } else if far {
                'X'
            } else {
                '.'
            });
        }
        rows.push(row);
    }
    let mut units = Vec::new();
    if let Some((x, y)) = unit {
        if held.contains(&(y * SIZE + x)) {
            units.push((0, 1, 1, x as u8, y as u8));
            units.push((1, 2, 1, (SIZE - 1 - x) as u8, (SIZE - 1 - y) as u8));
        }
    }
    let rows: [&str; 12] = std::array::from_fn(|i| rows[i].as_str());
    let mut spots = format!("{}\n", map.mine_spots.len());
    for &(x, y) in &map.mine_spots {
        spots.push_str(&format!("{x} {y}\n"));
    }
    let make = |gold: [i64; 2]| {
        Position {
            rows,
            gold,
            buildings: &[],
            units: &units,
        }
        .state_with_spots(&spots)
    };
    // Blue's income is added when its turn starts, so red, which passes,
    // holds that much more.
    let income = make([20, 20]).income(0);
    let red = make([20 + income, 20]);
    let mut blue = red.clone();
    blue.play_turn(&[]);
    (red, blue)
}

/// The positions of [`symmetric_position`] that the tests play from.
fn symmetric_positions() -> Vec<(u64, State, State)> {
    let mut out = Vec::new();
    for seed in 1..=40 {
        for radius in 1..=4 {
            for unit in [None, Some((0, 1)), Some((1, 1)), Some((2, 0))] {
                let (red, blue) = symmetric_position(seed, radius, unit);
                out.push((seed, red, blue));
            }
        }
    }
    out
}

fn sym_params() -> Params {
    Params {
        symmetric: true,
        ..Params::V003
    }
}

#[test]
fn side_index_mirrors_blue_only_when_on() {
    assert_eq!(side_index(true, 0, 5), 5);
    assert_eq!(side_index(true, 1, 5), 138);
    assert_eq!(side_index(false, 1, 5), 5);
    assert_eq!(hq_spot(0), at(1, 0));
    assert_eq!(hq_spot(1), at(10, 11));
    assert_eq!(mirror(hq_spot(0)), hq_spot(1));
}

/// What `commands` do to `state`: the position after them.
fn after(state: &State, commands: &[Command]) -> State {
    let mut next = state.clone();
    for &command in commands {
        assert!(next.apply(command), "{command:?}");
    }
    next
}

/// Whether blue's opening on the second state is the mirror of red's on the
/// first: the positions they reach are each other's half-turn.
fn blue_mirrors_red(params: &Params, red: &State, blue: &State) -> bool {
    let r = after(red, &rules_turn_with(red, params));
    let b = after(blue, &rules_turn_with(blue, params));
    mirrored(r.owned(0)) == b.owned(1)
        && mirrored(r.units(0)) == b.units(1)
        && mirrored(r.mines() & r.owned(0)) == b.mines() & b.owned(1)
        && r.gold(0) == b.gold(1)
        && r.units(0)
            .iter()
            .all(|c| r.unit_level(c) == b.unit_level(mirror(c)))
}

#[test]
fn the_symmetric_positions_are_mirrors() {
    for (seed, red, blue) in symmetric_positions() {
        assert_eq!(mirrored(red.owned(0)), blue.owned(1), "seed {seed}");
        assert_eq!(mirrored(red.units(0)), blue.units(1), "seed {seed}");
        assert_eq!(red.gold(0), blue.gold(1), "seed {seed}");
        assert_eq!(red.game_turn(), blue.game_turn(), "seed {seed}");
        assert_eq!(red.to_act(), 0);
        assert_eq!(blue.to_act(), 1);
    }
}

#[test]
fn with_symmetric_ties_blue_plays_the_mirror_of_red() {
    let params = sym_params();
    for (seed, red, blue) in symmetric_positions() {
        assert!(
            blue_mirrors_red(&params, &red, &blue),
            "seed {seed}: blue does not mirror red"
        );
    }
}

#[test]
fn without_symmetric_ties_blue_differs_on_some_position() {
    let params = Params {
        symmetric: false,
        ..Params::V003
    };
    let differs = symmetric_positions()
        .iter()
        .any(|(_, red, blue)| !blue_mirrors_red(&params, red, blue));
    assert!(
        differs,
        "the control never differs, the test proves nothing"
    );
}

#[test]
fn the_hq_spot_weight_takes_the_spot_by_turn_two_for_both_seats() {
    for seed in 1..=40 {
        for seat in 0..2 {
            let params = Params {
                hq_spot: HQ_SPOT_TEST,
                ..sym_params()
            };
            let game = alone(seed, seat, &params, 2);
            let spot = hq_spot(seat);
            let state = game.last().expect("two turns");
            assert!(
                state.map().spots.test(spot),
                "seed {seed}: the HQ spot is a spot"
            );
            assert!(
                state.owned(seat).test(spot),
                "seed {seed}, seat {seat}: the HQ spot is not ours by turn 2"
            );
        }
    }
}
