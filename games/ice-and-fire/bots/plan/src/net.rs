//! The learned evaluation (E218): a small network that predicts, from the
//! start of a side's turn, the score a search from there would find.
//!
//! Its inputs are bitboards of the position seen from the side to act, its HQ
//! on cell 0 ([`planes`]): the land, the units by level, the buildings, the
//! cells each side can take at its next turn, the cells the towers guard, the
//! fronts, the tips of the land and the units without work; and a few numbers
//! ([`globals`]). Each hidden unit adds a weight for each cell of each
//! bitboard, so the units of a position are found from those of one seen
//! before by the cells that changed ([`Last`]). Two dense layers follow.
//!
//! The weights ([`weights`]) are fitted on the scores of the search itself and
//! on the results of games played out, from positions of its own games and of
//! the leaves it looks at (E219, E220).

// Packed characters include ones that clippy takes for invisible.
#[allow(clippy::invisible_characters)]
mod weights;

mod near;

#[cfg(feature = "analysis")]
pub mod known;

use std::cell::{Cell, RefCell};

use cg_pack::{in_alphabet, BASE};
use ice_and_fire_engine::state::MAX_TURNS;
use ice_and_fire_engine::{Bits, Outcome, State, CELLS, HQ, SIZE};
use ice_and_fire_tactics::chain::{cost_to_within, UNREACHABLE};
use ice_and_fire_tactics::eval::{can_take_hq_now, margin_and_reach, WIN};

use crate::eval::{
    eval_beside, eval_words, exposed_cut, movers_from, KEY_WORDS, MARGIN_MOVER_LEVEL,
};
use crate::search::MEMORY_CAP;

/// The networks: a position's score is the mean of theirs (E222), since the
/// search plays the plan that the score overrates most, and each network
/// overrates others. One has [`WIDE`] pairs of units, the first packed, and
/// these others have [`HIDDEN`].
const NETS: usize = 1;
/// The bitboards read.
const PLANES: usize = 51;
/// The numbers read besides them.
const GLOBALS: usize = 11;
/// The pairs of units of the first layer: twins have the same weights, and one
/// sees the mirror image of the other's map over the diagonal through the HQs
/// (E223), so that the network knows which flank holds what, and scores a
/// position as its mirror image.
const HIDDEN: usize = 56;
/// The same in the wide network.
const WIDE: usize = 96;
/// The sides from which the wide network, then the others, see a position: the
/// side to act alone, or both, with the same weights in the first layer
/// (E223).
const VIEWS: [usize; 2] = [2, 1];
/// The bitboard that shows a side what each shows the other.
#[rustfmt::skip]
const EXCHANGED: [usize; PLANES] = [
    0, 3, 4, 1, 2, 8, 9, 10, 5, 6, 7, 12, 11, 14, 13, 15, 17, 16, 19, 18, 21, 20, 23, 22, 25, 24,
    27, 26, 29, 28, 31, 30, 34, 35, 32, 33, 36, 38, 37, 42, 43, 44, 39, 40, 41, 46, 45, 48, 47, 50, 49,
];
/// Bitboards that hold another or lie in it, rewritten in turn so that fewer
/// cells change from one plan to the next (31.9 a score instead of 38.6): the
/// first without the second or, when true, what the second holds beside the
/// first. The weights follow ([`Net::new`]), so the sums stay the same.
const RECODED: [(usize, usize, bool); 14] = [
    (5, 22, false),
    (8, 23, false),
    (18, 0, true),
    (19, 0, true),
    (16, 1, true),
    (17, 3, true),
    (16, 5, false),
    (17, 8, false),
    (32, 30, false),
    (34, 31, false),
    (1, 39, false),
    (3, 42, false),
    (40, 1, true),
    (43, 3, true),
];
/// The pairs of the second layer, whose twins have the same weights with the
/// first layer's twins swapped.
const DENSE: usize = 16;
/// The parts of a cell's weights: a weight is the sum over them of a factor
/// of the cell times a factor of the bitboard and the unit.
const RANKS: usize = 8;
/// 1 in the fixed point of the first layer's sums, for most units. The packer
/// halves it, once or more, for a unit whose sum would come near the ends of
/// 16 bits, past which it would wrap and misjudge its position (E223).
const ONE: f32 = 256.0;
/// What a position is worth when the side to act can take the HQ now (E185).
const WIN_NOW: i64 = 1000;
/// Points a unit of the network's output is worth.
const POINTS: f32 = 80.0;
/// The share of the hand-made evaluation, in percent, added to the networks'
/// score ([`eval_beside`], E220): in the first eight turns, which few playouts
/// tell apart, then after them (E224).
#[allow(dead_code)]
const HAND: [i64; 2] = [80, 25];

/// The second layer's weights are multiples of 1 over this, and the units'
/// values of 1/128: so coarse that its sums are exact, whichever units changed
/// before.
const FINE: f32 = 1024.0;
/// The pairs of the second layer that count in the wide network's output, then
/// in the others': the training brings the rest, of [`DENSE`], to next to
/// nothing (E224).
const KEPT: [usize; 2] = [8, 14];
/// What each number of [`globals`] is divided by.
#[rustfmt::skip]
const PER: [f32; GLOBALS] = [20.0, 20.0, 10.0, 10.0, 10.0, 1.0, 1.0, 50.0, 50.0, 20.0, 20.0];
/// The largest of these numbers, above or below 0.
const MOST: i64 = 200;

