//! What the network reads of a position: the same bitboards and numbers as
//! the bot's `net` module, in the same order (a test of the bot, built with
//! `--features analysis`, compares both on positions of games).

use crate::record::{flag, Record};
use crate::Board;

/// The bitboards read.
pub const PLANES: usize = OLD + 32;
/// Those of the networks made before E229.
pub const OLD: usize = 51;
/// Those that the networks of E229 do without: the mine spots, the mines that can
/// be taken, the units of level 1 side by side and the strong ones with nothing to
/// take.
pub const DROPPED: [usize; 7] = [15, 26, 27, 47, 48, 49, 50];
/// The numbers read besides them.
pub const GLOBALS: usize = 11;

const EMPTY: Board = [0; 3];
/// The 48 low bits: four rows of 12 cells.
const WORD: u64 = (1 << 48) - 1;
/// The first and the last column of the four rows of a word.
const FIRST: u64 = 0x001_001_001_001;
const LAST: u64 = FIRST << 11;

fn both(a: Board, b: Board, f: impl Fn(u64, u64) -> u64) -> Board {
    [f(a[0], b[0]), f(a[1], b[1]), f(a[2], b[2])]
}

fn and(a: Board, b: Board) -> Board {
    both(a, b, |x, y| x & y)
}

fn or(a: Board, b: Board) -> Board {
    both(a, b, |x, y| x | y)
}

/// The cells of `a` that are not in `b`.
fn less(a: Board, b: Board) -> Board {
    both(a, b, |x, y| x & !y)
}

/// The cells with at least 1, 2, 3 and 4 neighbours in `set`.
fn counts(set: Board) -> [Board; 4] {
    let [a, b, c] = set;
    let north = [
        (a << 12) & WORD,
        ((b << 12) | (a >> 36)) & WORD,
        ((c << 12) | (b >> 36)) & WORD,
    ];
    let south = [
        ((a >> 12) | (b << 36)) & WORD,
        ((b >> 12) | (c << 36)) & WORD,
        c >> 12,
    ];
    let east = set.map(|word| (word & !LAST) << 1);
    let west = set.map(|word| (word & !FIRST) >> 1);
    let (a, b) = (or(north, south), and(north, south));
    let (c, d) = (or(east, west), and(east, west));
    [
        or(a, c),
        or(or(b, d), and(a, c)),
        or(and(b, c), and(a, d)),
        and(b, d),
    ]
}

