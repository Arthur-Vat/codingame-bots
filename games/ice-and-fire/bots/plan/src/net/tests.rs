use cg_core::rng::Rng;
use ice_and_fire_engine::{Command, League, State};
use ice_and_fire_referee::League as RefereeLeague;

use super::*;
use crate::tests::position;

/// Forgets the positions seen, so that the next sums are made from nothing.
fn forget() {
    RINGS.with(|rings| *rings.borrow_mut() = [Rings::new(), Rings::new()]);
    SCORES.with(|scores| scores.borrow_mut().clear());
}

fn points(state: &State) -> i64 {
    super::points(state, margins_and_reaches(state), |_, _| false).0
}

/// Red holds the two top rows with a unit at the front, blue the two bottom
/// ones with a tower guarding its front.
fn board() -> State {
    let mut rows = ["............"; 12];
    rows[0] = "OOOOOOOOOOOO";
    rows[1] = "OOOOO.......";
    rows[2] = "xxx.........";
    rows[10] = ".......XXXXX";
    rows[11] = "XXXXXXXXXXXX";
    position(rows, [25, 12], &[(0, 1, 1, 4, 1), (1, 2, 2, 7, 10)])
}

/// The largest weight of a cell or of the second layer, once the network's last
/// layer is seen to hold something and no sum of the second to need over 32 bits.
fn largest<const H: usize, const V: usize, const D: usize>(net: &Net<H, V, D>) -> u16 {
    assert!(net.out.iter().any(|w| *w != 0.0));
    for rows in net.dense.iter().flatten() {
        // A unit's value is at most 1024, and so is what parts it from its twin's.
        let most = rows.iter().zip([2048, 1024]);
        let most =
            most.map(|(row, most)| row.iter().map(|w| i64::from(w.abs()) * most).sum::<i64>());
        assert!(most.sum::<i64>() * (V as i64) < i64::from(i32::MAX));
    }
    let dense = net.dense.iter().flatten().flatten().flatten();
    // What each bitboard adds to a cell, in the steps of [`FINER`].
    let mut cells = 0;
    for plane in 0..PLANES {
        let factors = net.factors(&[plane]);
        for row in (0..CELLS).map(|cell| net.row(cell, &factors)) {
            let weights = row.0.as_flattened().iter().flat_map(|half| &half.0);
            let most = weights.map(|w| w.unsigned_abs()).max().unwrap();
            cells = cells.max(most * FINER as u16);
        }
    }
    let dense = dense.map(|w| w.unsigned_abs()).max().unwrap();
    dense.max(cells)
}

#[test]
fn the_weights_are_read_to_the_last_byte() {
    let mut reader = packed();
    let wide: Net<WIDE, { VIEWS[0] }, { KEPT[0] }> = Net::new(&mut reader, BOARDS[0]);
    let small: Net<HIDDEN, { VIEWS[1] }, { KEPT[1] }> = Net::new(&mut reader, BOARDS[1]);
    assert_eq!(reader.digits.next(), None);
    // No weight of a cell is at the end of its range: none was cut there.
    for largest in [largest(&wide), largest(&small)] {
        assert!(largest < i16::MAX as u16 / 2, "{largest}");
    }
}

/// The cells of `state` that are not as in `cells`, which become its cells, and
/// whether the map is another one.
pub(super) fn changes(cells: &mut Cells, state: &State, reaches: Reaches) -> (Vec<Change>, bool) {
    let (digits, mut changes) = (cells::digits(state, reaches), Vec::new());
    // Made in another place than that of the last ones, which hold something else.
    let (last, mut rows) = (*cells, Rows::new());
    rows.on(state);
    let other =
        NET.with(|nets| cells.follow(&last, (state, &digits), (nets, &mut rows), &mut changes));
    (changes, other)
}

/// The bitboards that the networks read, by what they read of each cell.
fn planes(state: &State, reaches: Reaches) -> [Bits; PLANES] {
    let mut planes = [Bits::EMPTY; PLANES];
    let fixed = cells::fixed(state);
    for (cell, [_, kind], _) in changes(&mut Cells::NONE.clone(), state, reaches).0 {
        for plane in cells::on(kind, fixed[cell]) {
            assert!(!planes[plane].test(cell));
            planes[plane].set(cell);
        }
    }
    planes
}