/// The weights of a cell of a bitboard for the first layer's pairs, aligned
/// so that SSE2 adds them straight from memory.
#[derive(Clone, Copy)]
#[repr(align(16))]
struct Row<const H: usize>([i16; H]);

/// The weights, decoded, of a network with `H` pairs of units in its first
/// layer, which sees positions from `V` sides.
struct Net<const H: usize, const V: usize, const D: usize> {
    /// The first layer's, for each bitboard and cell: a table of 1.3 MB with
    /// 88 pairs and 3.8 MB with 256, whose reads are a good part of a score's time.
    cells: Vec<Row<H>>,
    /// The first layer's for each value of each number, from -[`MOST`].
    numbers: Vec<Row<H>>,
    /// What 1 is in each unit's sum.
    ones: [i16; H],
    /// The second layer's of each pair of the first, from each side that it
    /// sees: those of a unit for its own half, then for the twins'.
    dense: [Vec<[[f32; D]; 2]>; V],
    dense_numbers: [[f32; D]; GLOBALS],
    out: [f32; D],
    /// Added to the output, by game turn.
    bias: [f32; 8],
}

/// Reads the numbers that the trainer packed (`pack.rs`, whose writer has the
/// same models): a binary range coder, whose odds follow the bits seen. A
/// number is its count of binary digits, one bit for each, then the digits
/// after the first, then its sign.
struct Reader {
    /// The digits left, in base [`BASE`].
    digits: std::vec::IntoIter<u64>,
    code: u64,
    range: u64,
    /// For each model, the odds of a 1, of 65,536, and the bits it saw.
    odds: Vec<(i32, i32)>,
}

impl Reader {
    fn new(text: &str) -> Reader {
        let alphabet: Vec<u32> = (0..0x10000).filter(|&c| in_alphabet(c)).collect();
        let digit = |c| alphabet.partition_point(|&other| other < u32::from(c)) as u64;
        let digits: Vec<u64> = text.chars().map(digit).collect();
        let mut odds = vec![(1 << 15, 0); 1280];
        // The model of the bits that nothing foretells: it learns nothing.
        odds[1024].1 = 1 << 20;
        Reader {
            digits: digits.into_iter(),
            code: 0,
            range: 1,
            odds,
        }
    }

    fn bit(&mut self, model: usize) -> bool {
        while self.range < 1 << 32 {
            self.range *= u64::from(BASE);
            self.code = self.code * u64::from(BASE) + self.digits.next().unwrap_or(0);
        }
        let (odds, seen) = &mut self.odds[model];
        let bound = (self.range >> 16) * *odds as u64;
        let bit = self.code < bound;
        if bit {
            self.range = bound;
        } else {
            self.code -= bound;
            self.range -= bound;
        }
        *odds += ((i32::from(bit) << 16) - *odds) / (*seen + 2);
        *odds = (*odds).clamp(32, 65_504);
        *seen += i32::from(*seen < 160);
        bit
    }

    fn number(&mut self, context: usize) -> i32 {
        let mut digits = 0;
        while digits < 15 && self.bit(16 * context + digits) {
            digits += 1;
        }
        if digits == 0 {
            return 0;
        }
        let mut number = 1;
        for i in 1..digits {
            let model = if i < 3 {
                1024 + 16 * digits + number
            } else {
                1024
            };
            number = 2 * number + usize::from(self.bit(model));
        }
        if self.bit(1024) {
            -(number as i32)
        } else {
            number as i32
        }
    }

    /// `rows` rows of `width` weights: the rows' exponents, then each weight
    /// as a multiple of 2^-exponent, whose size is foreseen from the row's and
    /// the column's so far.
    fn rows(&mut self, rows: usize, width: usize) -> Vec<f32> {
        let steps: Vec<i32> = (0..rows).map(|_| self.number(63)).collect();
        let mut sizes = vec![1f32; width];
        let mut mean = 8f32;
        let mut out = Vec::new();
        for step in steps {
            let (mut sum, mut of) = (4.0 * mean, 4.0);
            for size in &mut sizes {
                // Two contexts for each doubling of the size.
                let context = (sum / of * *size + 0.1).to_bits() >> 22;
                let number = self.number(context as usize - 247);
                out.push(number as f32 / (1u32 << step) as f32);
                let seen = number.abs() as f32;
                sum += seen;
                of += *size;
                *size = (0.9 * *size + 0.1 * seen * of / sum.max(0.1)).clamp(0.05, 20.0);
            }
            mean = sum / of;
        }
        out
    }
}

