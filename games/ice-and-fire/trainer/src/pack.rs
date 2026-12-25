//! Rounds networks and packs them as the bot's module `net/weights.rs`.
//!
//! Each network's parts follow one another as the bot's `Net::new` reads
//! them: how often the steps of each unit's sum are halved, the first layer's factors by bitboard and rank, the cells' factors by
//! rank, the second layer's for the units then for the numbers, the first
//! layer's weights of the numbers, its bias, the output's weights and its bias.
//! Twins share their rows. A part is the number of binary digits kept after
//! the point in each row, then the rows' values ([`Writer`]).
//!
//! A row keeps more digits when what it multiplies is large, so that all rows
//! blur the output alike.

use crate::inputs::{GLOBALS, PLANES};
use crate::net::{forward, with_units, Shape, Weights, BIASES, CELLS, DENSE, PAIRS, RANKS};
use crate::record::Record;

/// Writes numbers for the bot's `Reader`, whose models these are: a binary range
/// coder, whose odds follow the bits seen.
pub struct Writer {
    /// The coder of LZMA: `low` carries into the bytes chosen but not written,
    /// `cache` and the `pending` bytes 255 after it.
    low: u64,
    range: u32,
    cache: u8,
    pending: u64,
    out: Vec<u8>,
    odds: Vec<(i32, i32)>,
}

impl Default for Writer {
    fn default() -> Writer {
        let mut odds = vec![(1 << 15, 0); 1280];
        odds[1024].1 = 1 << 20;
        Writer {
            low: 0,
            range: u32::MAX,
            cache: 0,
            pending: 1,
            out: Vec::new(),
            odds,
        }
    }
}

impl Writer {
    fn shift(&mut self) {
        if (self.low as u32) < 0xFF00_0000 || self.low >> 32 != 0 {
            let carry = (self.low >> 32) as u8;
            let mut byte = self.cache;
            while self.pending > 0 {
                self.out.push(byte.wrapping_add(carry));
                byte = 0xFF;
                self.pending -= 1;
            }
            self.cache = (self.low >> 24) as u8;
        }
        self.pending += 1;
        self.low = (self.low & 0x00FF_FFFF) << 8;
    }

    fn bit(&mut self, model: usize, bit: bool) {
        let (odds, seen) = &mut self.odds[model];
        let bound = (self.range >> 16) * *odds as u32;
        if bit {
            self.range = bound;
        } else {
            self.low += u64::from(bound);
            self.range -= bound;
        }
        *odds += ((i32::from(bit) << 16) - *odds) / (*seen + 2);
        *odds = (*odds).clamp(32, 65_504);
        *seen += i32::from(*seen < 160);
        while self.range < 1 << 24 {
            self.range <<= 8;
            self.shift();
        }
    }

    fn number(&mut self, context: usize, number: i32) {
        let size = number.unsigned_abs() as usize;
        let digits = (usize::BITS - size.leading_zeros()) as usize;
        for i in 0..15.min(digits + 1) {
            self.bit(16 * context + i, i < digits);
        }
        for i in 1..digits {
            let before = size >> (digits - i);
            let model = if i < 3 {
                1024 + 16 * digits + before
            } else {
                1024
            };
            self.bit(model, size >> (digits - 1 - i) & 1 == 1);
        }
        if digits > 0 {
            self.bit(1024, number < 0);
        }
    }

    /// Rows of `width` numbers after their exponents, as the bot's
    /// `Reader::rows` reads them.
    fn rows(&mut self, exponents: &[u8], numbers: &[i32], width: usize) {
        for &exponent in exponents {
            self.number(63, i32::from(exponent));
        }
        let mut sizes = vec![1f32; width];
        let mut mean = 8f32;
        for row in numbers.chunks_exact(width) {
            let (mut sum, mut of) = (4.0 * mean, 4.0);
            for (size, &number) in sizes.iter_mut().zip(row) {
                let context = (sum / of * *size + 0.1).to_bits() >> 22;
                self.number(context as usize - 247, number);
                let seen = number.abs() as f32;
                sum += seen;
                of += *size;
                *size = (0.9 * *size + 0.1 * seen * of / sum.max(0.1)).clamp(0.05, 20.0);
            }
            mean = sum / of;
        }
    }

    /// The bytes written, without the first, always 0.
    pub fn finish(mut self) -> Vec<u8> {
        for _ in 0..5 {
            self.shift();
        }
        self.out.split_off(1)
    }
}

/// The digits of the parts of one row.
const FINE: u8 = 9;

/// What the rows of each part multiply, on some positions: root mean squares
/// over both twins.
struct Sizes {
    sums: Vec<f32>,
    dense: Vec<f32>,
    numbers: Vec<f32>,
    /// The largest sum of each unit over the bitboards, not a mean.
    largest: Vec<f32>,
}

fn sizes(net: &Weights, records: &[Record]) -> Sizes {
    let pairs = net.units / 2;
    let mut sums = vec![0f64; PLANES * RANKS];
    let mut dense = vec![0f64; pairs + GLOBALS];
    let mut largest = vec![0f32; pairs];
    for record in records {
        with_units!(net.units, H => {
            let pass = forward::<H>(&net.values, record);
            for side in 0..2 {
                let mut units = vec![0f32; pairs];
                for (x, row) in pass.sums(side).zip(net.values.chunks_exact(pairs)) {
                    for (unit, weight) in units.iter_mut().zip(row) {
                        *unit += x * weight;
                    }
                }
                for (largest, unit) in largest.iter_mut().zip(units) {
                    *largest = largest.max(unit.abs());
                }
                for (sum, x) in sums.iter_mut().zip(pass.sums(side)) {
                    *sum += f64::from(x).powi(2) / 2.0;
                }
                for (sum, x) in dense.iter_mut().zip(pass.inputs(side)) {
                    *sum += f64::from(x).powi(2) / 2.0;
                }
            }
        });
    }
    let root = |sums: Vec<f64>| -> Vec<f32> {
        let count = records.len().max(1) as f64;
        sums.iter()
            .map(|sum| (sum / count).sqrt() as f32 + 1e-3)
            .collect()
    };
    let dense = root(dense);
    Sizes {
        sums: root(sums),
        numbers: dense[pairs..].to_vec(),
        dense,
        largest,
    }
}

