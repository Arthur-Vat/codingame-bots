use super::*;
use crate::net::tests::{changes, games};
use crate::net::{globals, margins_and_reaches, Cells};

#[test]
fn the_sums_stay_far_from_the_ends_of_16_bits() {
    let near = Near::new();
    let mut seen = [(Cells::NONE, Seen::NONE), (Cells::NONE, Seen::NONE)];
    let mut largest = 0;
    for state in games() {
        let (margins, reaches) = margins_and_reaches(&state);
        let (cells, seen) = &mut seen[state.to_act()];
        let (changes, _) = changes(cells, &state, reaches);
        near.output(
            seen,
            &state,
            &changes,
            &globals(&state, margins, reaches[0]),
        );
        let rows = seen.units.iter().chain(&seen.sums);
        largest = largest.max(
            rows.flat_map(|row| row.0)
                .map(i16::unsigned_abs)
                .max()
                .unwrap(),
        );
    }
    assert!(largest > 256 && largest < 16_000, "{largest}");
}

#[test]
fn a_cells_kind_says_which_bitboards_it_is_on() {
    // Free, ours with a unit of level 2 that the other side can take, theirs
    // cut off, theirs active with a tower, theirs active with a mine.
    let kind = |reach: usize, land: usize, occupant: usize| 64 * reach + 8 * land + occupant;
    assert!(on(kind(0, 0, 0)).is_empty());
    assert_eq!(on(kind(2, 2, 2)), [2, 4, 7, 17]);
    assert_eq!(on(kind(0, 3, 0)), [3]);
    assert_eq!(on(kind(1, 4, 4)), [3, 5, 13, 16]);
    assert_eq!(on(kind(0, 4, 5)), [3, 5, 15]);
}