impl<const H: usize, const V: usize, const D: usize> Net<H, V, D> {
    /// The next network of [`weights`], in the order its parts were packed in.
    fn new(reader: &mut Reader) -> Net<H, V, D> {
        let halvings = reader.rows(1, H);
        let ones: [f32; H] = std::array::from_fn(|i| ONE * 0.5f32.powi(halvings[i] as i32));
        let of_plane = reader.rows(PLANES * RANKS, H);
        let of_cell = reader.rows(RANKS, CELLS);
        let dense = reader.rows(V * H, 2 * DENSE);
        let dense_numbers = reader.rows(GLOBALS, DENSE);
        let globals = reader.rows(GLOBALS, H);
        let base = reader.rows(1, H);
        let out = reader.rows(1, DENSE);
        let bias = reader.rows(1, 8);
        let mut kept: Vec<usize> = (0..DENSE).collect();
        kept.sort_by(|&i, &j| out[j].abs().total_cmp(&out[i].abs()));
        debug_assert!(kept[D..].iter().all(|&i| out[i].abs() < 0.005));
        let sums = |weights: &[f32], k: usize| -> [f32; D] {
            std::array::from_fn(|i| weights[k * DENSE + kept[i]])
        };
        let mut cells: Vec<Row<H>> = (0..PLANES * CELLS)
            .map(|i| {
                let (plane, at) = (i / CELLS, i % CELLS);
                Row(std::array::from_fn(|unit| {
                    let sum: f32 = (0..RANKS)
                        .map(|r| of_cell[r * CELLS + at] * of_plane[(plane * RANKS + r) * H + unit])
                        .sum();
                    (sum * ones[unit]).round() as i16
                }))
            })
            .collect();
        for (plane, other, rest) in RECODED {
            for cell in 0..CELLS {
                let Row(row) = cells[plane * CELLS + cell];
                for (sum, weight) in cells[other * CELLS + cell].0.iter_mut().zip(row) {
                    *sum += weight;
                }
                if rest {
                    cells[plane * CELLS + cell].0 = row.map(|weight| -weight);
                }
            }
        }
        Net {
            cells,
            numbers: (0..GLOBALS as i64 * (2 * MOST + 1))
                .map(|i| {
                    let (k, value) = ((i / (2 * MOST + 1)) as usize, i % (2 * MOST + 1) - MOST);
                    Row(std::array::from_fn(|unit| {
                        // The number that is always 1 brings the units' bias.
                        let bias = if k == 6 { base[unit] } else { 0.0 };
                        let sum = value as f32 / PER[k] * (globals[k * H + unit] + bias);
                        (sum * ones[unit]).round() as i16
                    }))
                })
                .collect(),
            ones: ones.map(|one| one as i16),
            dense: std::array::from_fn(|view| {
                (0..H)
                    .map(|unit| {
                        // For a unit's value in steps of its own ([`Net::ones`]).
                        let step = 2.0 / f32::from(ones[unit] as i16);
                        let at = 2 * (view * H + unit);
                        [at, at + 1].map(|at| {
                            sums(&dense, at).map(|weight| (weight * FINE).round() / FINE * step)
                        })
                    })
                    .collect()
            }),
            dense_numbers: std::array::from_fn(|k| sums(&dense_numbers, k)),
            out: sums(&out, 0),
            bias: std::array::from_fn(|i| bias[i]),
        }
    }
}

/// The packed weights.
fn packed() -> Reader {
    Reader::new(weights::WEIGHTS)
}

/// The first layer's sums of a position that a network saw before.
#[derive(Clone)]
struct Last<const H: usize, const V: usize, const D: usize> {
    planes: [Bits; PLANES],
    /// The units', then their twins', from each side.
    sums: [[[i16; H]; 2]; V],
    /// The numbers and what they add to the units, from each side.
    numbers: [[i64; GLOBALS]; V],
    given: [[i16; H]; V],
    /// The values of all, and what the second layer sums from them.
    units: [[[i16; H]; 2]; V],
    dense: [[f32; D]; 2],
}

impl<const H: usize, const V: usize, const D: usize> Last<H, V, D> {
    const NONE: Last<H, V, D> = Last {
        planes: [Bits::EMPTY; PLANES],
        sums: [[[0; H]; 2]; V],
        numbers: [[0; GLOBALS]; V],
        given: [[0; H]; V],
        units: [[[0; H]; 2]; V],
        dense: [[0.0; D]; 2],
    };
}

/// The same for each network.
#[derive(Clone)]
struct Lasts {
    wide: Last<WIDE, { VIEWS[0] }, { KEPT[0] }>,
    others: [Last<HIDDEN, { VIEWS[1] }, { KEPT[1] }>; NETS],
    near: near::Seen<32>,
    second: near::Seen<32>,
    alone: near::Seen<16>,
    /// The mean of all the networks' outputs less that of the first one, the
    /// first two, and so on, when all were last asked: they change little
    /// between two leaves of the same reply.
    gaps: [f32; NETS],
    /// The same with the correction beside the first one.
    corrected: f32,
}

impl Lasts {
    const NONE: Lasts = Lasts {
        wide: Last::NONE,
        others: [Last::NONE; NETS],
        near: near::Seen::NONE,
        second: near::Seen::NONE,
        alone: near::Seen::NONE,
        gaps: [0.0; NETS],
        corrected: 0.0,
    };
}

/// The bitboards and cells of those that left one, then of those that joined
/// one, at the front.
type Changes = [[(u8, u8); PLANES * CELLS]; 2];

/// The slots of [`LASTS`] for each side to act: one a reply of the memory
/// (`MEMORY_CAP`), whose leaves differ by our plan's changes alone, and the
/// last for the others.
const PLACES: usize = MEMORY_CAP + 1;

/// Scores remembered by 64 bits that stand for what they depend on, one entry
/// a slot: 32 of these bits, and the score with, as its last bit, whether it is
/// whole. In 8 bytes, so that the processor's cache holds a table (E224).
pub struct Known(Vec<(u32, i32)>);

/// The slots of a table, a power of two.
const SLOTS: usize = 1 << 14;

impl Known {
    pub fn new() -> Known {
        Known(vec![(0, 0); SLOTS])
    }

    /// Forgets all.
    pub fn clear(&mut self) {
        self.0.fill((0, 0));
    }

