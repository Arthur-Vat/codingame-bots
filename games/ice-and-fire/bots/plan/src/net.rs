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
mod alt;
#[allow(clippy::invisible_characters)]
mod alt1;
#[allow(clippy::invisible_characters)]
mod alt2;
#[allow(clippy::invisible_characters)]
mod alt3;
#[allow(clippy::invisible_characters)]
mod alt4;
#[allow(clippy::invisible_characters)]
mod alt5;
#[allow(clippy::invisible_characters)]
#[allow(clippy::invisible_characters)]
#[allow(clippy::invisible_characters)]
#[allow(clippy::invisible_characters)]
mod weights;

mod cells;
mod near;

#[cfg(feature = "analysis")]
pub mod known;

use std::cell::{Cell, RefCell};

use cg_pack::{in_alphabet, BASE};
use ice_and_fire_engine::state::MAX_TURNS;
use ice_and_fire_engine::{Bits, Outcome, State, CELLS, HQ, SIZE};
use ice_and_fire_tactics::chain::{cost_to_within, UNREACHABLE};
use ice_and_fire_tactics::eval::{can_take_hq_now, margin_and_reach, WIN};

use cells::{Cells, Change, Digits, Rows};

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
/// values of 1/128: so coarse that a weight fits in 16 bits and a sum in 32.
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
/// on the processor's cache lines so that a read touches as few as it can.
#[derive(Clone, Copy)]
#[repr(align(64))]
struct Row<const H: usize>([i16; H]);

