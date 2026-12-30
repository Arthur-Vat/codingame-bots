//! One layer that reads each cell with its 8 neighbours, summed over both lands
//! and the free cells, which corrects the mean of the networks (E226): these add
//! up what each cell holds, and hardly see what is next to what. The sums follow
//! from those of a position seen before by the cells that changed.

#[allow(clippy::invisible_characters)]
mod weights;

use cg_pack::BASE;
use ice_and_fire_engine::{Bits, State, CELLS, HQ, SIZE};

use weights::{HEAD, SCALES, UNITS, WEIGHTS};

/// The bitboards it reads.
const PLANES: usize = 20;
/// The numbers.
const NUMBERS: usize = 10;
/// The land of the side to act, the other's, the free cells.
const AREAS: usize = 3;
/// The binary digits of a cell's [`kind`](on).
const DIGITS: usize = 8;
/// What 1 is in a unit's sum.
const ONE: f32 = 256.0;
/// What the areas' sums are divided by for the second layer.
const COARSE: f32 = 8.0;

/// A cell's units.
#[derive(Clone, Copy)]
#[repr(align(64))]
struct Row([i16; UNITS]);

/// The weights, decoded.
pub struct Near {
    /// What a cell of each [`kind`] adds to the 9 around it.
    kinds: Vec<[Row; 9]>,
    /// The same of a cell of the map, a mine spot and either HQ.
    fixed: [[Row; 9]; 4],
    /// The units of each cell of an empty map.
    empty: Vec<Row>,
    /// Each second unit's weights, in steps of its own.
    head: Vec<([[i16; UNITS]; AREAS], f32)>,
    numbers: [[f32; HEAD]; NUMBERS],
    base: [f32; HEAD],
    out: [f32; HEAD],
    /// Added to the output, by turn, then what it is worth in the network's scale.
    turns: Vec<[f32; 2]>,
}

/// The sums of a position seen before.
#[derive(Clone)]
pub struct Seen {
    valid: Bits,
    digits: [Bits; DIGITS],
    kinds: [u8; CELLS],
    units: Vec<Row>,
    /// The map's cells around each, itself too, with their places in the kernel.
    around: Vec<Vec<(u8, u8)>>,
    /// The areas', then that of the cells of none.
    sums: [[i16; UNITS]; AREAS + 1],
}

impl Seen {
    pub const NONE: Seen = Seen {
        valid: Bits::EMPTY,
        digits: [Bits::EMPTY; DIGITS],
        kinds: [0; CELLS],
        units: Vec::new(),
        around: Vec::new(),
        sums: [[0; UNITS]; AREAS + 1],
    };
}

/// The bitboards that do not change in a game: the map, the mine spots and
/// either HQ. The others are, in turn for each side, the land, its active part,
/// the units of each level, the towers, the mines, and what each can take.
const FIXED: [usize; 4] = [0, 1, 18, 19];