    /// The slot of `key`, and all its bits folded into 32.
    fn place(key: u64) -> (usize, u32) {
        (key as usize % SLOTS, (key ^ (key >> 32)) as u32)
    }

    /// The score of `key` and whether it is whole, if it is known.
    pub fn get(&self, key: u64) -> Option<(i64, bool)> {
        let (slot, check) = Known::place(key);
        let (known, value) = self.0[slot];
        (known == check).then_some((i64::from(value >> 1), value & 1 != 0))
    }

    pub fn set(&mut self, key: u64, (value, whole): (i64, bool)) {
        let (slot, check) = Known::place(key);
        self.0[slot] = (check, (value as i32) << 1 | i32::from(whole));
    }
}

thread_local! {
    static NEAR: [near::Near<32>; 9] = [0, 1, 3, 4, 5, 6, 7, 8, 9].map(near::Near::new);
    static ALONE: near::Near<16> = near::Near::new(2);
    static NET: (Net<WIDE, { VIEWS[0] }, { KEPT[0] }>, [Net<HIDDEN, { VIEWS[1] }, { KEPT[1] }>; NETS]) = {
        let mut reader = packed();
        let mut wide = Net::new(&mut reader);
        let mut nets: [Net<HIDDEN, { VIEWS[1] }, { KEPT[1] }>; NETS] = std::array::from_fn(|_| Net::new(&mut reader));
        // What the first study of these weights says of each: Elo from 75% to 125%.
        let step = crate::knob!("step") as f32 / 100.0 / 5.5;
        let wides = [3.7, -0.4, 0.2, -2.8, -0.2, 5.5, 1.2, 4.6];
        let smalls = [-5.0, -1.3, 1.0, -1.7, 2.6, 3.9, 4.1, 1.3, 0.4, 1.6, 2.1, 1.8, -0.7, -1.7];
        assert_eq!((wide.out.len(), nets[0].out.len()), (wides.len(), smalls.len()));
        for (weight, by) in wide.out.iter_mut().zip(wides) {
            *weight *= 1.0 + step * by;
        }
        for (weight, by) in nets[0].out.iter_mut().zip(smalls) {
            *weight *= 1.0 + step * by;
        }
        (wide, nets)
    };
    static LASTS: RefCell<Vec<Lasts>> = RefCell::new(vec![Lasts::NONE; 2 * PLACES]);
    static CHANGES: RefCell<Changes> = const { RefCell::new([[(0, 0); PLANES * CELLS]; 2]) };
    static PLACE: Cell<usize> = const { Cell::new(PLACES - 1) };
    /// Scores by the [`mark`] of the position, one entry a slot, and whether
    /// all the networks were asked.
    static SCORES: RefCell<Known> = RefCell::new(Known::new());
}

/// Decodes the weights (30 to 60 ms), for the first turn's time.
pub fn load() {
    NET.with(|_| ());
    NEAR.with(|_| ());
    ALONE.with(|_| ());
}

/// Forgets the scores and the gaps of the turns before, so that a turn's
/// answer depends on its position alone.
pub fn start() {
    LASTS.with(|lasts| {
        lasts
            .borrow_mut()
            .iter_mut()
            .for_each(|last| last.gaps = [0.0; NETS])
    });
    SCORES.with(|scores| scores.borrow_mut().clear());
    follow(usize::MAX);
}

/// Says that the next positions scored follow the memory's reply `index`.
pub fn follow(index: usize) {
    PLACE.with(|place| place.set(index.min(PLACES - 1)));
}

/// 64 bits that stand for everything a score reads of a position ([`eval_words`]):
/// two positions share them by accident about once in 10^19. They take the
/// place of the key itself, whose 360 bytes an entry the caches cannot hold.
pub fn mark(key: &[u64; KEY_WORDS]) -> u64 {
    const STEP: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut salt = 0u64;
    let mut sum = 0u64;
    let mut add = |first: u64, second: u64| {
        salt = salt.wrapping_add(STEP);
        let a = u128::from(first ^ salt);
        let b = u128::from(second ^ salt.rotate_left(32));
        let product = a * b;
        sum = sum.wrapping_add(product as u64 ^ (product >> 64) as u64);
    };
    let pairs = key.chunks_exact(2);
    let odd = pairs.remainder();
    for pair in pairs {
        add(pair[0], pair[1]);
    }
    for &last in odd {
        add(last, 0);
    }
    let sum = (sum ^ (sum >> 31)).wrapping_mul(STEP);
    sum ^ (sum >> 29)
}

/// The cells with at least 1, 2, 3 and 4 neighbours in `set`.
fn counts(set: Bits) -> [Bits; 4] {
    let (n, s) = (set.shift_up(), set.shift_down());
    let (e, w) = (set.shift_left(), set.shift_right());
    let (a, b) = (n | s, n & s);
    let (c, d) = (e | w, e & w);
    [a | c, b | d | (a & c), (b & c) | (a & d), b & d]
}

