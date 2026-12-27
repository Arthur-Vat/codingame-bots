//! Scratch (E226): one layer that reads each cell with its neighbours, summed
//! over both lands and the free cells, which corrects the wide network. Its
//! sums follow from those of a position seen before by the cells that changed.

#[allow(clippy::invisible_characters)]
mod alone;
#[allow(clippy::invisible_characters)]
mod longer;
#[allow(clippy::invisible_characters)]
mod teach0;
#[allow(clippy::invisible_characters)]
mod teach1;
#[allow(clippy::invisible_characters)]
mod teach2;
#[allow(clippy::invisible_characters)]
mod teach3;
#[allow(clippy::invisible_characters)]
mod teach4;
#[allow(clippy::invisible_characters)]
mod teach5;
#[allow(clippy::invisible_characters)]
mod teach6;
#[allow(clippy::invisible_characters)]
mod weights;

use cg_pack::{in_alphabet, BASE};
use ice_and_fire_engine::{Bits, State, CELLS, HQ, SIZE};

use weights::{HEAD, SCALES, WEIGHTS};

/// The bitboards it reads.
const PLANES: usize = 20;
/// The numbers.
const NUMBERS: usize = 10;
/// The land of the side to act, the other's, the free cells.
const AREAS: usize = 3;
/// What 1 is in a unit's sum.
const ONE: f32 = 256.0;
/// What the areas' sums are divided by for the second layer.
const COARSE: f32 = 8.0;

/// A cell's units.
#[derive(Clone, Copy)]
#[repr(align(16))]
struct Row<const U: usize>([i16; U]);

/// The weights, decoded.
pub struct Near<const U: usize> {
    /// What a cell of each [`kind`] adds to the 9 around it.
    kinds: Vec<[Row<U>; 9]>,
    /// The same of a cell of the map, a mine spot and either HQ.
    fixed: [[Row<U>; 9]; 4],
    /// The units of each cell of an empty map.
    empty: Vec<Row<U>>,
    /// Each second unit's weights, in steps of its own.
    head: Vec<([[i16; U]; AREAS], f32)>,
    numbers: [[f32; HEAD]; NUMBERS],
    base: [f32; HEAD],
    out: [f32; HEAD],
    /// Added to the output, by turn, then what it is worth in the network's scale.
    turns: Vec<[f32; 2]>,
}

/// The sums of a position seen before.
#[derive(Clone)]
pub struct Seen<const U: usize> {
    planes: [Bits; PLANES],
    areas: [Bits; AREAS],
    kinds: [u8; CELLS],
    units: Vec<Row<U>>,
    /// The map's cells around each, itself too, with their places in the kernel.
    around: Vec<([(u8, u8); 9], u8)>,
    sums: [[i16; U]; AREAS],
}

impl<const U: usize> Seen<U> {
    pub const NONE: Seen<U> = Seen {
        planes: [Bits::EMPTY; PLANES],
        areas: [Bits::EMPTY; AREAS],
        kinds: [0; CELLS],
        units: Vec::new(),
        around: Vec::new(),
        sums: [[0; U]; AREAS],
    };
}

/// The bitboards that do not change in a game.
const FIXED: [usize; 4] = [0, 1, 18, 19];

/// What the bitboards that change hold at `cell`, of 120: the land, with the
/// occupant, and what each side can take.
#[inline(always)]
fn kind(planes: &[Bits; PLANES], cell: usize) -> u8 {
    let bit = |plane: usize| u8::from(planes[plane].test(cell));
    let land = bit(2) + bit(4) + 3 * bit(3) + bit(5);
    let occupant = (bit(6) | bit(9))
        + 2 * (bit(7) | bit(10))
        + 3 * (bit(8) | bit(11))
        + 4 * (bit(12) | bit(13))
        + 5 * (bit(14) | bit(15));
    30 * (bit(16) + 2 * bit(17)) + 6 * land + occupant
}

