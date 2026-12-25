//! Rounds networks and packs them as the bot's module `net/weights.rs`.
//!
//! Each network's parts follow one another as the bot's `Net::new` reads
//! them: the first layer's factors by bitboard and rank, the cells' factors by
//! rank, the second layer's for the units then for the numbers, the first
//! layer's weights of the numbers, its bias, the output's weights and its bias.
//! Twins share their rows. A part is one byte a row, the number of
//! binary digits kept after the point, then the rows' values: one byte, or
//! 128 and two bytes for those out of -127..=127.
//!
//! A row keeps more digits when what it multiplies is large, so that all rows
//! blur the output alike.

use crate::inputs::{GLOBALS, PLANES};
use crate::net::{forward, with_units, Shape, Weights, BIASES, CELLS, DENSE, PAIRS, RANKS};
use crate::record::Record;

/// The digits of the parts of one row.
const FINE: u8 = 9;

/// What the rows of each part multiply, on some positions: root mean squares
/// over both twins.
struct Sizes {
    sums: Vec<f32>,
    dense: Vec<f32>,
    numbers: Vec<f32>,
}

fn sizes(net: &Weights, records: &[Record]) -> Sizes {
    let pairs = net.units / 2;
    let mut sums = vec![0f64; PLANES * RANKS];
    let mut dense = vec![0f64; pairs + GLOBALS];
    for record in records {
        with_units!(net.units, H => {
            let pass = forward::<H>(&net.values, record);
            for side in 0..2 {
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
    }
}

/// The bytes of a part of rows of `width`, rounded in place: `digits` gives
/// each row's.
fn part(rows: &mut [f32], width: usize, digits: &[u8], out: &mut Vec<u8>) -> Result<(), String> {
    out.extend(digits);
    for (row, &digits) in rows.chunks_exact_mut(width).zip(digits) {
        let one = f32::from(2u16).powi(i32::from(digits));
        for value in row {
            let steps = (*value * one).round();
            if steps.abs() > 32_767.0 || !steps.is_finite() {
                return Err(format!("{value} does not fit with {digits} digits"));
            }
            *value = steps / one;
            match i8::try_from(steps as i32) {
                Ok(byte) if byte != -128 => out.push(byte as u8),
                _ => {
                    out.push(128);
                    out.extend((steps as i16).to_le_bytes());
                }
            }
        }
    }
    Ok(())
}

/// The digits that leave steps of about `step` once multiplied by `size`.
fn digits(size: f32, step: f32) -> u8 {
    (size / step).log2().round().clamp(0.0, 20.0) as u8
}

/// The bytes of `net` that the bot reads, and the network they make. `step`
/// is the blur wanted of each row (0.0025 in E222); `records` are some
/// positions to measure what the rows multiply.
pub fn bytes(net: &Weights, step: f32, records: &[Record]) -> Result<(Vec<u8>, Weights), String> {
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
    let mut out = Vec::new();
    let values = &mut net.values;
    part(
        &mut values[shape.planes..shape.numbers],
        pairs,
        &of(&sizes.sums),
        &mut out,
    )?;
    part(&mut cells, CELLS, &ranks, &mut out)?;
    part(
        &mut values[shape.dense..shape.given],
        DENSE,
        &of(&sizes.dense[..pairs]),
        &mut out,
    )?;
    part(
        &mut values[shape.given..shape.out],
        PAIRS,
        &of(&sizes.numbers),
        &mut out,
    )?;
    part(
        &mut values[shape.numbers..shape.base],
        pairs,
        &of(&sizes.numbers),
        &mut out,
    )?;
    part(
        &mut values[shape.base..shape.cells],
        pairs,
        &[FINE],
        &mut out,
    )?;
    part(&mut values[shape.out..shape.bias], PAIRS, &[FINE], &mut out)?;
    part(
        &mut values[shape.bias..shape.decided],
        BIASES,
        &[FINE],
        &mut out,
    )?;
    for (i, x) in net.values[shape.cells..shape.dense].iter_mut().enumerate() {
        *x = cells[i % RANKS * CELLS + i / RANKS];
    }
    Ok((out, net))
}

/// The root mean square of what the rounding changed of the outputs, in points.
pub fn blur(net: &Weights, rounded: &Weights, records: &[Record]) -> f32 {
    let sum: f32 = records
        .iter()
        .map(|record| (net.output(record) - rounded.output(record)).powi(2))
        .sum();
    (sum / records.len().max(1) as f32).sqrt() * 80.0
}

/// The module `weights.rs` of the bot for the bytes of its networks, one after
/// the other.
pub fn module(bytes: &[u8], source: &str) -> Result<String, String> {
    let ((lag, shift), _) = cg_packer::best_context(bytes, [0, 1, 32, 64]);
    cg_packer::rust_module_compressed(bytes, lag, shift, "WEIGHTS", source)
}

#[cfg(test)]
mod tests;