/// The bitboards the network reads, x being the side to act and y the other,
/// from the cells each can take (x's first).
#[rustfmt::skip]
fn planes(state: &State, [rx, ry]: [Bits; 2]) -> [Bits; PLANES] {
    let x = state.to_act();
    let y = 1 - x;
    let (valid, spots) = (state.map().valid, state.map().spots);
    let (ox, oy, ax, ay) = (state.owned(x), state.owned(y), state.active(x), state.active(y));
    let free = valid.and_not(ox | oy);
    let level = |units: Bits, level: u8| units & state.units_of_level(level);
    let (ux, uy) = (state.units(x) & ax, state.units(y) & ay);
    let [x1, x2, x3] = [level(ux, 1), level(ux, 2), level(ux, 3)];
    let [y1, y2, y3] = [level(uy, 1), level(uy, 2), level(uy, 3)];
    let (sx, sy) = (x2 | x3, y2 | y3);
    let (towers, mines) = (state.towers(), state.mines());
    let (tx, ty, mx, my) = (towers & ax, towers & ay, mines & ox, mines & oy);
    let (gx, gy) = (ax & (tx | tx.neighbours()), ay & (ty | ty.neighbours()));
    // Neighbours owned by each side, then active ones.
    let (nx, ny, jx, jy) = (counts(ox), counts(oy), counts(ax), counts(ay));
    // The cells next to one that x, or y, does not own.
    let (wx, wy) = (valid.and_not(ox).neighbours(), valid.and_not(oy).neighbours());
    [
        // The land.
        free, ax, ox.and_not(ax), ay, oy.and_not(ay),
        // The units and the buildings.
        x1, x2, x3, y1, y2, y3, tx, ty, mx, my, spots.and_not(mines),
        // What can be taken next turn.
        ry & ax, rx & ay, rx & free, ry & free,
        ry & sx, rx & sy, ry & x1, rx & y1, ry & tx, rx & ty, ry & mx, rx & my,
        // What the towers guard, and at the front.
        gx, gy, gx & ny[0], gy & nx[0],
        // The fronts and the free cells next to them.
        ax & ny[0], ax & ny[1], ay & nx[0], ay & nx[1],
        free & nx[0] & ny[0], (free & nx[0]).and_not(ny[0]), (free & ny[0]).and_not(nx[0]),
        // The tips of the land, its thin parts and its inside.
        ax.and_not(jx[1]), (ax & jx[1]).and_not(jx[2]), ax & jx[3],
        ay.and_not(jy[1]), (ay & jy[1]).and_not(jy[2]), ay & jy[3],
        // The units with nothing to take next to them, and side by side.
        x1.and_not(wx), y1.and_not(wy),
        x1 & state.units(x).neighbours(), y1 & state.units(y).neighbours(),
        sx.and_not(wx), sy.and_not(wy),
    ]
}

/// The bitboards of [`planes`] as the first layer sums them ([`RECODED`]).
fn recoded(mut planes: [Bits; PLANES]) -> [Bits; PLANES] {
    for (plane, other, rest) in RECODED {
        let (one, two) = (planes[plane], planes[other]);
        let (large, small) = if rest { (two, one) } else { (one, two) };
        debug_assert!(small.and_not(large).is_empty());
        planes[plane] = large.and_not(small);
    }
    planes
}

/// The numbers the network reads: both sides' gold and income, the turn, the
/// seat, both margins and the most each side can lose to one cut.
fn globals(state: &State, margins: [i64; 2], [rx, ry]: [Bits; 2]) -> [i64; GLOBALS] {
    let mut numbers = first_globals(state, margins);
    let x = state.to_act();
    for (number, side, reach) in [(9, x, ry), (10, 1 - x, rx)] {
        let active = state.active(side);
        numbers[number] = exposed_cut(active, HQ[side], reach & active).min(80);
    }
    numbers
}

/// The same for the first networks, which read [`NO_CUTS`] in place of the
/// cuts: these take 7% of the time to find, and the first network settles
/// most scores (E225).
fn first_globals(state: &State, margins: [i64; 2]) -> [i64; GLOBALS] {
    let x = state.to_act();
    let y = 1 - x;
    [
        state.gold(x).clamp(0, 120),
        state.gold(y).clamp(0, 120),
        state.income(x).clamp(-MOST, MOST),
        state.income(y).clamp(-MOST, MOST),
        i64::from(state.game_turn().min(30)),
        x as i64,
        1,
        margins[0].clamp(-200, 100),
        margins[1].clamp(-200, 100),
        NO_CUTS,
        NO_CUTS,
    ]
}

/// About the mean of the cuts, as the trainer's `--no-cuts` has it.
const NO_CUTS: i64 = 10;

/// The mirror image of a cell over the diagonal through the HQs.
#[inline(always)]
fn mirror(cell: usize) -> usize {
    cell % SIZE * SIZE + cell / SIZE
}

/// Adds to `sums` a unit's change `by` times its weights.
#[inline(always)]
fn change<const D: usize>(sums: &mut [f32; D], by: f32, weights: &[f32; D]) {
    for (sum, weight) in sums.iter_mut().zip(weights) {
        *sum += by * weight;
    }
}

