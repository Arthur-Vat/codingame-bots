use super::*;
use crate::samples;

/// Against a walk from cell to cell.
#[test]
fn the_walks_are_those_of_a_plain_search() {
    for record in &samples::records(40, 3) {
        let [valid, spots, ..] = record.boards();
        let on = |board: Board, at: usize| board[at / 48] >> (at % 48) & 1 != 0;
        for from in [cell(0), cell(CELLS - 1), spots] {
            let mut far = [FAR; CELLS];
            let mut next: Vec<usize> = (0..CELLS)
                .filter(|&at| on(valid, at) && on(from, at))
                .collect();
            next.iter().for_each(|&at| far[at] = 0);
            let mut i = 0;
            while i < next.len() {
                let (at, steps) = (next[i], far[next[i]]);
                i += 1;
                let (row, column) = (at / 12, at % 12);
                let sides = [
                    (row > 0).then(|| at - 12),
                    (row < 11).then_some(at + 12),
                    (column > 0).then(|| at - 1),
                    (column < 11).then_some(at + 1),
                ];
                for to in sides.into_iter().flatten() {
                    if on(valid, to) && far[to] == FAR && steps + 1 < FAR {
                        far[to] = steps + 1;
                        next.push(to);
                    }
                }
            }
            let (walked, wide) = walk(valid, from);
            assert_eq!(walked, far);
            assert_eq!(wide.iter().sum::<u32>() as usize, next.len());
        }
    }
}

/// The other side sees the same of each cell from its own corner.
#[test]
fn the_mirror_image_says_the_same() {
    let image = |board: Board| {
        let mut turned = [0; 3];
        each(board, |at| {
            let at = at % 12 * 12 + at / 12;
            turned[at / 48] |= 1 << (at % 48);
        });
        turned
    };
    for record in &samples::records(20, 4) {
        let [valid, spots, ..] = record.boards();
        let (one, other) = (ways(valid, spots), ways(image(valid), image(spots)));
        for at in 0..CELLS {
            assert_eq!(one[at], other[at % 12 * 12 + at / 12]);
        }
    }
}