/// The bitboards that a cell of this kind is on.
fn on(kind: usize) -> Vec<usize> {
    let (reach, land, occupant) = (kind / 30, kind / 6 % 5, kind % 6);
    let mut planes = match land {
        0 => vec![],
        1 => vec![2],
        2 => vec![2, 4],
        3 => vec![3],
        _ => vec![3, 5],
    };
    if occupant > 0 && land > 0 {
        let theirs = usize::from(land > 2);
        planes.push(match occupant {
            4 => 12 + theirs,
            5 => 14 + theirs,
            _ => 5 + occupant + 3 * theirs,
        });
    }
    planes.extend((reach & 1 != 0).then_some(16));
    planes.extend((reach & 2 != 0).then_some(17));
    planes
}

/// A cell's units as the areas sum them, in steps of [`COARSE`].
#[inline(always)]
fn coarse<const U: usize>(units: &Row<U>) -> [i16; U] {
    let mut out = [0; U];
    for (out, unit) in out.iter_mut().zip(&units.0) {
        *out = ((*unit).max(0) + 4) >> 3;
    }
    out
}

/// The sum of the products.
#[inline(never)]
fn dot(a: &[i16], b: &[i16]) -> i32 {
    a.iter()
        .zip(b)
        .map(|(a, b)| i32::from(*a) * i32::from(*b))
        .sum()
}

/// The bitboards, x being the side to act, from the cells each can take.
fn planes(state: &State, [rx, ry]: [Bits; 2]) -> [Bits; PLANES] {
    let x = state.to_act();
    let y = 1 - x;
    let (ox, oy) = (state.owned(x), state.owned(y));
    let level = |set: Bits, level: u8| set & state.units_of_level(level);
    let (towers, mines) = (state.towers(), state.mines());
    [
        state.map().valid,
        state.map().spots,
        ox,
        oy,
        state.active(x),
        state.active(y),
        level(ox, 1),
        level(ox, 2),
        level(ox, 3),
        level(oy, 1),
        level(oy, 2),
        level(oy, 3),
        towers & ox,
        towers & oy,
        mines & ox,
        mines & oy,
        rx,
        ry,
        Bits::cell(HQ[x]),
        Bits::cell(HQ[y]),
    ]
}