impl<const H: usize, const V: usize, const D: usize> Net<H, V, D> {
    /// The network's output for the bitboards `new` and the numbers
    /// `numbers`, from the position `last`, which becomes this one. `at` is
    /// the place of the turn in the bias.
    fn output(
        &self,
        last: &mut Last<H, V, D>,
        changes: &mut Changes,
        (new, numbers): (&[Bits; PLANES], &[i64; GLOBALS]),
        (me, at): (usize, f32),
    ) -> f32 {
        let mut counts = [0; 2];
        for (plane, (old, new)) in last.planes.iter_mut().zip(new).enumerate() {
            for (limb, (old, new)) in old.words().into_iter().zip(new.words()).enumerate() {
                let mut word = old ^ new;
                while word != 0 {
                    let bit = word.trailing_zeros() as usize;
                    let joins = (new >> bit & 1) as usize;
                    changes[joins][counts[joins]] = (plane as u8, (limb * 48 + bit) as u8);
                    counts[joins] += 1;
                    word &= word - 1;
                }
            }
            *old = *new;
        }
        let [gone, come] = [0, 1].map(|joins| &changes[joins][..counts[joins]]);
        for view in 0..V {
            // Seat 1 sees the map from the other corner.
            let turned = if (me == 1) != (view == 1) {
                CELLS - 1
            } else {
                0
            };
            let mut numbers = *numbers;
            if view == 1 {
                for (ours, theirs) in [(0, 1), (2, 3), (7, 8), (9, 10)] {
                    numbers.swap(ours, theirs);
                }
                numbers[5] = 1 - numbers[5];
            }
            let mut given = last.given[view];
            for (k, (new, old)) in numbers.iter().zip(last.numbers[view]).enumerate() {
                if *new != old {
                    let row = |value: i64| {
                        &self.numbers[k * (2 * MOST as usize + 1) + (value + MOST) as usize].0
                    };
                    for ((sum, new), old) in given.iter_mut().zip(row(*new)).zip(row(old)) {
                        *sum = sum.wrapping_add(*new).wrapping_sub(*old);
                    }
                }
            }
            (last.numbers[view], last.given[view]) = (numbers, given);
            // The units, then their twins.
            for side in 0..2 {
                let row = |(plane, cell): (u8, u8)| {
                    let plane = usize::from(plane);
                    let plane = if view == 1 { EXCHANGED[plane] } else { plane };
                    let cell = turned.abs_diff(usize::from(cell));
                    let cell = if side == 1 { mirror(cell) } else { cell };
                    &self.cells[plane * CELLS + cell].0
                };
                // A copy that the compiler keeps in registers.
                let mut sums = last.sums[view][side];
                for change in come {
                    for (sum, weight) in sums.iter_mut().zip(row(*change)) {
                        *sum = sum.wrapping_add(*weight);
                    }
                }
                for change in gone {
                    for (sum, weight) in sums.iter_mut().zip(row(*change)) {
                        *sum = sum.wrapping_sub(*weight);
                    }
                }
                last.sums[view][side] = sums;
                let mut units = sums;
                for ((unit, given), one) in units.iter_mut().zip(&given).zip(&self.ones) {
                    *unit = (unit.saturating_add(*given).max(0).min(*one) + 1) >> 1;
                }
                // The second layer's sums change with the units, few of which
                // do: most stay at 0 or 1.
                let [mut own, mut twins] = [last.dense[side], last.dense[1 - side]];
                let old = last.units[view][side].as_chunks::<8>().0;
                for (at, (new, old)) in units.as_chunks::<8>().0.iter().zip(old).enumerate() {
                    if new == old {
                        continue;
                    }
                    for i in 0..8 {
                        if new[i] != old[i] {
                            let [same, across] = &self.dense[view][8 * at + i];
                            let by = f32::from(new[i] - old[i]);
                            change(&mut own, by, same);
                            change(&mut twins, by, across);
                        }
                    }
                }
                (last.dense[side], last.dense[1 - side]) = (own, twins);
                last.units[view][side] = units;
            }
        }
        let mut shared = [0.0; D];
        for ((number, per), row) in numbers.iter().zip(PER).zip(&self.dense_numbers) {
            let number = *number as f32 / per;
            for (sum, weight) in shared.iter_mut().zip(row) {
                *sum += number * weight;
            }
        }
        let mut output = 0f32;
        for units in &last.dense {
            for ((unit, given), weight) in units.iter().zip(&shared).zip(&self.out) {
                output += (unit + given).max(0.0) * weight;
            }
        }
        let (first, share) = (at as usize, at.fract());
        output + self.bias[first] * (1.0 - share) + self.bias[first + 1] * share
    }
}

// The two threats are answered from the margins of [`margins_and_reaches`] where
// these settle them. A margin is the side's gold and income less its cheapest
// chain to the other HQ, its movers of level 2 or 3 stepping first. Letting
// its level-1 units on active cells step too takes at most 10 gold off that
// chain: a cell such a unit may step onto is next to the active land and a
// level-1 training takes it, for 10, so every cell is at most 10 nearer. A
// margin of `i64::MIN` is a chain of more than the gold, the income and 200.

/// [`can_take_hq_now`] for the side to act, whose margin is `margin`: its
/// units that may move are among those on its active cells, so that the chain
/// that takes the HQ costs no less than the margin's less 10, and is not
/// searched when that is more than the gold.
fn takes_hq_now(state: &State, margin: i64) -> bool {
    let me = state.to_act();
    let income = state.income(me);
    let short = if margin == i64::MIN {
        income >= -190
    } else {
        margin < income - 10
    };
    let answer = if short && state.units(me).and_not(state.active(me)).is_empty() {
        false
    } else {
        can_take_hq_now(state, me)
    };
    debug_assert_eq!(answer, can_take_hq_now(state, me));
    answer
}