/// The weights, decoded, of a network with `H` pairs of units in its first
/// layer, which sees positions from `V` sides.
struct Net<const H: usize, const V: usize, const D: usize> {
    /// The first layer's, for each bitboard and cell.
    cells: Vec<cells::Row<H, V>>,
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
    /// Scratch (E227): it has `pairs` pairs, and the others do nothing.
    fn new(reader: &mut Reader, pairs: usize) -> Net<H, V, D> {
        // Rows of `pairs` weights made rows of `H`.
        let wider = |weights: Vec<f32>| -> Vec<f32> {
            let of = |row: &[f32]| (0..H).map(|i| row.get(i).copied().unwrap_or(0.0)).collect();
            weights.chunks(pairs).flat_map::<Vec<f32>, _>(of).collect()
        };
        let halvings = wider(reader.rows(1, pairs));
        let ones: [f32; H] = std::array::from_fn(|i| ONE * 0.5f32.powi(halvings[i] as i32));
        let of_plane = wider(reader.rows(PLANES * RANKS, pairs));
        let of_cell = reader.rows(RANKS, CELLS);
        let dense = reader.rows(V * pairs, 2 * DENSE);
        let dense: Vec<f32> = (dense.chunks(pairs * 2 * DENSE))
            .flat_map(|view| {
                let mut view = view.to_vec();
                view.resize(H * 2 * DENSE, 0.0);
                view
            })
            .collect();
        let dense_numbers = reader.rows(GLOBALS, DENSE);
        let globals = wider(reader.rows(GLOBALS, pairs));
        let base = wider(reader.rows(1, pairs));
        let out = reader.rows(1, DENSE);
        let bias = reader.rows(1, 8);
        let mut kept: Vec<usize> = (0..DENSE).collect();
        kept.sort_by(|&i, &j| out[j].abs().total_cmp(&out[i].abs()));
        debug_assert!(kept[D..].iter().all(|&i| out[i].abs() < 0.005));
        let sums = |weights: &[f32], k: usize| -> [f32; D] {
            std::array::from_fn(|i| weights[k * DENSE + kept[i]])
        };
        let cells: Vec<Row<H>> = (0..PLANES * CELLS)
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
        // The twins see the mirror image, the other side the map from its corner.
        let cells = (0..PLANES * CELLS).map(|i| {
            let (plane, cell) = (i / CELLS, i % CELLS);
            cells::Row(std::array::from_fn(|view| {
                let (plane, cell) = [(plane, cell), (EXCHANGED[plane], CELLS - 1 - cell)][view];
                [cell, mirror(cell)].map(|cell| cells::Half(cells[plane * CELLS + cell].0))
            }))
        });
        Net {
            cells: cells.collect(),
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
fn packed(file: usize) -> Reader {
    Reader::new(alt::ALL[file].0)
}

/// The first layer's sums of a position that a network saw before.
#[derive(Clone)]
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

/// The same for each network.
#[derive(Clone)]
struct Lasts {
    /// The cells as the wide network and the correction saw them last, then as
    /// each other network did.
    cells: [Cells; NETS + 1],
    wide: Last<WIDE, { VIEWS[0] }>,
    others: [Last<HIDDEN, { VIEWS[1] }>; NETS],
    near: near::Seen,
    stale: bool,
    /// The mean of all the networks' outputs less that of the first one, the
    /// first two, and so on, when all were last asked: they change little
    /// between two leaves of the same reply.
    gaps: [f32; NETS],
}

impl Lasts {
    const NONE: Lasts = Lasts {
        cells: [Cells::NONE; NETS + 1],
        wide: Last::NONE,
        others: [Last::NONE; NETS],
        near: near::Seen::NONE,
        stale: false,
        gaps: [0.0; NETS],
    };
}

/// What the networks share from one position to the next: the rows of the wide
/// one, then of the others, then the cells that changed.
struct Shared {
    wide: Rows<WIDE, { VIEWS[0] }>,
    others: [Rows<HIDDEN, { VIEWS[1] }>; NETS],
    changes: Vec<Change>,
}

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
    static NET: [(Net<WIDE, { VIEWS[0] }, { KEPT[0] }>, [Net<HIDDEN, { VIEWS[1] }, { KEPT[1] }>; NETS]); 2] = {
        let of = |file: i64| {
            let mut reader = packed(file as usize);
            {
                let (_, wide, small) = alt::ALL[file as usize];
                (Net::new(&mut reader, wide), std::array::from_fn(|_| Net::new(&mut reader, small)))
            }
        };
        let main = (crate::knob!("wide"), crate::knob!("small"));
        let inner = (crate::knob!("i_wide"), crate::knob!("i_small"));
        let or = |inner: i64, main: i64| if inner == 0 { main } else { inner };
        [main, (or(inner.0, main.0), or(inner.1, main.1))].map(|(wide, small)| {
            let (first, others) = of(wide);
            (first, if small == wide { others } else { of(small).1 })
        })
    };
    static NEAR: [near::Near; 2] = {
        let (main, inner) = (crate::knob!("near"), crate::knob!("i_near"));
        [main, if inner == 0 { main } else { inner }].map(|file| near::Near::new(file as usize))
    };
    static LASTS: RefCell<Vec<Lasts>> = RefCell::new(vec![Lasts::NONE; 4 * PLACES]);
    static SHARED: RefCell<Shared> = RefCell::new(Shared {
        wide: Rows::new(),
        others: std::array::from_fn(|_| Rows::new()),
        changes: Vec::new(),
    });
    static PLACE: Cell<usize> = const { Cell::new(PLACES - 1) };
    /// Scores by the [`mark`] of the position, one entry a slot, and whether
    /// all the networks were asked.
    static SCORES: RefCell<Known> = RefCell::new(Known::new());
}

/// Decodes the weights (30 to 60 ms), for the first turn's time.
pub fn load() {
    NET.with(|_| ());
    NEAR.with(|_| ());
}

/// Whether the short games have networks of their own, and are being played.
pub fn others() -> bool {
    crate::search::knobs::INNER.get()
        && crate::knob!("i_wide") + crate::knob!("i_small") + crate::knob!("i_near") > 0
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
    /// What a cell of this kind adds to the units, then to their twins, from each
    /// side.
    fn row(&self, cell: usize, kind: u16) -> cells::Row<H, V> {
        let mut row = Last::<H, V>::NONE.sums;
        for plane in cells::on(kind) {
            let weights = self.cells[plane * CELLS + cell].0.as_flattened();
            for (sums, weights) in row.0.as_flattened_mut().iter_mut().zip(weights) {
                for (sum, weight) in sums.0.iter_mut().zip(&weights.0) {
                    *sum += weight;
                }
            }
        }
        row
    }

    /// The network's output for the numbers `numbers` and the position that the
    /// cells in `changes`, whose rows are in `rows`, make of `last`, which becomes
    /// this one. `at` is the place of the turn in the bias.
    fn output(
        &self,
        last: &mut Last<H, V>,
        (rows, changes): (&Rows<H, V>, &[Change]),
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
            (last.numbers[view], last.given[view]) = (numbers, given);
            // The units, then their twins.
            for (side, values) in values.iter_mut().enumerate() {
                // A copy that the compiler keeps in registers.
                let mut sums = last.sums.0[view][side].0;
                for (_, _, places) in changes {
                    let [old, new] = places.map(|at| rows.rows[at as usize].0[view][side]);
                    for ((sum, old), new) in sums.iter_mut().zip(&old.0).zip(&new.0) {
                        *sum = sum.wrapping_sub(*old).wrapping_add(*new);
                    }
                }
                last.sums.0[view][side].0 = sums;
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
                output += (sum as f32 / (FINE * 256.0) + given).max(0.0) * weight;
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
    let digits = cells::digits(state, reaches);
    let numbers = first_globals(state, margins);
    // The bias goes from one entry to the next every two turns from 4 on.
    let at = ((state.game_turn() as f32 - 4.0) / 2.0).clamp(0.0, 6.999);
    let points = |output: f32| (output * POINTS) as i64;
    let own = usize::from(others());
    let ask = |lasts: &RefCell<Vec<Lasts>>, shared: &RefCell<Shared>| {
        let last = &mut lasts.borrow_mut()[2 * PLACES * own + 2 * PLACE.with(Cell::get) + me];
        let shared = &mut *shared.borrow_mut();
        let changes = &mut shared.changes;
        NET.with(|both| {
            let (wide, nets) = &both[own];
            let mut sum = 0.0;
            // The mean of the networks asked so far, after each.
            let mut means = [0.0; NETS];
            for (index, net) in nets.iter().enumerate() {
                let rows = &mut shared.others[index];
                if last.cells[index + 1].follow((state, &digits), (net, rows), changes) {
                    last.others[index] = Last::NONE;
                }
                sum += net.output(&mut last.others[index], (rows, changes), &numbers, at);
                means[index] = sum / (index + 1) as f32;
                let (share, sure) = trust(last, &digits, index, state.game_turn() as f32);
                let guess = points(means[index] + last.gaps[index] * share);
                if enough(guess, sure) {
                    return (guess, false);
                }
            }
            let numbers = globals(state, margins, reaches);
            let rows = &mut shared.wide;
            if last.cells[0].follow((state, &digits), (wide, rows), changes) {
                last.wide = Last::NONE;
            }
            let beside = BESIDE * crate::knob!("beside") as f32 / 200.0;
            sum += beside * wide.output(&mut last.wide, (rows, changes), &numbers, at);
            // Its sums follow every change of the wide network's cells, or start again.
            let far = crate::search::knobs::INNER.get() && crate::knob!("s_near") == 0;
            let near = if far {
                last.near = near::Seen::NONE;
                last.stale = true;
                0.0
            } else {
                if std::mem::take(&mut last.stale) {
                    last.near = near::Seen::NONE;
                    Cells::NONE
                        .clone()
                        .follow((state, &digits), (wide, rows), changes);
                }
                NEAR.with(|net| net[own].output(&mut last.near, state, changes, &numbers))
            };
            let phase = [6, 12].iter().filter(|&&turn| state.game_turn() > turn);
            let mean = sum / (NETS as f32 + beside)
                + CORRECTS[phase.count()] * near * (crate::knob!("corrects") as f32 / 100.0);
            last.gaps = means.map(|part| mean - part);
            (points(mean), true)
        })
    };
    LASTS.with(|lasts| SHARED.with(|shared| ask(lasts, shared)))
}

/// How much of the gap kept for the network `index` still holds for the cells of
/// `new`, and the points by which its guess must be out of the bounds to stand
/// for the score. Both follow from the cells that changed
/// hands since all the networks were asked, and from the turn: 95 guesses in a
/// hundred are within 18 points when none did, and within 76 when more than 20
/// did, which no fixed margin tells apart (E225).
fn trust(last: &Lasts, new: &Digits, index: usize, turn: f32) -> (f32, i64) {
    if last.gaps[index] == 0.0 {
        return (0.0, (unsure() * (5.0 + 0.55 * turn)) as i64);
    }
    let cells = cells::moved(&last.cells[0].digits, new) as f32;
    let sure = unsure() * (2.0 + 0.2 * turn * cells.sqrt());
    (1.0 / (1.0 + cells / 10.0), sure as i64)
}

/// What multiplies the mean miss of a guess in [`trust`]: as many points are
/// lost to wrong answers as with the margin of [`sure`], for fewer questions, when
/// the wide network counts 1.
const UNSURE: f32 = 2.6;

fn unsure() -> f32 {
    let share = if crate::search::knobs::INNER.get() {
        crate::knob!("s_sure")
    } else {
        crate::knob!("m_sure")
    };
    UNSURE * share as f32 / 100.0
}

/// How much the wide network counts in the mean, where the others count 1.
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
    let inner = crate::search::knobs::INNER.get();
    let far = others() || inner && crate::knob!("s_near") == 0;
    let key = mark(&eval_words(state, seat)) ^ if far { 0x5bd1_e995_9e37_79b9 } else { 0 };
    let known = SCORES.with(|scores| scores.borrow().get(key));
    if let Some(score) =
        known.filter(|&(value, whole)| whole || settles(value, low, high, state.game_turn()))
    {
        return score;
    }
    let me = state.to_act();
    let (margins, reaches) = margins_and_reaches(state);
    let [ours, theirs] = margins;
    let share = if state.game_turn() > 8 {
        crate::knob!("hand_b")
    } else {
        crate::knob!("hand_a")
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