impl<const U: usize> Near<U> {
    /// The one trained for a short time, the longer one, or that of the small network.
    pub fn new(which: usize) -> Near<U> {
        let (weights, scales): (&str, &[f32]) = match which {
            0 => (WEIGHTS, &SCALES),
            1 => (longer::WEIGHTS, &longer::SCALES),
            3 => (teach0::WEIGHTS, &teach0::SCALES),
            4 => (teach1::WEIGHTS, &teach1::SCALES),
            5 => (teach2::WEIGHTS, &teach2::SCALES),
            6 => (teach3::WEIGHTS, &teach3::SCALES),
            7 => (teach4::WEIGHTS, &teach4::SCALES),
            8 => (teach5::WEIGHTS, &teach5::SCALES),
            9 => (teach6::WEIGHTS, &teach6::SCALES),
            _ => (alone::WEIGHTS, &alone::SCALES),
        };
        let alphabet: Vec<u32> = (0..0x10000).filter(|&c| in_alphabet(c)).collect();
        let digits: Vec<u32> = weights
            .chars()
            .map(|c| alphabet.partition_point(|&other| other < u32::from(c)) as u32)
            .collect();
        // Three weights of 1,500 steps in two characters.
        let mut digits = digits.chunks(2).flat_map(|pair| {
            let three = pair[0] * BASE + pair[1];
            [three / 2_250_000, three / 1500 % 1500, three % 1500].map(|step| step as i32 - 750)
        });
        let mut scales = scales.iter();
        // `width` weights for each of `rows` rows, each row with its scale.
        let mut read = |rows: usize, width: usize| -> Vec<Vec<f32>> {
            (0..rows)
                .map(|_| {
                    let scale = *scales.next().expect("scale");
                    (0..width)
                        .map(|_| digits.next().expect("weight") as f32 * scale)
                        .collect()
                })
                .collect()
        };
        let first = read(U, 9 * PLANES + 6);
        let head = read(HEAD, AREAS * U + NUMBERS + 1);
        let out = read(1, HEAD);
        let turns = read(2, 41);
        let row = |of: &dyn Fn(&[f32]) -> f32| {
            Row(std::array::from_fn(|unit| {
                (of(&first[unit]) * ONE).round() as i16
            }))
        };
        Near {
            kinds: (0..120)
                .map(|kind| {
                    let planes = on(kind);
                    let of = |weights: &[f32], at| planes.iter().map(|p| weights[9 * p + at]).sum();
                    std::array::from_fn(|at| row(&|weights| of(weights, at)))
                })
                .collect(),
            fixed: FIXED
                .map(|plane| std::array::from_fn(|at| row(&|weights| weights[9 * plane + at]))),
            empty: (0..CELLS)
                .map(|cell| {
                    let (u, w) = ((cell / SIZE) as f32, (cell % SIZE) as f32);
                    let (a, b) = ((u + w) / 22.0, (u - w).abs() / 11.0);
                    let places = [
                        1.0,
                        a,
                        a * a * 2.0,
                        (a - 0.5).max(0.0) * 2.0,
                        b,
                        b * b * 2.0,
                    ];
                    row(&|weights| {
                        let last = &weights[9 * PLANES..];
                        last.iter().zip(places).map(|(w, p)| w * p).sum()
                    })
                })
                .collect(),
            head: (0..HEAD)
                .map(|i| {
                    let weights = &head[i][..AREAS * U];
                    let largest = weights.iter().fold(1e-6f32, |most, w| most.max(w.abs()));
                    let step = largest / 1000.0;
                    let of = |area: usize| {
                        std::array::from_fn(|unit: usize| {
                            (weights[area * U + unit] / step).round() as i16
                        })
                    };
                    (std::array::from_fn(of), step * COARSE / (24.0 * ONE))
                })
                .collect(),
            numbers: std::array::from_fn(|k| std::array::from_fn(|i| head[i][AREAS * U + k])),
            base: std::array::from_fn(|i| head[i][AREAS * U + NUMBERS]),
            out: std::array::from_fn(|i| out[0][i]),
            turns: (0..41).map(|t| [turns[0][t], turns[1][t]]).collect(),
        }
    }

    /// The correction, in the unit of the networks' outputs. `numbers` are
    /// those of the wide network ([`super::globals`]).
    pub fn output(
        &self,
        seen: &mut Seen<U>,
        state: &State,
        reaches: [Bits; 2],
        numbers: &[i64; super::GLOBALS],
    ) -> f32 {
        let me = state.to_act();
        let new = planes(state, reaches);
        // Seat 1 sees the map from the other corner.
        let turned = if me == 1 { CELLS - 1 } else { 0 };
        self.output_of(seen, new, turned, state.game_turn() as usize, numbers)
    }

