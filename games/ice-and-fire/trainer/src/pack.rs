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
use crate::net::{forward, with_units, Shape, Weights, BIASES, CELLS, DENSE, MIXED, PAIRS, RANKS};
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
    /// By bitboard and rank, then by board of the network's own.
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
    let shape = Shape::of(pairs, net.kind);
    let mut sums = vec![0f64; (PLANES + MIXED) * RANKS];
    let mut dense = vec![0f64; pairs + GLOBALS];
    let mut largest = vec![0f32; pairs];
    let records = seen(net, records).concat();
    for record in &records {
        with_units!(net.units, H => {
            let pass = forward::<H>(&net.values, net.kind, record);
            for side in 0..2 {
                let mut units = vec![0f32; pairs];
                let own = net.values[shape.own..shape.len].chunks_exact(pairs);
                let all = pass.sums(side).zip(net.values.chunks_exact(pairs));
                for (x, row) in all.chain(pass.own_sums(side).zip(own)) {
                    for (unit, weight) in units.iter_mut().zip(row) {
                        *unit += x * weight;
                    }
                }
                for (largest, unit) in largest.iter_mut().zip(units) {
                    *largest = largest.max(unit.abs());
                }
                let all = pass.sums(side).chain(pass.own_sums(side));
                for (sum, x) in sums.iter_mut().zip(all) {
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

/// What is added to the squares of the second layer's inputs, summed over the
/// positions: those that never change, or that follow from others, do not stop
/// [`inverse`], and on few positions the weights refitted stay small, since the
/// bot rounds them all alike.
const RIDGE: f64 = 0.1;

/// The inverse of a symmetric matrix of `n` rows whose pivots are above 0.
fn inverse(mut a: Vec<f64>, n: usize) -> Vec<f64> {
    for k in 0..n {
        let pivot = 1.0 / a[k * n + k];
        a[k * n + k] = 1.0;
        a[k * n..][..n].iter_mut().for_each(|x| *x *= pivot);
        let of_pivot = a[k * n..][..n].to_vec();
        for (i, row) in a.chunks_exact_mut(n).enumerate() {
            let by = row[k];
            if i != k && by != 0.0 {
                row[k] = 0.0;
                for (x, y) in row.iter_mut().zip(&of_pivot) {
                    *x -= by * y;
                }
            }
        }
    }
    a
}

/// Keeps `count` pairs of units of `net` and gives them in order. The pairs are
/// left out one at a time, each time the one without which the second layer's
/// sums, as far as they count in the output, change the least on `records`
/// once the weights of the others make up for it: by least squares, so that
/// units that say the same are not both kept (E224).
fn prune(net: &mut Weights, records: &[Record], count: usize) -> Vec<usize> {
    let pairs = net.units / 2;
    let mut kept: Vec<usize> = (0..pairs).collect();
    if count >= pairs {
        return kept;
    }
    let shape = Shape::of(pairs, net.kind);
    // The second layer reads, from each side that sees the position, the units
    // then their twins, then the numbers.
    let views = seen(net, records);
    let starts = &[shape.dense, shape.theirs][..views.len()];
    let groups = 2 * views.len();
    let n = groups * pairs + GLOBALS;
    let mut inputs = vec![0f32; 2 * records.len() * n];
    for (view, records) in views.iter().enumerate() {
        for (record, rows) in records.iter().zip(inputs.chunks_exact_mut(2 * n)) {
            with_units!(net.units, H => {
                let pass = forward::<H>(&net.values, net.kind, record);
                for (side, row) in rows.chunks_exact_mut(n).enumerate() {
                    for (twins, side) in [side, 1 - side].into_iter().enumerate() {
                        let from = (2 * view + twins) * pairs;
                        for (x, unit) in row[from..][..pairs].iter_mut().zip(pass.inputs(side)) {
                            *x = unit;
                        }
                    }
                    if view == 0 {
                        for (x, number) in row[groups * pairs..]
                            .iter_mut()
                            .zip(pass.inputs(side).skip(pairs))
                        {
                            *x = number;
                        }
                    }
                }
            });
        }
    }
    // Where the weights of an input start, a row of `PAIRS`.
    let place = |input: usize| match (input / pairs, input % pairs) {
        (group, k) if group < groups => starts[group / 2] + k * DENSE + group % 2 * PAIRS,
        _ => shape.given + (input - groups * pairs) * PAIRS,
    };
    let mut weights: Vec<[f64; PAIRS]> = (0..n)
        .map(|input| std::array::from_fn(|i| f64::from(net.values[place(input) + i])))
        .collect();
    // The mean products of the inputs, and how often each sum is above 0.
    let mut products = vec![0f64; n * n];
    let mut counts = [0f64; PAIRS];
    let all = 2.0 * records.len().max(1) as f64;
    for row in inputs.chunks_exact(n) {
        let mut sums = [0f64; PAIRS];
        for ((&x, weights), products) in row.iter().zip(&weights).zip(products.chunks_exact_mut(n))
        {
            if x == 0.0 {
                continue;
            }
            let x = f64::from(x);
            for (sum, weight) in sums.iter_mut().zip(weights) {
                *sum += x * weight;
            }
            for (sum, &y) in products.iter_mut().zip(row) {
                *sum += x * f64::from(y) / all;
            }
        }
        for (count, sum) in counts.iter_mut().zip(sums) {
            *count += f64::from(u8::from(sum > 0.0)) / all;
        }
    }
    // The numbers' weights, among them that of the number that is always 1, are
    // free: a unit that never changes leaves nothing behind.
    let ridge = RIDGE / all;
    for i in 0..n {
        products[i * n + i] += if i < groups * pairs { ridge } else { 1e-9 };
    }
    let worth: [f64; PAIRS] = std::array::from_fn(|i| {
        let out = f64::from(net.values[shape.out + i]);
        out * out * counts[i]
    });
    let mut inverse = inverse(products, n);
    while kept.len() > count {
        // For the inputs of a pair, the inverse of their part of the inverse.
        let part = |k: usize| -> (Vec<usize>, Vec<f64>) {
            let own: Vec<usize> = (0..groups).map(|group| group * pairs + k).collect();
            let of = |&i: &usize| own.iter().map(move |&j| (i, j));
            let part = own.iter().flat_map(of).map(|(i, j)| inverse[i * n + j]);
            let part = self::inverse(part.collect(), groups);
            (own, part)
        };
        let loss = |k: usize| -> f64 {
            let (own, part) = part(k);
            let mut loss = 0.0;
            for (i, row) in own.iter().zip(part.chunks_exact(groups)) {
                for (j, by) in own.iter().zip(row) {
                    // What leaving the pair out costs, not what the ridge does.
                    let by = if i == j { by - ridge } else { *by };
                    for (worth, (x, y)) in worth.iter().zip(weights[*i].iter().zip(weights[*j])) {
                        loss += worth * by * x * y;
                    }
                }
            }
            loss
        };
        let losses = kept.iter().map(|&k| loss(k));
        let least = losses.enumerate().min_by(|a, b| a.1.total_cmp(&b.1));
        let k = kept.remove(least.map_or(0, |(at, _)| at));
        let (own, part) = part(k);
        // Without these inputs: their weights go to the others, and the inverse is
        // that of the products of those left.
        let rows: Vec<Vec<f64>> = own
            .iter()
            .map(|&i| inverse[i * n..][..n].to_vec())
            .collect();
        let gone: Vec<[f64; PAIRS]> = own.iter().map(|&i| weights[i]).collect();
        for (at, row) in inverse.chunks_exact_mut(n).enumerate() {
            for (j, by) in part.chunks_exact(groups).enumerate() {
                let by: f64 = by.iter().zip(&rows).map(|(by, row)| by * row[at]).sum();
                for (weight, gone) in weights[at].iter_mut().zip(gone[j]) {
                    *weight -= by * gone;
                }
                for (x, y) in row.iter_mut().zip(&rows[j]) {
                    *x -= by * y;
                }
            }
        }
        for &i in &own {
            weights[i] = [0.0; PAIRS];
        }
        let of_cells = shape.planes..shape.cells;
        for rows in [of_cells, shape.own..shape.len] {
            for at in rows.skip(k).step_by(pairs) {
                net.values[at] = 0.0;
            }
        }
    }
    for (input, weights) in weights.iter().enumerate() {
        for (value, weight) in net.values[place(input)..].iter_mut().zip(weights) {
            *value = *weight as f32;
        }
    }
    kept
}

/// Takes away the pairs of the second layer that count for next to nothing in
/// the output, which the bot leaves out, and puts their mean on `records` in
/// the bias: the network written is then the one that plays.
fn drop_weak(net: &mut Weights, records: &[Record]) {
    let shape = Shape::of(net.units / 2, net.kind);
    let records: Vec<&Record> = records.iter().filter(|record| !record.decided()).collect();
    let mean = |net: &Weights| {
        let sum: f64 = records
            .iter()
            .map(|&record| f64::from(net.output(record)))
            .sum();
        sum / records.len().max(1) as f64
    };
    let before = mean(net);
    let out = &mut net.values[shape.out..shape.bias];
    let largest = out.iter().fold(0f32, |most, x| most.max(x.abs()));
    for x in out.iter_mut().filter(|x| x.abs() < WEAK * largest) {
        *x = 0.0;
    }
    let lost = (before - mean(net)) as f32;
    for bias in &mut net.values[shape.bias..shape.decided] {
        *bias += lost;
    }
}

/// How small a weight of the output is, beside the largest, to count for
/// nothing: those of E223 to E225 are below 1% of it, or above 15%.
const WEAK: f32 = 0.02;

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
    drop_weak(&mut net, records);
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
    if net.kind.mixed {
        even_boards(&mut net.values, &shape, &scale, kept.len());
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
    let (of_planes, of_own) = sizes.sums.split_at(PLANES * RANKS);
    columns(&mut values[planes], pairs, &kept, &of(of_planes), out)?;
    if net.kind.mixed {
        let own = &mut values[shape.own..shape.len];
        columns(own, pairs, &kept, &of(of_own), out)?;
        // What a weight of a board is multiplied by, then that of the bias, which every
        // cell has.
        let rows = of_planes.as_chunks::<RANKS>().0.iter();
        let mut mix: Vec<f32> = rows
            .map(|row| OWN * row.iter().map(|x| x * x).sum::<f32>().sqrt())
            .collect();
        mix.push(mix.iter().fold(0.0, |most, x| most.max(*x)));
        part(&mut values[shape.mix..shape.own], MIXED, &of(&mix), out)?;
    }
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

/// The root mean square of the first layer's factors of each of the network's own
/// boards, once written.
const OWN: f32 = 0.1;

/// Moves the ranks' shares of a cell's weight to the factors of the network's own
/// boards, then makes these of the same size for all boards, what a cell counts for in
/// each taking the rest.
fn even_boards(values: &mut [f32], shape: &Shape, scale: &[f32; RANKS], kept: usize) {
    let width = (shape.len - shape.own) / (MIXED * RANKS);
    let (mix, own) = values[shape.mix..shape.len].split_at_mut(shape.own - shape.mix);
    for (own, rows) in own.chunks_exact_mut(RANKS * width).enumerate() {
        for (row, scale) in rows.chunks_exact_mut(width).zip(scale) {
            row.iter_mut().for_each(|x| *x *= scale);
        }
        let sum: f32 = rows.iter().map(|x| x * x).sum();
        let size = (sum / (RANKS * kept) as f32).sqrt().max(1e-6) / OWN;
        rows.iter_mut().for_each(|x| *x /= size);
        mix[own..]
            .iter_mut()
            .step_by(MIXED)
            .for_each(|x| *x *= size);
    }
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