/// Whether the other side, whose margin is `margin`, could pay for a chain
/// that takes the HQ of the side to act if that side passed. When its start
/// of turn changes nothing but its gold ([`State::start_keeps`]), its gold
/// is then the margin's gold and income and its units all step, so that a
/// margin of 0 or more is such a chain and one below -10 rules it out; else
/// the chain is searched after the turn.
fn threatens_hq(state: &State, margin: i64) -> bool {
    let me = state.to_act();
    let other = 1 - me;
    let full = || {
        let mut next = state.clone();
        next.end_turn();
        let gold = next.gold(other);
        next.outcome().is_none() && cost_to_within(&next, other, true, HQ[me], gold) != UNREACHABLE
    };
    let ends_game = me == 1 && state.game_turn() >= MAX_TURNS;
    let answer = if !ends_game && state.start_keeps(other) && !(-10..0).contains(&margin) {
        margin >= 0
    } else {
        full()
    };
    debug_assert_eq!(answer, full());
    answer
}

/// The margins and the reaches that the networks read, of the side to act and
/// of the other ([`margin_and_reach`], with the movers of
/// [`MARGIN_MOVER_LEVEL`]).
fn margins_and_reaches(state: &State) -> ([i64; 2], [Bits; 2]) {
    let me = state.to_act();
    let [(ours, rx), (theirs, ry)] = [me, 1 - me]
        .map(|side| margin_and_reach(state, side, movers_from(state, side, MARGIN_MOVER_LEVEL)));
    ([ours, theirs], [rx, ry])
}

/// The mean of the networks' scores, in points, of `state`, the start of the
/// turn of the side to act, for it; or what the first networks make of it, and
/// false, when `enough` says so of that.
fn points(
    state: &State,
    (margins, reaches): ([i64; 2], [Bits; 2]),
    enough: impl Fn(i64, i64) -> bool,
) -> (i64, bool) {
    let me = state.to_act();
    let seen = (
        &recoded(planes(state, reaches)),
        &first_globals(state, margins),
    );
    // The bias goes from one entry to the next every two turns from 4 on.
    let at = ((state.game_turn() as f32 - 4.0) / 2.0).clamp(0.0, 6.999);
    let points = |output: f32| (output * POINTS) as i64;
    let ask = |lasts: &RefCell<Vec<Lasts>>, changes: &RefCell<Changes>| {
        let last = &mut lasts.borrow_mut()[2 * PLACE.with(Cell::get) + me];
        let changes = &mut *changes.borrow_mut();
        NET.with(|(wide, nets)| {
            // From 10 on, the correction of run 52132203231's line `near - 10`.
            let taught = crate::knob!("near") as usize;
            let near = if taught >= 10 { 4 } else { taught };
            // Which correction, and what it counts beside the mean of the networks.
            let (which, weight) = [
                (0, 0.0),
                (0, 2.0 / 3.0),
                (1, 1.0),
                (1, 0.5),
                (1, 2.0 / 3.0),
                (2, 1.0),
                (0, 1.0),
            ][near.min(5)];
            let which = if taught >= 10 { taught - 8 } else { which };
            let correction = |last: &mut near::Seen<32>,
                              second: &mut near::Seen<32>,
                              alone: &mut near::Seen<16>| {
                if near == 0 {
                    return 0.0;
                }
                let numbers = &globals(state, margins, reaches);
                if near == 5 {
                    let weight =
                        crate::by_turn!(state.game_turn(), "q6", "q12", "q99") as f32 / 100.0;
                    return weight * ALONE.with(|net| net.output(alone, state, reaches, numbers));
                }
                let turn = state.game_turn();
                let weight = if near == 1 || near == 4 || near == 6 {
                    crate::by_turn!(turn, "c4", "c6", "c8", "c10", "c12", "c16", "c99") as f32
                        / 100.0
                } else {
                    weight
                };
                let says = NEAR.with(|nets| {
                    if near == 6 {
                        let [first, longer] = [0, 1].map(|which| {
                            let last = if which == 0 { &mut *second } else { &mut *last };
                            nets[which].output(last, state, reaches, numbers)
                        });
                        return (first + longer) / 2.0;
                    }
                    nets[which].output(last, state, reaches, numbers)
                });
                let most = crate::knob!("clip") as f32 / POINTS;
                weight
                    * if most > 0.0 {
                        says.clamp(-most, most)
                    } else {
                        says
                    }
            };
            let sum = nets[0].output(&mut last.others[0], changes, seen, (me, at));
            // 0: the correction is asked with the wide network; 1: with the first
            // one; 2: between both, when the first is within a wider margin.
            let order = crate::knob!("order");
            let (share, sure) = trust(last, seen.0, 0, state.game_turn() as f32);
            if order != 1 {
                let guess = points(sum + last.gaps[0] * share);
                let sure = if order == 2 {
                    sure * crate::knob!("wider") / 10
                } else {
                    sure
                };
                if enough(guess, sure) {
                    return (guess, false);
                }
            }
            let early = order != 0;
            let mut guessed = sum;
            if early {
                guessed += correction(&mut last.near, &mut last.second, &mut last.alone);
                if near == 5 && order == 1 {
                    return (points(guessed), true);
                }
                let guess = points(guessed + last.corrected * share);
                if near != 5 && enough(guess, sure) {
                    return (guess, false);
                }
            }
            let mean = if near == 5 {
                last.wide.planes = *seen.0;
                sum
            } else {
                let seen = (seen.0, &globals(state, margins, reaches));
                let beside = crate::by_turn!(state.game_turn(), "w6", "w12", "w99") as f32 / 100.0;
                (sum + beside * wide.output(&mut last.wide, changes, seen, (me, at)))
                    / (NETS as f32 + beside)
            };
            // The correction is left out when what it last said is enough.
            let stage = crate::knob!("stage");
            if stage > 0 && near == 4 && share > 0.0 {
                let says = last.corrected * share;
                let guess = points(mean + says);
                if enough(guess, sure * stage / 10) {
                    last.gaps = [mean + says - sum];
                    last.corrected = says;
                    return (guess, false);
                }
            }
            let near_says = if early {
                guessed - sum
            } else {
                correction(&mut last.near, &mut last.second, &mut last.alone)
            };
            let mean = mean + near_says;
            last.gaps = [mean - sum];
            last.corrected = if order == 0 {
                near_says
            } else {
                mean - guessed
            };
            (points(mean), true)
        })
    };
    LASTS.with(|lasts| CHANGES.with(|changes| ask(lasts, changes)))
}