/// What a network says of the positions of `states`, each told by its margins and
/// reaches, from what it kept of the one before or, when `fresh`, from nothing.
fn outputs<const H: usize, const V: usize, const D: usize>(
    net: &Net<H, V, D>,
    states: &[(State, [i64; 2], Reaches)],
    fresh: bool,
) -> Vec<f32> {
    // One for each side to act.
    let mut lasts = [(Cells::NONE, Last::NONE), (Cells::NONE, Last::NONE)];
    let mut output = |(state, margins, reaches): &(State, [i64; 2], Reaches)| {
        let me = state.to_act();
        if fresh {
            lasts[me] = (Cells::NONE, Last::NONE);
        }
        let (cells, last) = &mut lasts[me];
        let (mut changes, other) = changes(cells, state, *reaches);
        if other {
            *last = Last::NONE;
        }
        // The rows of this network, made for each change.
        let fixed = cells::fixed(state);
        let mut rows = Vec::new();
        for (cell, kinds, places) in &mut changes {
            let cell = if me == 1 { CELLS - 1 - *cell } else { *cell };
            for (kind, place) in kinds.iter().zip(places) {
                *place = rows.len() as u16;
                rows.push(match *kind {
                    // Out of the map, where a cell counts for nothing, as in [`Rows`].
                    cells::VOID => Last::<H, V>::NONE.sums,
                    kind => net.row(cell, &net.factors(&cells::on(kind, fixed[cell]))),
                });
            }
        }
        let numbers = globals(state, *margins, reaches[0]);
        let at = ((state.game_turn() as f32 - 4.0) / 2.0).clamp(0.0, 6.999);
        let from = *last;
        net.output((&from, last), (&rows, &changes), &numbers, at)
    };
    states.iter().map(&mut output).collect()
}

/// The positions of four games of the greedy turns, some commands left out.
pub(super) fn games() -> Vec<State> {
    let mut rng = Rng::new(218);
    let mut states = Vec::new();
    for seed in 0..4 {
        let map = ice_and_fire_referee::map::generate(seed, RefereeLeague::Bronze);
        let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
        while state.outcome().is_none() && states.len() < 200 {
            let mut commands = Vec::new();
            ice_and_fire_policy::greedy_turn(&state, &mut commands);
            for command in commands {
                // One in four left out, so that the games vary; those that
                // needed it are refused.
                if rng.below(4) > 0 {
                    state.apply(command);
                }
            }
            state.end_turn();
            states.push(state.clone());
        }
    }
    states
}

#[test]
fn a_score_does_not_depend_on_the_positions_seen_before() {
    let states = games();
    assert!(states.len() > 30);
    forget();
    // In the order of the games, then each far from the one before.
    let one: Vec<i64> = states.iter().map(points).collect();
    let far = |i: usize| i * 37 % states.len();
    let mut mixed = vec![0; states.len()];
    for i in 0..states.len() {
        mixed[far(i)] = points(&states[far(i)]);
    }
    let fresh: Vec<i64> = states
        .iter()
        .map(|state| {
            forget();
            points(state)
        })
        .collect();
    assert_eq!(one, fresh);
    assert_eq!(mixed, fresh);
}

#[test]
fn the_sums_stay_far_from_the_ends_of_16_bits() {
    let mut largest = 0;
    for state in games() {
        points(&state);
        RINGS.with(|rings| {
            let rings = &rings.borrow()[state.to_act()];
            let small = rings.small.kept.iter().map(|(_, last)| &last.sums.0);
            let small = small.flat_map(|sums| sums.as_flattened());
            let wide = rings.wide.kept.iter().map(|(_, (last, _))| &last.sums.0);
            let halves = small.flat_map(|half| &half.0);
            let sums = halves.chain(wide.flat_map(|sums| sums.as_flattened()).flat_map(|h| &h.0));
            largest = largest.max(sums.map(|sum| sum.unsigned_abs()).max().unwrap());
        });
    }
    assert!(largest > 256 && largest < 16_000, "{largest}");
}

#[test]
fn a_score_is_the_opposite_for_the_other_seat() {
    let state = board();
    assert_ne!(score(&state, 0), 0);
    assert_eq!(score(&state, 0), -score(&state, 1));
    // Again, from the scores kept.
    assert_eq!(score(&state, 0), -score(&state, 1));
}

#[test]
fn a_score_out_of_its_bounds_may_be_one_networks() {
    let mut alone = 0;
    for state in games() {
        if state.outcome().is_some() {
            continue;
        }
        forget();
        let whole = score(&state, 0);
        // A score kept from one network answers only for the bounds it is
        // far from.
        for (low, high) in [(whole + 100, i64::MAX), (i64::MIN, whole - 100)] {
            forget();
            let (value, _) = score_between(&state, 0, low, high);
            alone += usize::from(value != whole);
            // Nothing was asked before: the margin of a first guess, which
            // follows the turn since E225, 20 points at every turn before.
            let (_, sure) = trust(0.0, 0.0, state.game_turn() as f32);
            assert!(sure >= 11);
            let (low, high) = (low.saturating_sub(sure), high.saturating_add(sure));
            assert!(value == whole || value <= low || value >= high);
            assert_eq!(score(&state, 0), whole);
        }
    }
    assert!(alone > 100, "{alone}");
}

