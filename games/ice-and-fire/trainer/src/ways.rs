//! What each cell is on its map (E229): how far it is from either HQ on foot, how
//! wide the map is at that distance, and the mine spots near. It never changes in a
//! game, so that the bot reads it once.

use crate::net::CELLS;
use crate::Board;

/// The facts of a cell.
pub const WAYS: usize = 14;

/// The 48 low bits: four rows of 12 cells.
const WORD: u64 = (1 << 48) - 1;
const FIRST: u64 = 0x001_001_001_001;
const LAST: u64 = FIRST << 11;
/// Further than any walk that is counted.
const FAR: u32 = 40;

/// The cells of `set` and their neighbours.
fn around([a, b, c]: Board) -> Board {
    let side = |word: u64| {
        word | ((word & !LAST) << 1) | ((word & !FIRST) >> 1) | ((word << 12) & WORD) | (word >> 12)
    };
    [
        side(a) | ((b << 36) & WORD),
        side(b) | (a >> 36) | ((c << 36) & WORD),
        side(c) | (b >> 36),
    ]
}

fn and(a: Board, b: Board) -> Board {
    std::array::from_fn(|i| a[i] & b[i])
}

fn count(board: Board) -> u32 {
    board.iter().map(|word| word.count_ones()).sum()
}

fn cell(at: usize) -> Board {
    std::array::from_fn(|i| if i == at / 48 { 1 << (at % 48) } else { 0 })
}

fn each(board: Board, mut visit: impl FnMut(usize)) {
    for (i, mut word) in board.into_iter().enumerate() {
        while word != 0 {
            visit(48 * i + word.trailing_zeros() as usize);
            word &= word - 1;
        }
    }
}

/// How far each cell of `valid` is from `from` on foot, and how many are as far.
fn walk(valid: Board, from: Board) -> ([u32; CELLS], [u32; FAR as usize + 1]) {
    let (mut far, mut wide) = ([FAR; CELLS], [0; FAR as usize + 1]);
    let (mut seen, mut last) = (and(from, valid), and(from, valid));
    for steps in 0..FAR {
        each(last, |at| far[at] = steps);
        wide[steps as usize] = count(last);
        let next = and(around(seen), valid);
        last = std::array::from_fn(|i| next[i] & !seen[i]);
        if last == [0; 3] {
            break;
        }
        seen = next;
    }
    (far, wide)
}

/// The facts of each cell of a map, the HQ of the side to act being on cell 0.
pub fn ways(valid: Board, spots: Board) -> [[f32; WAYS]; CELLS] {
    let (ours, wide) = walk(valid, cell(0));
    let (theirs, other) = walk(valid, cell(CELLS - 1));
    let (mines, _) = walk(valid, spots);
    let apart = ours[CELLS - 1] as f32;
    let cells = count(valid) as f32 / 100.0;
    let mut all = [[0.0; WAYS]; CELLS];
    each(valid, |at| {
        let near = around(cell(at));
        let two = and(around(and(near, valid)), valid);
        let (x, y) = (ours[at] as f32, theirs[at] as f32);
        let (row, column) = (at / 12, at % 12);
        let straight = (row + column) as f32;
        all[at] = [
            1.0,
            x / 16.0,
            y / 16.0,
            (x - y).abs() / 8.0,
            ((x + y - apart) / 8.0).min(2.0),
            ((x - straight) / 8.0).min(2.0),
            ((y - 22.0 + straight) / 8.0).min(2.0),
            (count(and(near, valid)) - 1) as f32 / 4.0,
            count(two) as f32 / 12.0,
            wide[ours[at].min(FAR) as usize] as f32 / 10.0,
            other[theirs[at].min(FAR) as usize] as f32 / 10.0,
            (mines[at] as f32 / 6.0).min(2.0),
            apart / 24.0,
            cells,
        ];
    });
    all
}

#[cfg(test)]
mod tests;