/// How much of the gap kept for the network `index` still holds at the
/// bitboards `new`, and the points by which its guess must be out of the
/// bounds to stand for the score. Both follow from the cells that changed
/// hands since all the networks were asked, and from the turn: 95 guesses in a
/// hundred are within 18 points when none did, and within 76 when more than 20
/// did, which no fixed margin tells apart (E225).
fn trust(last: &Lasts, new: &[Bits; PLANES], index: usize, turn: f32) -> (f32, i64) {
    if last.gaps[index] == 0.0 {
        return (
            0.0,
            (crate::knob!("unsure") as f32 / 10.0 * (5.0 + 0.55 * turn)) as i64,
        );
    }
    // The active cells of both sides.
    let changed = [1, 3].map(|plane| {
        let (old, new) = (last.wide.planes[plane], new[plane]);
        old.and_not(new) | new.and_not(old)
    });
    let cells = (changed[0] | changed[1]).count() as f32;
    let sure = crate::knob!("unsure") as f32 / 10.0 * (2.0 + 0.2 * turn * cells.sqrt());
    (1.0 / (1.0 + cells / 10.0), sure as i64)
}

/// What multiplies the mean miss of a guess in [`trust`]: as many points are
/// lost to wrong answers as with the margin of [`sure`], for fewer questions, when
/// the wide network counts 1.
#[allow(dead_code)]
const UNSURE: f32 = 2.6;

/// How much the wide network counts in the mean, where the others count 1.
const BESIDE: f32 = 2.0;

/// [`score_between`] without bounds.
pub fn score(state: &State, seat: usize) -> i64 {
    score_between(state, seat, i64::MIN, i64::MAX).0
}

/// Whether a first network's guess `value` of a score at `turn`, kept from
/// other bounds, is far enough out of `low` and `high` to stand for it: what
/// changed since the gap it was made with is not kept with it ([`trust`]).
pub fn settles(value: i64, low: i64, high: i64, turn: u32) -> bool {
    let sure = sure(value, turn);
    value <= low.saturating_sub(sure) || value >= high.saturating_add(sure)
}

/// The points by which it must be out of them: 95 guesses in a hundred are
/// within 8 of the score at turn 5, 17 at turn 10, 38 at turn 20, and those far
/// from 0 miss by more (E225).
fn sure(value: i64, turn: u32) -> i64 {
    (i64::from(turn) + value.abs() / 32).min(40)
}

/// The score for `seat` of `state`, the start of a turn: the networks', and
/// the two threats they do not see, the HQ that the side to act can take now
/// ([`WIN_NOW`]) and its own that the other could take if it passed (`WIN / 2`
/// less, as in `ice_and_fire_tactics::eval::evaluate`). When one network says
/// that it is far below `low` or above `high`, that network's score stands for
/// the mean of all, and the second result is false: the search only needs to
/// know on which side it is (E222).
pub fn score_between(state: &State, seat: usize, low: i64, high: i64) -> (i64, bool) {
    match state.outcome() {
        Some(Outcome::Win(winner)) => return (if winner == seat { WIN } else { -WIN }, true),
        Some(Outcome::Draw) => return (0, true),
        None => {}
    }
    #[cfg(feature = "analysis")]
    crate::search::playouts::see(state);
    let key = mark(&eval_words(state, seat));
    let known = SCORES.with(|scores| scores.borrow().get(key));
    if let Some(score) =
        known.filter(|&(value, whole)| whole || settles(value, low, high, state.game_turn()))
    {
        return score;
    }
    let me = state.to_act();
    let (margins, reaches) = margins_and_reaches(state);
    let [ours, theirs] = margins;
    let turn = state.game_turn();
    let share = crate::by_turn!(turn, "h4", "h6", "h8", "h10", "h12", "h16", "h99")
        + if turn > 8 && crate::knob!("near") == 5 {
            crate::knob!("q_hand")
        } else {
            0
        };
    let mut beside = eval_beside(state, me, margins, reaches) * share / 100;
    if takes_hq_now(state, ours) {
        beside += WIN_NOW;
    } else if threatens_hq(state, theirs) {
        beside -= WIN / 2;
    }
    let ours = |points: i64| {
        if me == seat {
            points + beside
        } else {
            -points - beside
        }
    };
    let (points, whole) = points(state, (margins, reaches), |points, sure| {
        let value = ours(points);
        value <= low.saturating_sub(sure) || value >= high.saturating_add(sure)
    });
    let value = ours(points);
    SCORES.with(|scores| scores.borrow_mut().set(key, (value, whole)));
    (value, whole)
}

#[cfg(test)]
mod tests;

#[cfg(feature = "analysis")]
pub fn gaps(args: &[String]) -> Result<String, String> {
    near::gaps::run(args)
}
