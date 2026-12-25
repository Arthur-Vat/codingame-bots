use super::*;
use crate::samples;

fn has(board: Board, cell: usize) -> bool {
    board[cell / 48] >> (cell % 48) & 1 == 1
}

/// The neighbours of `cell` in `board`, one by one.
fn around(board: Board, cell: usize) -> usize {
    let (x, y) = (cell % 12, cell / 12);
    let mut count = 0;
    count += usize::from(y > 0 && has(board, cell.wrapping_sub(12)));
    count += usize::from(y < 11 && has(board, (cell + 12).min(143)));
    count += usize::from(x > 0 && has(board, cell.wrapping_sub(1)));
    count += usize::from(x < 11 && has(board, (cell + 1).min(143)));
    count
}

#[test]
fn neighbours_are_counted_as_one_by_one() {
    for record in samples::records(50, 3) {
        for board in record.boards() {
            let counted = counts(board);
            for cell in 0..144 {
                for (at_least, set) in counted.iter().enumerate() {
                    let expected = around(board, cell) > at_least;
                    assert_eq!(has(*set, cell), expected, "cell {cell}, {at_least}");
                }
            }
        }
    }
}

/// The first bitboards share out the map, and the units and buildings of a
/// side stand on its land.
#[test]
fn the_land_is_shared_out() {
    for record in samples::records(200, 4) {
        let [valid, ..] = record.boards();
        let planes = planes(&record);
        let mut seen = EMPTY;
        for land in &planes[..5] {
            assert!(is_empty(and(seen, *land)), "a cell twice");
            seen = or(seen, *land);
        }
        assert_eq!(seen, valid);
        for (own, theirs) in [(1, [5, 6, 7, 11]), (3, [8, 9, 10, 12])] {
            for plane in theirs {
                assert!(is_empty(less(planes[plane], planes[own])), "{plane}");
            }
        }
    }
}