/// The margins of a guess, in points: without a gap kept, with one of a position
/// so far, and for a guess kept from other bounds.
#[test]
fn a_guess_is_trusted_by_what_changed() {
    // No gap: the turn alone.
    assert_eq!(trust(0.0, 0.0, 4.0), (0.0, 18));
    assert_eq!(trust(0.0, 9.0, 10.0), (0.0, 27));
    assert_eq!(trust(0.0, 0.0, 20.0), (0.0, 41));
    // A gap: less of it, and a wider margin, the more cells differ.
    assert_eq!(trust(0.1, 0.0, 20.0), (1.0, 0));
    assert_eq!(trust(0.1, 50.0, 20.0).0, 0.5);
    assert_eq!(trust(0.1, 4.0, 10.0).1, 4);
    assert_eq!(trust(0.1, 25.0, 20.0).1, 21);
    // Kept: the turn and a 32nd of the guess, at most 40.
    assert!(settles(320, i64::MIN, 300, 10) && !settles(318, i64::MIN, 300, 10));
    assert!(settles(-320, -300, i64::MAX, 10) && !settles(-318, -300, i64::MAX, 10));
    assert!(settles(900, i64::MIN, 860, 30) && !settles(900, i64::MIN, 861, 30));
}

#[test]
fn the_planes_of_a_position() {
    let state = board();
    let planes = planes(&state, [[Bits::EMPTY; 2]; 2]);
    let count = |i: usize| planes[i].iter().count();
    // Free, ours active, ours inactive, theirs active, theirs inactive.
    assert_eq!([count(1), count(2), count(3), count(4)], [17, 0, 17, 3]);
    assert_eq!(count(0), 144 - 37);
    // Our level-1 unit, their level-2 one.
    assert_eq!([count(5), count(6), count(8), count(9)], [1, 0, 0, 1]);
    // Our front: the cells above the three of theirs, each with one.
    assert_eq!([count(32), count(33)], [3, 0]);
}

#[test]
fn a_finished_game_and_a_threat_outweigh_the_network() {
    // Blue's HQ is next to red's level-1 unit: red, to act, can take it.
    let mut rows = ["............"; 12];
    rows[0] = "O...........";
    for row in &mut rows[1..11] {
        *row = "O...........";
    }
    rows[11] = "OOOOOOOOOOOX";
    let near = position(rows, [0, 0], &[(0, 1, 1, 10, 11)]);
    let mut far = rows;
    far[11] = "OOOOOOOOOO.X";
    let far = position(far, [0, 0], &[(0, 1, 1, 0, 0)]);
    assert!(can_take_hq_now(&near, 0) && !can_take_hq_now(&far, 0));
    assert!(score(&near, 0) >= points(&near) + WIN_NOW);
    let mut won = near.clone();
    assert!(won.apply(Command::Move {
        id: 1,
        x: 11,
        y: 11
    }));
    assert_eq!([score(&won, 0), score(&won, 1)], [WIN, -WIN]);
}

#[test]
fn the_mark_of_a_key_tells_every_bit_and_word_apart() {
    let mut seen = std::collections::HashSet::new();
    for state in games() {
        let key = eval_words(&state, 0);
        seen.insert(mark(&key));
        // One bit, then the same bit of two words: what a sum of the words
        // each times a constant would confuse for the highest bits.
        for word in 0..KEY_WORDS {
            for bit in [0, 1, 31, 62, 63] {
                let mut other = key;
                other[word] ^= 1 << bit;
                assert!(seen.insert(mark(&other)));
                other[(word + 1) % KEY_WORDS] ^= 1 << bit;
                assert!(seen.insert(mark(&other)));
            }
        }
    }
}

