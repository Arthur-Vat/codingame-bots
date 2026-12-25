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

use cg_pack::{in_alphabet, BASE};

use crate::inputs::{GLOBALS, PLANES};
use crate::net::{forward, with_units, Kind, Shape, Weights, BIASES, CELLS, DENSE, PAIRS, RANKS};
use crate::record::Record;

/// Writes numbers for the bot's `Reader`, whose models these are: a binary range
/// coder, whose odds follow the bits seen.
pub struct Writer {
    /// The low end of the range, a number in base [`BASE`].
    digits: Vec<u64>,
    range: u64,
    odds: Vec<(i32, i32)>,
}

impl Default for Writer {
    fn default() -> Writer {
        let mut odds = vec![(1 << 15, 0); 1280];
        odds[1024].1 = 1 << 20;
        Writer {
            digits: Vec::new(),
            range: 1,
            odds,
        }
    }
}

impl Writer {
    fn bit(&mut self, model: usize, bit: bool) {
        while self.range < 1 << 32 {
            self.range *= u64::from(BASE);
            self.digits.push(0);
        }
        let (odds, seen) = &mut self.odds[model];
        let bound = (self.range >> 16) * *odds as u64;
        if bit {
            self.range = bound;
        } else {
            self.range -= bound;
            let mut carry = bound;
            for digit in self.digits.iter_mut().rev() {
                carry += *digit;
                *digit = carry % u64::from(BASE);
                carry /= u64::from(BASE);
                if carry == 0 {
                    break;
                }
            }
        }
        *odds += ((i32::from(bit) << 16) - *odds) / (*seen + 2);
        *odds = (*odds).clamp(32, 65_504);
        *seen += i32::from(*seen < 160);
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

    /// The characters of the numbers written.
    pub fn finish(self) -> String {
        let alphabet = (0..0x10000).filter(|&c| in_alphabet(c));
        let alphabet: Vec<char> = alphabet.filter_map(char::from_u32).collect();
        self.digits.iter().map(|&i| alphabet[i as usize]).collect()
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

/// `records` as the network's first layer sees them: from the side to act,
/// then, if it looks at both, from the other.
fn seen(net: &Weights, records: &[Record]) -> Vec<Vec<Record>> {
    let mut all = vec![records.to_vec()];
    if net.kind.both {
        all.push(records.iter().map(Record::exchanged).collect());
    }
    all
}

fn sizes(net: &Weights, records: &[Record]) -> Sizes {
    let pairs = net.units / 2;
    let mut sums = vec![0f64; PLANES * RANKS];
    let mut dense = vec![0f64; pairs + GLOBALS];
    let mut largest = vec![0f32; pairs];
    let records = seen(net, records).concat();
    for record in &records {
        with_units!(net.units, H => {
            let pass = forward::<H>(&net.values, net.kind, record);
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

/// The number that is always 1 ([`crate::inputs::numbers`]).
const ONE: usize = 6;

/// Keeps `count` pairs of units of `net`, those whose values tell the most of
/// the output on `records`; gives them in order. The others, which stay at 0 or
/// at 1 nearly everywhere when a third or fewer are left out, are replaced by
/// their means, from each side, which join the weights of the number that is
/// always 1.
fn prune(net: &mut Weights, records: &[Record], count: usize) -> Vec<usize> {
    let pairs = net.units / 2;
    let shape = Shape::of(pairs, net.kind);
    // From each side, where the second layer's weights start, and the sums of
    // the units' values and of their squares.
    let mut views = Vec::new();
    for (records, dense) in seen(net, records).iter().zip([shape.dense, shape.theirs]) {
        let mut sums = vec![[0f64; 2]; pairs];
        for record in records {
            with_units!(net.units, H => {
                let pass = forward::<H>(&net.values, net.kind, record);
                for side in 0..2 {
                    for (sum, x) in sums.iter_mut().zip(pass.inputs(side)) {
                        let x = f64::from(x);
                        *sum = [sum[0] + x, sum[1] + x * x];
                    }
                }
            });
        }
        views.push((dense, sums));
    }
    let count_seen = 2.0 * records.len().max(1) as f64;
    let row = |dense: usize, k: usize| dense + k * DENSE..dense + (k + 1) * DENSE;
    let told = |k: usize| -> f64 {
        let of_view = |(dense, sums): &(usize, Vec<[f64; 2]>)| {
            let [mean, square] = sums[k].map(|sum| sum / count_seen);
            let weights: f32 = net.values[row(*dense, k)].iter().map(|x| x * x).sum();
            (square - mean * mean) * f64::from(weights)
        };
        views.iter().map(of_view).sum()
    };
    let mut order: Vec<(f64, usize)> = (0..pairs).map(|k| (told(k), k)).collect();
    order.sort_by(|a, b| b.0.total_cmp(&a.0));
    let left_out = order.split_off(count.min(pairs));
    for (_, k) in left_out {
        for (dense, sums) in &views {
            let mean = (sums[k][0] / count_seen) as f32;
            for (i, at) in row(*dense, k).enumerate() {
                net.values[shape.given + ONE * PAIRS + i % PAIRS] += mean * net.values[at];
                net.values[at] = 0.0;
            }
        }
        for at in (shape.planes..shape.cells).skip(k).step_by(pairs) {
            net.values[at] = 0.0;
        }
    }
    let mut kept: Vec<usize> = order.into_iter().map(|(_, k)| k).collect();
    kept.sort_unstable();
    kept
}

/// Writes rows of `width` weights, of which only the columns `kept` are not 0.
fn columns(
    rows: &mut [f32],
    width: usize,
    kept: &[usize],
    digits: &[u8],
    out: &mut Writer,
) -> Result<(), String> {
    let mut some: Vec<f32> = rows
        .chunks_exact(width)
        .flat_map(|row| kept.iter().map(|&k| row[k]))
        .collect();
    part(&mut some, kept.len(), digits, out)?;
    for (row, some) in rows
        .chunks_exact_mut(width)
        .zip(some.chunks_exact(kept.len()))
    {
        for (&k, x) in kept.iter().zip(some) {
            row[k] = *x;
        }
    }
    Ok(())
}

/// Writes `net` for the bot, and returns the network that it will read. `step`
/// is the blur wanted of each row (0.0025 in E222); `count` pairs of units are kept; `records` are some
/// positions to measure what the rows multiply.
pub fn write(
    net: &Weights,
    step: f32,
    count: usize,
    records: &[Record],
    out: &mut Writer,
) -> Result<Weights, String> {
    if net.kind.squared {
        return Err("the bot does not square its units".to_string());
    }
    let pairs = net.units / 2;
    let shape = Shape::of(pairs, net.kind);
    let mut net = net.clone();
    let kept = prune(&mut net, records, count);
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
            weight[i % RANKS] += *x * *x / (PLANES * kept.len()) as f32;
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
    let halvings: Vec<i32> = kept
        .iter()
        .map(|&k| (sizes.largest[k] / 40.0).max(1.0).log2().ceil() as i32)
        .collect();
    out.rows(&[0], &halvings, kept.len());
    let values = &mut net.values;
    let planes = shape.planes..shape.numbers;
    columns(&mut values[planes], pairs, &kept, &of(&sizes.sums), out)?;
    part(&mut cells, CELLS, &ranks, out)?;
    // The rows of the pairs kept, seen from each side.
    let starts: &[usize] = if net.kind.both {
        &[shape.dense, shape.theirs]
    } else {
        &[shape.dense]
    };
    let rows: Vec<(usize, usize)> = starts
        .iter()
        .flat_map(|dense| kept.iter().map(move |&k| (dense + k * DENSE, k)))
        .collect();
    let mut dense: Vec<f32> = rows
        .iter()
        .flat_map(|&(at, _)| values[at..][..DENSE].to_vec())
        .collect();
    let sizes_kept: Vec<f32> = rows.iter().map(|&(_, k)| sizes.dense[k]).collect();
    part(&mut dense, DENSE, &of(&sizes_kept), out)?;
    for (&(at, _), row) in rows.iter().zip(dense.chunks_exact(DENSE)) {
        values[at..][..DENSE].copy_from_slice(row);
    }
    let given = &mut values[shape.given..shape.out];
    part(given, PAIRS, &of(&sizes.numbers), out)?;
    let numbers = &mut values[shape.numbers..shape.base];
    columns(numbers, pairs, &kept, &of(&sizes.numbers), out)?;
    let base = &mut values[shape.base..shape.cells];
    columns(base, pairs, &kept, &[FINE], out)?;
    part(&mut values[shape.out..shape.bias], PAIRS, &[FINE], out)?;
    let bias = &mut values[shape.bias..shape.decided];
    part(bias, BIASES, &[FINE], out)?;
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

/// The module `weights.rs` of the bot for the characters of its networks,
/// which come from `source`.
pub fn module(text: &str, source: &str) -> String {
    let source = source.replace(char::is_control, " ");
    format!(
        "// Written by ice-and-fire-trainer from {source}: {} characters.\n\
         // The bot's `Reader` reads them; do not edit.\n\
         pub const WEIGHTS: &str = \"{text}\";\n",
        text.chars().count(),
    )
}

#[cfg(test)]
mod tests;