/// The bytes of a part of rows of `width`, rounded in place: `digits` gives
/// each row's.
fn part(rows: &mut [f32], width: usize, digits: &[u8], out: &mut Writer) -> Result<(), String> {
    let mut numbers = Vec::with_capacity(rows.len());
    for (row, &digits) in rows.chunks_exact_mut(width).zip(digits) {
        let one = f32::from(2u16).powi(i32::from(digits));
        for value in row {
            let steps = (*value * one).round();
            if steps.abs() > 32_767.0 || !steps.is_finite() {
                return Err(format!("{value} does not fit with {digits} digits"));
            }
            *value = steps / one;
            numbers.push(steps as i32);
        }
    }
    out.rows(digits, &numbers, width);
    Ok(())
}

/// The digits that leave steps of about `step` once multiplied by `size`.
fn digits(size: f32, step: f32) -> u8 {
    (size / step).log2().round().clamp(0.0, 20.0) as u8
}

/// Writes `net` for the bot, and returns the network that it will read. `step`
/// is the blur wanted of each row (0.0025 in E222); `records` are some
/// positions to measure what the rows multiply.
pub fn write(
    net: &Weights,
    step: f32,
    records: &[Record],
    out: &mut Writer,
) -> Result<Weights, String> {
    let pairs = net.units / 2;
    let shape = Shape::new(pairs);
    let mut net = net.clone();
    // Each rank's share of a cell's weight moves to the bitboards' factors, so
    // that the cells' are of the same size in all.
    let mut scale = [0f32; RANKS];
    for row in net.values[shape.cells..shape.dense].as_chunks::<RANKS>().0 {
        for (sum, x) in scale.iter_mut().zip(row) {
            *sum += x * x / CELLS as f32;
        }
    }
    let scale = scale.map(|sum| sum.sqrt().max(1e-6));
    for row in net.values[shape.cells..shape.dense]
        .as_chunks_mut::<RANKS>()
        .0
    {
        for (x, scale) in row.iter_mut().zip(scale) {
            *x /= scale;
        }
    }
    let mut weight = [0f32; RANKS];
    let factors = &mut net.values[shape.planes..shape.numbers];
    for (i, row) in factors.chunks_exact_mut(pairs).enumerate() {
        for x in row {
            *x *= scale[i % RANKS];
            weight[i % RANKS] += *x * *x / (PLANES * pairs) as f32;
        }
    }
    let sizes = sizes(&net, records);
    let mut cells = vec![0.0; CELLS * RANKS];
    for (i, x) in net.values[shape.cells..shape.dense].iter().enumerate() {
        cells[i % RANKS * CELLS + i / RANKS] = *x;
    }
    let of = |sizes: &[f32]| -> Vec<u8> { sizes.iter().map(|&size| digits(size, step)).collect() };
    let ranks = weight.map(|sum| digits((8.0 * sum).sqrt(), step));
    // A sum of 16 bits holds 128 at 256 steps for 1, the bot's scale: a unit that
    // could go past a third of it gets half the steps, or fewer.
    let halvings: Vec<i32> = sizes
        .largest
        .iter()
        .map(|largest| (largest / 40.0).max(1.0).log2().ceil() as i32)
        .collect();
    out.rows(&[0], &halvings, pairs);
    let values = &mut net.values;
    part(
        &mut values[shape.planes..shape.numbers],
        pairs,
        &of(&sizes.sums),
        out,
    )?;
    part(&mut cells, CELLS, &ranks, out)?;
    part(
        &mut values[shape.dense..shape.given],
        DENSE,
        &of(&sizes.dense[..pairs]),
        out,
    )?;
    part(
        &mut values[shape.given..shape.out],
        PAIRS,
        &of(&sizes.numbers),
        out,
    )?;
    part(
        &mut values[shape.numbers..shape.base],
        pairs,
        &of(&sizes.numbers),
        out,
    )?;
    part(&mut values[shape.base..shape.cells], pairs, &[FINE], out)?;
    part(&mut values[shape.out..shape.bias], PAIRS, &[FINE], out)?;
    part(&mut values[shape.bias..shape.decided], BIASES, &[FINE], out)?;
    for (i, x) in net.values[shape.cells..shape.dense].iter_mut().enumerate() {
        *x = cells[i % RANKS * CELLS + i / RANKS];
    }
    Ok(net)
}

/// The root mean square of what the rounding changed of the outputs, in points.
pub fn blur(net: &Weights, rounded: &Weights, records: &[Record]) -> f32 {
    let sum: f32 = records
        .iter()
        .map(|record| (net.output(record) - rounded.output(record)).powi(2))
        .sum();
    (sum / records.len().max(1) as f32).sqrt() * 80.0
}

/// The module `weights.rs` of the bot for the bytes of its networks.
pub fn module(bytes: &[u8], source: &str) -> Result<String, String> {
    cg_packer::rust_module(bytes, "WEIGHTS", source)
}

#[cfg(test)]
mod tests;