#[cfg(feature = "analysis")]
#[test]
fn the_hand_made_share_is_the_evaluation_without_its_threats_and_dropped_terms() {
    use crate::eval::whole::{cut_threat, eval_from, kill_threat, killable_relief, over, stuck};
    use crate::eval::{threat_points, PRESS_LATE, WEIGHTS};
    // E222: the terms that earned nothing beside the networks. The weighted
    // ones: the towers, the standing threat, the debt, the shape, the idle
    // units, the mines, and the two that were already off; since E227 the walls
    // of towers too.
    let mut kept = WEIGHTS;
    for dropped in [4, 6, 7, 8, 10, 12, 13, 15, 16] {
        kept[dropped] = 0;
    }
    let mut without_pressure = kept;
    without_pressure[5] = 0;
    let mut compared = 0;
    let mut differ = 0;
    let mut pressed = 0;
    for state in games() {
        let me = state.to_act();
        let (margins, [reaches, _]) = margins_and_reaches(&state);
        if state.outcome().is_some()
            || takes_hq_now(&state, margins[0])
            || known::threatens_hq(&state, margins[1])
        {
            continue;
        }
        // Those without a weight: the level-1 units over the limit, and the
        // threats of cuts and of kills; since E227 the level-1 units with
        // nothing to take, and in the threats the movers that can be taken first.
        let ours = reaches[1] & state.active(me);
        let theirs = reaches[0] & state.active(1 - me);
        let movers = [me, 1 - me].map(|side| movers_from(&state, side, MARGIN_MOVER_LEVEL));
        let relief = killable_relief(&state, me, &movers, &reaches);
        let threats = |points: i64| points * WEIGHTS[11] / 100;
        let dropped = over(&state, 1 - me) - over(&state, me)
            + cut_threat(&state, me, ours, theirs)
            + kill_threat(&state, me, ours, theirs)
            + stuck(&state, 1 - me)
            - stuck(&state, me)
            + threats(threat_points(ours, theirs) + relief)
            - threats(threat_points(ours, theirs));
        let share = eval_beside(&state, me, margins, reaches);
        // From the margins and the reaches that the bot reads.
        let whole = |weights| {
            eval_from(&state, me, weights, |_, side, _| {
                let at = usize::from(side != me);
                (margins[at], reaches[at])
            })
        };
        // E228: after game turn 8, a part of the pressure term only.
        let pressure = whole(&kept) - whole(&without_pressure);
        let late = state.game_turn() > 8;
        let left = pressure * if late { PRESS_LATE } else { 100 } / 100;
        let rest = whole(&without_pressure) - dropped;
        assert_eq!(share, rest + left);
        compared += 1;
        pressed += usize::from(late && left != pressure);
        differ += usize::from(share != whole(&WEIGHTS));
    }
    assert!(
        differ > 20,
        "{differ} positions where a dropped term counts"
    );
    assert!(compared > 50, "{compared} positions compared");
    assert!(pressed > 20, "{pressed} with a part of the pressure term");
}

/// The training reads the same bitboards and numbers of a position as the
/// network does here, and the packed weights are of the same shape.
#[cfg(feature = "analysis")]
#[test]
fn the_training_reads_what_the_network_reads() {
    use ice_and_fire_trainer::{inputs, record::Record};
    let turned = |bits: Bits| {
        let cells = bits.iter().map(|cell| CELLS - 1 - cell);
        cells.fold(Bits::EMPTY, |all, cell| all | Bits::cell(cell))
    };
    let mut blue = 0;
    for state in games() {
        let known = known::known(&state);
        let record = Record::new(&state, &known, 0, 0);
        let mut expected = planes(&state, [known.reaches, known.cheap]);
        if state.to_act() == 1 {
            blue += 1;
            expected = expected.map(turned);
        }
        assert_eq!(inputs::planes(&record), expected.map(Bits::words));
        let numbers = globals(&state, known.margins, known.reaches);
        let numbers: [f32; GLOBALS] = std::array::from_fn(|k| numbers[k] as f32 / PER[k]);
        assert_eq!(inputs::numbers(&record), numbers);
        assert_eq!(known.wins, takes_hq_now(&state, known.margins[0]));
    }
    assert!(blue > 10, "{blue}");
}

/// The first layer's sums, kept from position to position, are those that a
/// network which saw nothing before finds, and so is the output.
#[test]
fn the_sums_kept_are_those_of_a_first_look() {
    let states: Vec<_> = (games().into_iter())
        .map(|state| {
            let (margins, reaches) = margins_and_reaches(&state);
            (state, margins, reaches)
        })
        .collect();
    NET.with(|(wide, small)| {
        assert_eq!(outputs(wide, &states, false), outputs(wide, &states, true));
        assert_eq!(
            outputs(small, &states, false),
            outputs(small, &states, true)
        );
    });
}