/// The bitboards that a cell of this kind is on. A kind is what each side can
/// take, the land and the occupant ([`digits`]).
fn on(kind: usize) -> Vec<usize> {
    let (reach, land, occupant) = (kind / 64, kind / 8 % 8, kind % 8);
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

/// The binary digits of the cells' kinds, lowest first: the occupant (a unit's
/// level, 4 for a tower, 5 for a mine), the land (0 for a free cell, 1 for the
/// side to act's, 2 where it is active, 3 and 4 for the other's), then whether
/// each side can take the cell.
fn digits(state: &State, [rx, ry]: [Bits; 2]) -> [Bits; DIGITS] {
    let x = state.to_act();
    let (ox, oy) = (state.owned(x), state.owned(1 - x));
    let (ax, ay) = (state.active(x), state.active(1 - x));
    let [one, two, three] = [1, 2, 3].map(|level| state.units_of_level(level));
    let (towers, mines) = (state.towers(), state.mines());
    let cut = oy.and_not(ay);
    [
        one | three | mines,
        two | three,
        towers | mines,
        ox.and_not(ax) | cut,
        ax | cut,
        ay,
        rx,
        ry,
    ]
}

/// The place in the sums of the land of a cell of this kind.
const AREA: [u8; 8] = [2, 3, 0, 3, 1, 3, 3, 3];

/// A cell's units as the areas sum them, in steps of [`COARSE`].
#[inline(always)]
fn coarse(units: &Row) -> [i16; UNITS] {
    let mut out = [0; UNITS];
    for (out, unit) in out.iter_mut().zip(&units.0) {
        *out = ((*unit).max(0) + 4) >> 3;
    }
    out
}

/// The sum of the products.
#[inline(always)]
fn dot(a: &[i16; UNITS], b: &[i16; UNITS]) -> i32 {
    a.iter()
        .zip(b)
        .map(|(a, b)| i32::from(*a) * i32::from(*b))
        .sum()
}

impl Near {
    pub fn new() -> Near {
        // Three weights of 1,500 steps in two characters.
        let digits = super::digits(WEIGHTS);
        let mut digits = digits.chunks(2).flat_map(|pair| {
            let three = pair[0] * u64::from(BASE) + pair[1];
            [three / 2_250_000, three / 1500 % 1500, three % 1500].map(|step| step as i32 - 750)
        });
        let mut scales = SCALES.iter();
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
        let first = read(UNITS, 9 * PLANES + 6);
        let head = read(HEAD, AREAS * UNITS + NUMBERS + 1);
        let out = read(1, HEAD);
        let turns = read(2, 41);
        let row = |of: &dyn Fn(&[f32]) -> f32| {
            Row(std::array::from_fn(|unit| {
                (of(&first[unit]) * ONE).round() as i16
            }))
        };
        Near {
            kinds: (0..256)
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
                    let weights = &head[i][..AREAS * UNITS];
                    let largest = weights.iter().fold(1e-6f32, |most, w| most.max(w.abs()));
                    let step = largest / 1000.0;
                    let of = |area: usize| {
                        std::array::from_fn(|unit: usize| {
                            (weights[area * UNITS + unit] / step).round() as i16
                        })
                    };
                    (std::array::from_fn(of), step * COARSE / (24.0 * ONE))
                })
                .collect(),
            numbers: std::array::from_fn(|k| std::array::from_fn(|i| head[i][AREAS * UNITS + k])),
            base: std::array::from_fn(|i| head[i][AREAS * UNITS + NUMBERS]),
            out: std::array::from_fn(|i| out[0][i]),
            turns: (0..41).map(|t| [turns[0][t], turns[1][t]]).collect(),
        }
    }

    /// The correction, in the unit of the networks' outputs. `numbers` are
    /// those of the wide network ([`super::globals`]).
    pub fn output(
        &self,
        seen: &mut Seen,
        state: &State,
        reaches: [Bits; 2],
        numbers: &[i64; super::GLOBALS],
    ) -> f32 {
        let me = state.to_act();
        let map = state.map();
        let valid = map.valid;
        // Seat 1 sees the map from the other corner.
        let turned = if me == 1 { CELLS - 1 } else { 0 };
        if seen.valid != valid {
            *seen = Seen::NONE;
            seen.valid = valid;
            seen.units = (0..CELLS)
                .map(|cell| self.empty[turned.abs_diff(cell)])
                .collect();
            seen.around = (0..CELLS)
                .map(|cell| {
                    let (y, x) = (cell / SIZE, cell % SIZE);
                    (0..9)
                        .filter_map(|k| {
                            // The kernel's cell `k` is where the bit is, from the unit's.
                            let at = if turned == 0 { 8 - k } else { k };
                            let (y, x) = (y + at / 3, x + at % 3);
                            if y == 0 || x == 0 || y > SIZE || x > SIZE {
                                return None;
                            }
                            let to = (y - 1) * SIZE + x - 1;
                            valid.test(to).then_some((to as u8, k as u8))
                        })
                        .collect()
                })
                .collect();
            let fixed = [valid, map.spots, Bits::cell(HQ[me]), Bits::cell(HQ[1 - me])];
            for (cells, rows) in fixed.iter().zip(&self.fixed) {
                for cell in cells.iter() {
                    for &(to, k) in &seen.around[cell] {
                        let units = &mut seen.units[usize::from(to)].0;
                        for (unit, weight) in units.iter_mut().zip(&rows[usize::from(k)].0) {
                            *unit += *weight;
                        }
                    }
                }
            }
            // Every cell is free at first.
            for cell in valid.iter() {
                let units = coarse(&seen.units[cell]);
                for (sum, unit) in seen.sums[2].iter_mut().zip(&units) {
                    *sum += *unit;
                }
            }
        }
        let new = digits(state, reaches);
        let old = std::mem::replace(&mut seen.digits, new);
        let changed = (old.iter().zip(&new)).fold(Bits::EMPTY, |all, (old, new)| {
            all | old.and_not(*new) | new.and_not(*old)
        });
        let rows = changed | changed.shift_up() | changed.shift_down();
        let touched = (rows | rows.shift_left() | rows.shift_right()) & valid;
        let mut sums = seen.sums;
        for cell in touched.iter() {
            let units = coarse(&seen.units[cell]);
            let area = AREA[usize::from(seen.kinds[cell]) / 8 % 8];
            for (sum, unit) in sums[usize::from(area)].iter_mut().zip(&units) {
                *sum = sum.wrapping_sub(*unit);
            }
        }
        for cell in changed.iter() {
            let kind = (new.iter().enumerate()).fold(0, |kind, (digit, cells)| {
                kind | usize::from(cells.test(cell)) << digit
            });
            let old = std::mem::replace(&mut seen.kinds[cell], kind as u8);
            let (gone, come) = (&self.kinds[usize::from(old)], &self.kinds[kind]);
            for &(to, k) in &seen.around[cell] {
                let (gone, come) = (&gone[usize::from(k)].0, &come[usize::from(k)].0);
                let row = &mut seen.units[usize::from(to)].0;
                let mut units = *row;
                for ((unit, gone), come) in units.iter_mut().zip(gone).zip(come) {
                    *unit = unit.wrapping_sub(*gone).wrapping_add(*come);
                }
                *row = units;
            }
        }
        for cell in touched.iter() {
            let units = coarse(&seen.units[cell]);
            let area = AREA[usize::from(seen.kinds[cell]) / 8 % 8];
            for (sum, unit) in sums[usize::from(area)].iter_mut().zip(&units) {
                *sum = sum.wrapping_add(*unit);
            }
        }
        seen.sums = sums;
        let mut units = self.base;
        for (unit, (weights, step)) in units.iter_mut().zip(&self.head) {
            let mut total = 0i32;
            for (sums, weights) in seen.sums.iter().zip(weights) {
                total += dot(sums, weights);
            }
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
        let [more, scale] = self.turns[(state.game_turn() as usize).min(40)];
        (output + more) * scale
    }
}

#[cfg(test)]
mod tests;