/// The bitboards, x being the side to act and y the other.
#[rustfmt::skip]
pub fn planes(record: &Record) -> [Board; PLANES] {
    let [valid, spots, ox, oy, active, b0, b1, b2, rx, ry] = record.boards();
    let [qx, qy] = record.cheap();
    let (ax, ay) = (and(ox, active), and(oy, active));
    let units = less(or(b0, b1), b2);
    let (l1, l2, l3) = (less(units, b1), less(units, b0), and(units, and(b0, b1)));
    let (towers, mines) = (less(b2, b0), and(b2, b0));
    let free = less(valid, or(ox, oy));
    let [x1, x2, x3] = [l1, l2, l3].map(|level| and(level, ax));
    let [y1, y2, y3] = [l1, l2, l3].map(|level| and(level, ay));
    let (sx, sy) = (or(x2, x3), or(y2, y3));
    let nears = |set: Board| counts(set)[0];
    // The cells with at most 2 neighbours on this map, and with 3.
    let sides = counts(valid);
    let (narrow, edge) = (less(valid, sides[2]), less(sides[2], sides[3]));
    let edge = and(valid, edge);
    let (tx, ty, mx, my) = (and(towers, ax), and(towers, ay), and(mines, ox), and(mines, oy));
    let (gx, gy) = (and(ax, or(tx, counts(tx)[0])), and(ay, or(ty, counts(ty)[0])));
    // Neighbours owned by each side, active ones, units; cells next to one
    // that x, or y, does not own.
    let (nx, ny, jx, jy) = (counts(ox), counts(oy), counts(ax), counts(ay));
    let (ux, uy) = (counts(and(units, ox))[0], counts(and(units, oy))[0]);
    let (wx, wy) = (counts(less(valid, ox))[0], counts(less(valid, oy))[0]);
    let mut all = [
        // The land.
        free, ax, less(ox, ax), ay, less(oy, ay),
        // The units and the buildings.
        x1, x2, x3, y1, y2, y3, tx, ty, mx, my, less(spots, mines),
        // What can be taken next turn.
        and(ry, ax), and(rx, ay), and(rx, free), and(ry, free),
        and(ry, sx), and(rx, sy), and(ry, x1), and(rx, y1),
        and(ry, tx), and(rx, ty), and(ry, mx), and(rx, my),
        // What the towers guard, and at the front.
        gx, gy, and(gx, ny[0]), and(gy, nx[0]),
        // The fronts and the free cells next to them.
        and(ax, ny[0]), and(ax, ny[1]), and(ay, nx[0]), and(ay, nx[1]),
        and(and(free, nx[0]), ny[0]),
        less(and(free, nx[0]), ny[0]), less(and(free, ny[0]), nx[0]),
        // The tips of the land, its thin parts and its inside.
        less(ax, jx[1]), less(and(ax, jx[1]), jx[2]), and(ax, jx[3]),
        less(ay, jy[1]), less(and(ay, jy[1]), jy[2]), and(ay, jy[3]),
        // The units with nothing to take next to them, and side by side.
        less(x1, wx), less(y1, wy), and(x1, ux), and(y1, uy), less(sx, wx), less(sy, wy),
        // What is cheap to take (E229).
        and(qy, ax), and(qx, ay), and(qx, free), and(qy, free),
        and(qy, and(units, ax)), and(qx, and(units, ay)), and(qy, tx), and(qx, ty),
        // What stands next to what (E229), for x then y. Of an active cell, the
        // strongest enemy unit beside it: of level 1, 2, then 3.
        and(ax, less(nears(y1), or(nears(y2), nears(y3)))), and(ay, less(nears(x1), or(nears(x2), nears(x3)))),
        and(ax, less(nears(y2), nears(y3))), and(ay, less(nears(x2), nears(x3))),
        and(ax, nears(y3)), and(ay, nears(x3)),
        // A unit beside one that can take it, and a tower beside one of level 3.
        and(x1, nears(sy)), and(y1, nears(sx)), and(x2, nears(y3)), and(y2, nears(x3)),
        and(tx, nears(y3)), and(ty, nears(x3)),
        // Beside a strong unit of its own side, then free cells beside one of x's, of y's.
        and(ax, nears(sx)), and(ay, nears(sy)), and(free, nears(sx)), and(free, nears(sy)),
        // The map's shape under each side's land, the free cells and the units (E229).
        and(narrow, ax), and(narrow, ay), and(narrow, free), and(edge, ax), and(edge, ay), and(edge, free),
        and(narrow, and(units, ax)), and(narrow, and(units, ay)),
    ];
    if record.flags & flag::AGAIN != 0 {
        for plane in DROPPED {
            all[plane] = EMPTY;
        }
    }
    all
}

/// The numbers: both sides' gold and income, the turn, the seat, 1, both
/// margins and the most each side can lose to one cut.
pub fn numbers(record: &Record) -> [f32; GLOBALS] {
    let n = record.numbers;
    [
        f32::from(n[0].clamp(0, 120)) / 20.0,
        f32::from(n[1].clamp(0, 120)) / 20.0,
        f32::from(n[2]) / 10.0,
        f32::from(n[3]) / 10.0,
        f32::from(record.turn.min(30)) / 10.0,
        f32::from(record.flags & flag::BLUE),
        1.0,
        f32::from(n[4].clamp(-200, 100)) / 50.0,
        f32::from(n[5].clamp(-200, 100)) / 50.0,
        f32::from(n[6].min(80)) / 20.0,
        f32::from(n[7].min(80)) / 20.0,
    ]
}

/// Whether a board has no cell.
pub fn is_empty(board: Board) -> bool {
    board == EMPTY
}

#[cfg(test)]
mod tests;
