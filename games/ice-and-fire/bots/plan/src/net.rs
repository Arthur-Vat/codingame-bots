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

mod cells;
mod near;

#[cfg(feature = "analysis")]
pub mod known;

use std::cell::RefCell;

use cg_pack::{in_alphabet, BASE};
use ice_and_fire_engine::{Bits, Outcome, State, CELLS, HQ, SIZE};
use ice_and_fire_tactics::eval::{can_take_hq_now, margin_and_reaches, WIN};

use cells::{Cells, Change, Digits, Reaches, Rows};

use crate::eval::{
    eval_beside, eval_words, exposed_cut, movers_from, KEY_WORDS, MARGIN_MOVER_LEVEL,
};

/// The bitboards read.
const PLANES: usize = 83;
/// The numbers read besides them.
const GLOBALS: usize = 11;
/// The pairs of units of the first layer: twins have the same weights, and one
/// sees the mirror image of the other's map over the diagonal through the HQs
/// (E223), so that the network knows which flank holds what, and scores a
/// position as its mirror image.
const HIDDEN: usize = 56;
/// The same in the wide network. A position's score is the mean of both (E222):
/// the search plays the plan that the score overrates most, and each network
/// overrates others.
const WIDE: usize = 96;
/// The sides from which the wide network, then the small one, see a position: the
/// side to act alone, or both, with the same weights in the first layer
/// (E223).
const VIEWS: [usize; 2] = [2, 1];
/// The boards that each makes of its own.
const BOARDS: [usize; 2] = [0, 16];
/// The bitboard that shows a side what each shows the other.
#[rustfmt::skip]
const EXCHANGED: [usize; PLANES] = [
    0, 3, 4, 1, 2, 8, 9, 10, 5, 6, 7, 12, 11, 14, 13, 15, 17, 16, 19, 18, 21, 20, 23, 22, 25, 24,
    27, 26, 29, 28, 31, 30, 34, 35, 32, 33, 36, 38, 37, 42, 43, 44, 39, 40, 41, 46, 45, 48, 47, 50, 49,
    52, 51, 54, 53, 56, 55, 58, 57, 60, 59, 62, 61, 64, 63, 66, 65, 68, 67, 70, 69, 72, 71, 74, 73,
    76, 75, 77, 79, 78, 80, 82, 81,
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
const ONE: f32 = 2048.0;
/// How much finer than the units' sums a cell's weights are added up, a rank at a
/// time, before they are rounded.
const FINER: f32 = 4.0;
/// What a position is worth when the side to act can take the HQ now (E185).
const WIN_NOW: i64 = 1000;
/// Points a unit of the network's output is worth.
const POINTS: f32 = 80.0;
/// The share of the hand-made evaluation, in percent, added to the networks'
/// score ([`eval_beside`], E220): in the first eight turns, which few playouts
/// tell apart, then after them (E224).
const HAND: [i64; 2] = [80, 25];

/// The second layer's weights are multiples of 1 over this, and the units'
/// values of 1/128: so coarse that a weight fits in 16 bits and a sum in 32.
const FINE: f32 = 1024.0;
/// The pairs of the second layer that count in the wide network's output, then
/// in the small one's: the training brings the rest, of [`DENSE`], to next to
/// nothing (E224).
const KEPT: [usize; 2] = [8, 14];
/// What each number of [`globals`] is divided by.
#[rustfmt::skip]
const PER: [f32; GLOBALS] = [20.0, 20.0, 10.0, 10.0, 10.0, 1.0, 1.0, 50.0, 50.0, 20.0, 20.0];
/// The largest of these numbers, above or below 0.
const MOST: i64 = 200;

/// The weights of a cell of a bitboard for the first layer's pairs, aligned
/// on the processor's cache lines so that a read touches as few as it can.
#[derive(Clone, Copy)]
#[repr(align(64))]
struct Row<const H: usize>([i16; H]);
/// The first layer's factors of a kind of cell, from each side that sees it.
type Factors<const H: usize, const V: usize> = [[[i16; H]; RANKS]; V];

/// The weights, decoded, of a network with `H` pairs of units in its first
/// layer, which sees positions from `V` sides.
struct Net<const H: usize, const V: usize, const D: usize> {
    /// The first layer's factors, [`RANKS`] rows for each bitboard, in steps of the
    /// units' sums, then those of each cell.
    planes: Vec<[f32; H]>,
    /// Those of the boards that the network makes of its own, and what each bitboard
    /// counts for in each, then a cell that is on none: what a cell counts for in a
    /// board, if above 0, multiplies its factors (E229).
    own: Vec<[f32; H]>,
    mix: Vec<f32>,
    cells: Vec<[i16; RANKS]>,
    /// The first layer's for each value of each number, from -[`MOST`].
    numbers: Vec<Row<H>>,
    /// What 1 is in each unit's sum.
    ones: [i16; H],
    /// The second layer's, in steps of 1 / ([`FINE`] * 128), for each of its
    /// pairs: from each side that the first layer sees, those of its units for
    /// their own half plus those for the twins', then less those.
    dense: Vec<Crossed<H, V>>,
    dense_numbers: [[f32; D]; GLOBALS],
    out: [f32; D],
    /// Added to the output, by game turn.
    bias: [f32; 8],
}

/// The digits, in base [`BASE`], that the characters stand for.
fn digits(text: &str) -> Vec<u64> {
    let alphabet: Vec<u32> = (0..0x10000).filter(|&c| in_alphabet(c)).collect();
    let digit = |c| alphabet.partition_point(|&other| other < u32::from(c)) as u64;
    text.chars().map(digit).collect()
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
        let mut odds = vec![(1 << 15, 0); 1280];
        // The model of the bits that nothing foretells: it learns nothing.
        odds[1024].1 = 1 << 20;
        Reader {
            digits: digits(text).into_iter(),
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
    fn new(reader: &mut Reader, own: usize) -> Net<H, V, D> {
        let halvings = reader.rows(1, H);
        let ones: [f32; H] = std::array::from_fn(|i| ONE * 0.5f32.powi(halvings[i] as i32));
        let of_plane = reader.rows(PLANES * RANKS, H);
        let of_own = reader.rows(own * RANKS, H);
        let mix = reader.rows((PLANES + 1) * own.min(1), own);
        let of_cell = reader.rows(RANKS, CELLS);
        let most = [0, 1, 2, 3, 4, 5, 6, 7].map(|r: usize| {
            let of = &of_cell[r * CELLS..][..CELLS];
            of.iter().fold(0f32, |most, x| most.max(x.abs()))
        });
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
        // In steps of the units' sums for the largest share of each rank.
        let rows = |factors: &[f32]| {
            let rows = factors.as_chunks::<H>().0.iter().enumerate();
            rows.map(|(i, row)| {
                let scale = 2.0 * FINER * most[i % RANKS];
                std::array::from_fn(|unit| row[unit] * ones[unit] * scale)
            })
            .collect()
        };
        Net {
            planes: rows(&of_plane),
            own: rows(&of_own),
            mix,
            cells: (0..CELLS)
                .map(|cell| {
                    std::array::from_fn(|r| {
                        (of_cell[r * CELLS + cell] / most[r] * 32767.0).round() as i16
                    })
                })
                .collect(),
            numbers: (0..GLOBALS as i64 * (2 * MOST + 1))
                .map(|i| {
                    let (k, value) = ((i / (2 * MOST + 1)) as usize, i % (2 * MOST + 1) - MOST);
                    Row(std::array::from_fn(|unit| {
                        // The number that is always 1 brings the units' bias.
                        let bias = if k == 6 { base[unit] } else { 0.0 };
                        let sum = value as f32 / PER[k] * (globals[k * H + unit] + bias);
                        // Past 16 bits it wraps, and the sum of all is right.
                        (sum * ones[unit]).round() as i64 as i16
                    }))
                })
                .collect(),
            ones: ones.map(|one| one as i16),
            dense: kept[..D]
                .iter()
                .map(|&i| {
                    std::array::from_fn(|view| {
                        [1.0, -1.0].map(|sign| {
                            std::array::from_fn(|unit| {
                                let [a, b] = [0, 1].map(|half| {
                                    let weight = dense[(2 * (view * H + unit) + half) * DENSE + i];
                                    // For a unit's value in steps of its own ([`Net::ones`]).
                                    (weight * FINE).round() * (ONE / ones[unit])
                                });
                                (a + sign * b) as i16
                            })
                        })
                    })
                })
                .collect(),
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
#[derive(Clone, Copy)]
struct Last<const H: usize, const V: usize> {
    /// The units', then their twins', from each side.
    sums: cells::Row<H, V>,
    /// The numbers and what they add to the units, from each side.
    numbers: [[i64; GLOBALS]; V],
    given: [[i16; H]; V],
}

impl<const H: usize, const V: usize> Last<H, V> {
    const NONE: Last<H, V> = Last {
        sums: cells::Row([[cells::Half([0; H]); 2]; V]),
        numbers: [[0; GLOBALS]; V],
        given: [[0; H]; V],
    };
}

/// The positions of one side to act that a network saw last, each with what it
/// keeps of it. The next one starts from the nearest: a third less cells change
/// than from the last one of the same reply (E227).
struct Ring<T> {
    /// One more than the ring holds, which the next one is made in.
    kept: Vec<(Cells, T)>,
    /// The places of those that it holds, then of the free one.
    places: [usize; RING + 1],
    /// Which of them is the oldest, which the next one takes the place of.
    oldest: usize,
}

impl<T> Ring<T> {
    fn new(none: impl Fn() -> T) -> Ring<T> {
        Ring {
            kept: (0..=RING).map(|_| (Cells::NONE, none())).collect(),
            places: std::array::from_fn(|at| at),
            oldest: 0,
        }
    }

    /// The place of the position nearest to `new`, and the cells that differ.
    fn nearest(&self, new: &Digits) -> (usize, u32) {
        let far = |&at: &usize| (at, self.kept[at].0.far(new));
        let kept = self.places[..RING].iter().map(far);
        kept.min_by_key(|kept| kept.1).expect("kept")
    }

    /// The place of the free one, which takes that of the oldest in the ring.
    fn next(&mut self) -> usize {
        self.places.swap(self.oldest, RING);
        let at = self.places[self.oldest];
        self.oldest = (self.oldest + 1) % RING;
        at
    }

    /// The one at `from`, and the free one.
    fn step(&mut self, from: usize) -> [&mut (Cells, T); 2] {
        let to = self.next();
        self.kept.get_disjoint_mut([from, to]).expect("two places")
    }
}

/// The positions that a [`Ring`] keeps.
const RING: usize = 6;

/// Those of each network, for one side to act.
struct Rings {
    small: Ring<Last<HIDDEN, { VIEWS[1] }>>,
    /// With its gap: the whole output less the small network's, which changes
    /// little from a position to those near it; 0 for none.
    wide: Ring<(Last<WIDE, { VIEWS[0] }>, f32)>,
    near: Ring<near::Seen>,
}

impl Rings {
    fn new() -> Rings {
        Rings {
            small: Ring::new(|| Last::NONE),
            wide: Ring::new(|| (Last::NONE, 0.0)),
            near: Ring::new(|| near::Seen::NONE),
        }
    }
}

/// The networks, the wide one and the small one.
type Nets = (
    Net<WIDE, { VIEWS[0] }, { KEPT[0] }>,
    Net<HIDDEN, { VIEWS[1] }, { KEPT[1] }>,
);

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
    static NET: Nets = {
        let mut reader = packed();
        (Net::new(&mut reader, BOARDS[0]), Net::new(&mut reader, BOARDS[1]))
    };
    static NEAR: near::Near = near::Near::new();
    /// By side to act.
    static RINGS: RefCell<[Rings; 2]> = RefCell::new([Rings::new(), Rings::new()]);
    /// The rows, and the cells that changed since the last position.
    static SHARED: RefCell<(Rows, Vec<Change>)> = RefCell::new((Rows::new(), Vec::new()));
    /// Scores by the [`mark`] of the position, one entry a slot, and whether
    /// all the networks were asked.
    static SCORES: RefCell<Known> = RefCell::new(Known::new());
}

/// Decodes the weights (30 to 60 ms), for the first turn's time.
pub fn load() {
    NET.with(|_| ());
    NEAR.with(|_| ());
}

/// Forgets the scores and the gaps of the turns before, so that a turn's
/// answer depends on its position alone.
pub fn start() {
    RINGS.with(|rings| {
        for rings in rings.borrow_mut().iter_mut() {
            rings.wide = Ring::new(|| (Last::NONE, 0.0));
        }
    });
    SCORES.with(|scores| scores.borrow_mut().clear());
}

/// 64 bits that stand for everything a score reads of a position ([`eval_words`]):
/// two positions share them by accident about once in 10^19. They take the
/// place of the key itself, whose 360 bytes an entry the caches cannot hold.
fn mark(key: &[u64; KEY_WORDS]) -> u64 {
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

/// The [`mark`] of `state` seen from `seat`. The code is there once for all who
/// ask, as [`Cells::far`]'s is.
#[inline(never)]
pub fn mark_of(state: &State, seat: usize) -> u64 {
    mark(&eval_words(state, seat))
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

/// The same for the small network, which reads [`NO_CUTS`] in place of the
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
        // The side to act has its income in its gold already (E229).
        margins[0].saturating_sub(state.income(x)).clamp(-200, 100),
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

/// The weights of a second unit for the sums and for the differences of the units
/// and their twins, and these, from each side.
type Crossed<const H: usize, const V: usize> = [[[i16; H]; 2]; V];

/// Twice what a second unit, then its twin, make of `values`.
#[inline(always)]
fn crossed<const H: usize, const V: usize>(
    values: &Crossed<H, V>,
    rows: &Crossed<H, V>,
) -> [i32; 2] {
    // In eight sums of each and over both at once, the compiler takes one
    // instruction for eight products; written otherwise it takes several (E227).
    let mut sums = [[0; 8]; 2];
    for (values, rows) in values.iter().zip(rows) {
        let eights = |half: usize| {
            let (values, rows) = (
                values[half].as_chunks::<8>().0,
                rows[half].as_chunks::<8>().0,
            );
            values.iter().zip(rows)
        };
        for ((a, b), (c, d)) in eights(0).zip(eights(1)) {
            for i in 0..8 {
                sums[0][i] += i32::from(a[i]) * i32::from(b[i]);
                sums[1][i] += i32::from(c[i]) * i32::from(d[i]);
            }
        }
    }
    let [sum, less] = sums.map(|sums| sums.iter().sum::<i32>());
    [sum + less, sum - less]
}

impl<const H: usize, const V: usize, const D: usize> Net<H, V, D> {
    /// The first layer's factors of a cell that is on these bitboards, from each side.
    fn factors(&self, planes: &[usize]) -> Factors<H, V> {
        std::array::from_fn(|view| {
            let mut all = [[0.0; H]; RANKS];
            let mut add = |rows: &[[f32; H]], by: f32| {
                for (sums, row) in all.iter_mut().zip(rows) {
                    for (sum, x) in sums.iter_mut().zip(row) {
                        *sum += by * x;
                    }
                }
            };
            let boards = self.own.len() / RANKS;
            let mut counts = self.mix[PLANES * boards..].to_vec();
            for &plane in planes {
                let plane = [plane, EXCHANGED[plane]][view];
                add(&self.planes[plane * RANKS..], 1.0);
                for (count, x) in counts.iter_mut().zip(&self.mix[plane * boards..]) {
                    *count += x;
                }
            }
            for (rows, count) in self.own.chunks(RANKS).zip(counts) {
                if count > 0.0 {
                    add(rows, count);
                }
            }
            all.map(|row| row.map(|sum: f32| sum as i16))
        })
    }

    /// What a cell of these factors adds to the units, then to their twins, from each
    /// side. The twins see the mirror image, the other side the map from its corner.
    fn row(&self, cell: usize, factors: &Factors<H, V>) -> cells::Row<H, V> {
        cells::Row(std::array::from_fn(|view| {
            let cell = [cell, CELLS - 1 - cell][view];
            [cell, mirror(cell)].map(|cell| {
                // What the eight products lose on average, and half of the last place.
                let mut sums = [5; H];
                for (row, share) in factors[view].iter().zip(&self.cells[cell]) {
                    for (sum, x) in sums.iter_mut().zip(row) {
                        *sum += ((i32::from(*share) * i32::from(*x)) >> 16) as i16;
                    }
                }
                cells::Half(sums.map(|sum| sum >> 2))
            })
        }))
    }

    /// The network's output for the numbers `numbers` and the position that the
    /// cells in `changes`, whose rows are in `rows`, make of `last`: `next`
    /// becomes this one. `at` is the place of the turn in the bias.
    fn output(
        &self,
        (last, next): (&Last<H, V>, &mut Last<H, V>),
        (rows, changes): (&[cells::Row<H, V>], &[Change]),
        numbers: &[i64; GLOBALS],
        at: f32,
    ) -> f32 {
        let mut values = [[[0; H]; 2]; V];
        for (view, values) in values.iter_mut().enumerate() {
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
            (next.numbers[view], next.given[view]) = (numbers, given);
            // The units, then their twins.
            for (side, values) in values.iter_mut().enumerate() {
                // A copy that the compiler keeps in registers.
                let mut sums = last.sums.0[view][side].0;
                for (_, _, places) in changes {
                    let [old, new] = places.map(|at| rows[at as usize].0[view][side]);
                    for ((sum, old), new) in sums.iter_mut().zip(&old.0).zip(&new.0) {
                        *sum = sum.wrapping_sub(*old).wrapping_add(*new);
                    }
                }
                next.sums.0[view][side].0 = sums;
                for (((unit, sum), given), one) in
                    values.iter_mut().zip(&sums).zip(&given).zip(&self.ones)
                {
                    *unit = (sum.saturating_add(*given).max(0).min(*one) + 1) >> 1;
                }
            }
        }
        let mut shared = [0.0; D];
        for ((number, per), row) in numbers.iter().zip(PER).zip(&self.dense_numbers) {
            let number = *number as f32 / per;
            for (sum, weight) in shared.iter_mut().zip(row) {
                *sum += number * weight;
            }
        }
        // A second unit and its twin weigh the units and their twins crosswise, so
        // that both follow from the sums and the differences of these.
        for [units, twins] in &mut values {
            for (unit, twin) in units.iter_mut().zip(twins) {
                (*unit, *twin) = (*unit + *twin, *unit - *twin);
            }
        }
        let mut output = 0f32;
        for ((rows, given), weight) in self.dense.iter().zip(&shared).zip(&self.out) {
            for sum in crossed(&values, rows) {
                output += (sum as f32 / (FINE * ONE) + given).max(0.0) * weight;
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

/// The margins and the reaches that the networks read, of the side to act and
/// of the other ([`margin_and_reaches`], with the movers of
/// [`MARGIN_MOVER_LEVEL`]). The side to act has its income of the turn in its gold
/// already: what it can take is for its gold alone. Then the reaches for half as
/// much (E229).
fn margins_and_reaches(state: &State) -> ([i64; 2], Reaches) {
    let me = state.to_act();
    let of = |side: usize, gold: i64| {
        let movers = movers_from(state, side, MARGIN_MOVER_LEVEL);
        margin_and_reaches(state, side, movers, (gold, gold / 2))
    };
    let (ours, rx, qx) = of(me, state.gold(me));
    let (theirs, ry, qy) = of(1 - me, state.gold(1 - me) + state.income(1 - me));
    ([ours, theirs], [[rx, ry], [qx, qy]])
}

/// The mean of the networks' scores, in points, of `state`, the start of the
/// turn of the side to act, for it; or what the small network makes of it, and
/// false, when `enough` says so of that.
fn points(
    state: &State,
    (margins, reaches): ([i64; 2], Reaches),
    enough: impl Fn(i64, i64) -> bool,
) -> (i64, bool) {
    let me = state.to_act();
    let digits = cells::digits(state, reaches);
    let numbers = first_globals(state, margins);
    // The bias goes from one entry to the next every two turns from 4 on.
    let at = ((state.game_turn() as f32 - 4.0) / 2.0).clamp(0.0, 6.999);
    let points = |output: f32| (output * POINTS) as i64;
    let ask = |rings: &mut Rings, (rows, changes): &mut (Rows, Vec<Change>), all: &Nets| {
        let (wide, small) = all;
        let (from, _) = rings.small.nearest(&digits);
        let [(last, sums), (cells, next)] = rings.small.step(from);
        let new = cells.follow(last, (state, &digits), (all, rows), changes);
        let sums = (if new { &Last::NONE } else { sums }, next);
        let first = small.output(sums, (&rows.small, changes), &numbers, at);
        let (from, far) = rings.wide.nearest(&digits);
        let gap = rings.wide.kept[from].1 .1;
        let (share, sure) = trust(gap, far as f32, state.game_turn() as f32);
        let guess = points(first + gap * share);
        if enough(guess, sure) {
            return (guess, false);
        }
        let numbers = globals(state, margins, reaches[0]);
        // The wide network reads the same cells.
        let [(last, (sums, _)), (known, (next, gap))] = rings.wide.step(from);
        let new = known.copy(Some(last), cells, changes);
        let sums = (if new { &Last::NONE } else { sums }, next);
        let sum = first + BESIDE * wide.output(sums, (&rows.wide, changes), &numbers, at);
        // The correction keeps too much of a position to copy it: it goes on from
        // the nearest itself, unless that is so far that it can serve others.
        let near = &mut rings.near;
        let (mut from, far) = near.nearest(&digits);
        if far > 30 {
            from = near.places[near.oldest];
            near.oldest = (near.oldest + 1) % RING;
        }
        let (known, seen) = &mut near.kept[from];
        known.copy(None, cells, changes);
        let near = NEAR.with(|net| net.output(seen, state, changes, &numbers));
        let phase = [6, 12].iter().filter(|&&turn| state.game_turn() > turn);
        let mean = sum / (1.0 + BESIDE) + CORRECTS[phase.count()] * near;
        *gap = mean - first;
        (points(mean), true)
    };
    if SHARED.with(|shared| shared.borrow_mut().0.on(state)) {
        RINGS.with(|rings| *rings.borrow_mut() = [Rings::new(), Rings::new()]);
    }
    RINGS.with(|rings| {
        let rings = &mut rings.borrow_mut()[me];
        SHARED.with(|shared| NET.with(|nets| ask(rings, &mut shared.borrow_mut(), nets)))
    })
}

/// How much of the gap `gap` of a position still holds for one of which `far`
/// cells differ, at `turn`, and the points by which a guess must be out of the
/// bounds to stand for the score: about as many points are lost to wrong answers
/// as with the margin of [`sure`], for fewer questions (E225, E227).
fn trust(gap: f32, far: f32, turn: f32) -> (f32, i64) {
    if gap == 0.0 {
        return (0.0, (13.0 + 1.43 * turn) as i64);
    }
    let sure = 0.4 + 0.21 * turn * far.sqrt();
    (1.0 / (1.0 + far / 50.0), sure as i64)
}

/// How much the wide network counts in the mean, where the small one counts 1.
const BESIDE: f32 = 2.0;

/// How much of what the correction ([`near`]) says is added to the mean, up to
/// turn 6, up to turn 12 and after. At 1, as it was trained, it gains nothing in
/// games (E226).
const CORRECTS: [f32; 3] = [0.67, 0.4, 0.6];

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
/// the HQ that the side to act can take now ([`WIN_NOW`]), which they do not see.
/// Its own HQ, when the other could take it if it passed, is not lost yet: such
/// positions are won as often as the networks say, so nothing more is taken off,
/// for half a win before E228. When one network says that the score is far below
/// `low` or above `high`, that network's score stands for the mean of all, and
/// the second result is false: the search only needs to know on which side it is
/// (E222).
pub fn score_between(state: &State, seat: usize, low: i64, high: i64) -> (i64, bool) {
    match state.outcome() {
        Some(Outcome::Win(winner)) => return (if winner == seat { WIN } else { -WIN }, true),
        Some(Outcome::Draw) => return (0, true),
        None => {}
    }
    #[cfg(feature = "analysis")]
    crate::search::playouts::see(state);
    let key = mark_of(state, seat);
    let known = SCORES.with(|scores| scores.borrow().get(key));
    if let Some(score) =
        known.filter(|&(value, whole)| whole || settles(value, low, high, state.game_turn()))
    {
        return score;
    }
    let me = state.to_act();
    let (margins, reaches) = margins_and_reaches(state);
    let share = HAND[usize::from(state.game_turn() > 8)];
    let mut beside = eval_beside(state, me, margins, reaches[0]) * share / 100;
    if takes_hq_now(state, margins[0]) {
        beside += WIN_NOW;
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