    pub fn output_of(
        &self,
        seen: &mut Seen<U>,
        new: [Bits; PLANES],
        turned: usize,
        turn: usize,
        numbers: &[i64; super::GLOBALS],
    ) -> f32 {
        let valid = new[0];
        if seen.planes[0] != valid {
            *seen = Seen::NONE;
            seen.units = (0..CELLS)
                .map(|cell| self.empty[turned.abs_diff(cell)])
                .collect();
            seen.around = (0..CELLS)
                .map(|cell| {
                    let (y, x) = (cell / SIZE, cell % SIZE);
                    let mut all = [(0, 0); 9];
                    let mut count = 0;
                    for k in 0..9 {
                        // The kernel's cell `k` is where the bit is, from the unit's.
                        let at = if turned == 0 { 8 - k } else { k };
                        let (y, x) = (y + at / 3, x + at % 3);
                        if y == 0 || x == 0 || y > SIZE || x > SIZE {
                            continue;
                        }
                        let to = (y - 1) * SIZE + x - 1;
                        if valid.test(to) {
                            all[count] = (to as u8, k as u8);
                            count += 1;
                        }
                    }
                    (all, count as u8)
                })
                .collect();
            for (plane, rows) in FIXED.iter().zip(&self.fixed) {
                for cell in new[*plane].iter() {
                    let (all, count) = &seen.around[cell];
                    for &(to, k) in &all[..usize::from(*count)] {
                        let units = &mut seen.units[usize::from(to)].0;
                        for (unit, weight) in units.iter_mut().zip(&rows[usize::from(k)].0) {
                            *unit += *weight;
                        }
                    }
                }
            }
        }
        let areas = [new[4], new[5], valid.and_not(new[2] | new[3])];
        let mut touched = Bits::EMPTY;
        for (old, new) in seen.planes.iter().zip(&new) {
            touched = touched | old.and_not(*new) | new.and_not(*old);
        }
        let changed = touched;
        let rows = touched | touched.shift_up() | touched.shift_down();
        let touched = (rows | rows.shift_left() | rows.shift_right()) & valid;
        for (area, sums) in seen.areas.iter().zip(&mut seen.sums) {
            for cell in (*area & touched).iter() {
                let units = coarse(&seen.units[cell]);
                for (sum, unit) in sums.iter_mut().zip(&units) {
                    *sum = sum.wrapping_sub(*unit);
                }
            }
        }
        for cell in changed.iter() {
            let kind = kind(&new, cell);
            let old = std::mem::replace(&mut seen.kinds[cell], kind);
            let (gone, come) = (
                &self.kinds[usize::from(old)],
                &self.kinds[usize::from(kind)],
            );
            if old == kind {
                continue;
            }
            let (all, count) = &seen.around[cell];
            for &(to, k) in &all[..usize::from(*count)] {
                let (gone, come) = (&gone[usize::from(k)].0, &come[usize::from(k)].0);
                let row = &mut seen.units[usize::from(to)].0;
                let units = *row;
                *row =
                    std::array::from_fn(|i| units[i].wrapping_sub(gone[i]).wrapping_add(come[i]));
            }
        }
        for (area, sums) in areas.iter().zip(&mut seen.sums) {
            for cell in (*area & touched).iter() {
                let units = coarse(&seen.units[cell]);
                for (sum, unit) in sums.iter_mut().zip(&units) {
                    *sum = sum.wrapping_add(*unit);
                }
            }
        }
        (seen.planes, seen.areas) = (new, areas);
        let mut units = self.base;
        for (unit, (weights, step)) in units.iter_mut().zip(&self.head) {
            let total = dot(seen.sums.as_flattened(), weights.as_flattened());
            *unit += total as f32 * step;
        }
        let of = |k: usize, low: i64, high: i64, per: f32| numbers[k].clamp(low, high) as f32 / per;
        let numbers = [
            of(0, 0, 120, 40.0),
            of(1, 0, 120, 40.0),
            of(2, -30, 60, 20.0),
            of(3, -30, 60, 20.0),
            of(7, -200, 100, 60.0),
            of(8, -200, 100, 60.0),
            of(9, 0, 80, 30.0),
            of(10, 0, 80, 30.0),
            of(4, 0, 30, 10.0),
            of(5, 0, 1, 1.0),
        ];
        for (number, weights) in numbers.iter().zip(&self.numbers) {
            for (unit, weight) in units.iter_mut().zip(weights) {
                *unit += number * weight;
            }
        }
        let output: f32 = units
            .iter()
            .zip(&self.out)
            .map(|(unit, weight)| unit.max(0.0) * weight)
            .sum();
        let [more, scale] = self.turns[turn.min(40)];
        (output + more) * scale
    }
}

#[cfg(feature = "analysis")]
pub mod gaps;