/// A position goes on from the nearest of those kept, which stays, and is made in
/// the free place; the oldest's place is the next free one.
#[test]
fn the_nearest_position_is_found() {
    let mut ring = Ring::new(|| 0);
    let states = games();
    let digits = |state: &State| cells::digits(state, margins_and_reaches(state).1);
    let mut at = Vec::new();
    for (i, state) in states[..=RING].iter().enumerate() {
        if i == RING {
            // The ring is full: every position is found where it was made.
            for (state, &at) in states.iter().zip(&at) {
                assert_eq!(ring.nearest(&digits(state)), (at, 0));
            }
        }
        let (from, _) = ring.nearest(&digits(state));
        let [(last, _), (cells, seen)] = ring.step(from);
        changes(cells, state, margins_and_reaches(state).1);
        assert!(last.far(&digits(state)) > 0);
        *seen = i + 1;
        at.push(ring.places[i % RING]);
        assert_eq!(ring.kept[at[i]].1, i + 1);
    }
    // One more: all but the first are found, and the last, made in the free place.
    assert!(ring.nearest(&digits(&states[0])).1 > 0);
    for (state, &at) in states.iter().zip(&at).skip(1) {
        assert_eq!(ring.nearest(&digits(state)), (at, 0));
    }
    let mut kept: Vec<_> = ring.places[..RING]
        .iter()
        .map(|&at| ring.kept[at].1)
        .collect();
    kept.sort_unstable();
    assert_eq!(kept, [2, 3, 4, 5, 6, 7]);
    assert_eq!(ring.places[RING], at[0]);
}

/// The mean squares of the output of a random network of `units` units in the
/// training, which sees positions from `V` sides, and of what the bot's
/// differs by once `H` pairs are packed.
#[cfg(feature = "analysis")]
fn off_once_packed<const H: usize, const V: usize>(
    units: usize,
    seed: u64,
    boards: usize,
) -> (f32, f32) {
    use ice_and_fire_trainer::record::{Known, Record};
    use ice_and_fire_trainer::{net, net::Weights, pack};
    let states = games();
    let known: Vec<_> = states.iter().map(known::known).collect();
    let records: Vec<_> = states
        .iter()
        .zip(&known)
        .map(|(state, known)| Record::new(state, known, 0, 0))
        .collect();
    let mut writer = pack::Writer::default();
    let kind = net::Kind {
        squared: false,
        both: V == 2,
        mixed: boards > 0,
    };
    let random = Weights::random(units, seed, kind);
    let rounded = pack::write(&random, 0.0025, H, &records, &mut writer).unwrap();
    let net: Net<H, V, DENSE> = Net::new(&mut Reader::new(&writer.finish()), boards);
    let told_of = |(state, known): (&State, &Known)| {
        let reaches = [known.reaches, known.cheap];
        (state.clone(), known.margins, reaches)
    };
    let seen: Vec<_> = states.iter().zip(&known).map(told_of).collect();
    let outputs = outputs(&net, &seen, false);
    let (mut told, mut off, mut spread) = (0, 0.0, 0.0);
    for (record, output) in records.iter().zip(outputs) {
        if record.decided() {
            continue;
        }
        let expected = rounded.output(record);
        off += (output - expected).powi(2);
        spread += expected.powi(2);
        told += 1;
    }
    assert!(told > 50, "{told}");
    (spread / told as f32, off / told as f32)
}

/// A network of the training, once packed, gives here the output it has there.
#[cfg(feature = "analysis")]
#[test]
fn a_packed_network_gives_the_training_s_output() {
    for boards in [0, 16] {
        // The first layer's weights are rounded once more here.
        for (spread, off) in [
            off_once_packed::<64, 1>(128, 3, boards),
            off_once_packed::<64, 2>(128, 3, boards),
        ] {
            assert!(off < 0.0001 * spread, "{off} {spread}");
        }
        // So are those of networks that lose units on the way: by less than a tenth
        // of a point, however small a random network's output is.
        for seed in 3..6 {
            for (_, off) in [
                off_once_packed::<HIDDEN, 1>(256, seed, boards),
                off_once_packed::<WIDE, 1>(256, seed, boards),
                off_once_packed::<HIDDEN, 2>(256, seed, boards),
                off_once_packed::<WIDE, 2>(256, seed, boards),
            ] {
                assert!(off.sqrt() * POINTS < 0.1, "seed {seed}: {off}");
            }
        }
    }
}

#[test]
fn the_rows_are_forgotten_before_16_bits_can_name_no_more() {
    let state = board();
    let mut rows = Rows::new();
    assert!(rows.on(&state));
    assert!(!rows.on(&state));
    let (wide, small) = (rows.wide[0], rows.small[0]);
    rows.wide.resize(65_001, wide);
    rows.small.resize(65_001, small);
    assert!(rows.on(&state));
    assert_eq!((rows.wide.len(), rows.small.len()), (1, 1));
    assert!(!rows.on(&state));
}
