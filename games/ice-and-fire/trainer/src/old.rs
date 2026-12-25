//! E223, this branch only: the networks before the twins, as teachers.
//!
//! The network: bitboards and numbers, then `h` units clipped to 0..1, then
//! [`DENSE`] rectified units, then one output, the score of the side to act
//! over 80 points.
//!
//! A unit's weight for a cell of a bitboard is the sum over [`RANKS`] of a
//! factor of the cell (the same for a cell and its mirror image over the
//! diagonal through the HQs) times a factor of the bitboard and the unit.
//!
//! The weights are one flat vector, its parts in the order of [`Shape`].

use std::path::Path;

use cg_core::rng::Rng;

use crate::inputs::{self, GLOBALS, PLANES};
use crate::record::{flag, Record};
use crate::Board;

/// The units of the second layer.
pub const DENSE: usize = 32;
/// The parts of a cell's weights.
pub const RANKS: usize = 8;
/// The cells up to the map's symmetry.
pub const ORBITS: usize = 78;
/// The output's bias goes from one entry to the next every two turns from 4 on.
pub const BIASES: usize = 8;
/// The first layer's rows.
const ROWS: usize = PLANES * RANKS;
/// The first bytes of a network's file.
const MAGIC: &[u8; 8] = b"IAFNET01";

/// Runs the body with `H` the number of units, known when compiling.
macro_rules! with_units {
    ($units:expr, $h:ident => $body:expr) => {
        match $units {
            64 => {
                const $h: usize = 64;
                $body
            }
            128 => {
                const $h: usize = 128;
                $body
            }
            256 => {
                const $h: usize = 256;
                $body
            }
            units => panic!("a network of {units} units: 64, 128 and 256 are known"),
        }
    };
}
pub(crate) use with_units;

/// Where each part of a network of `h` units starts, and its size.
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    /// The first layer's factors: a row of `h` for each bitboard and rank.
    pub planes: usize,
    /// The first layer's weights of the numbers: a row of `h` for each.
    pub numbers: usize,
    /// The first layer's bias.
    pub base: usize,
    /// The cells' factors: a row of [`RANKS`] for each orbit.
    pub cells: usize,
    /// The second layer's: a row of [`DENSE`] for each unit, then each number.
    pub dense: usize,
    /// The output's.
    pub out: usize,
    pub bias: usize,
    /// What is added when the side to act wins now, and when it is threatened.
    /// The bot scores those positions itself and none is learnt: these two
    /// only keep the outputs of such positions apart.
    pub decided: usize,
    pub len: usize,
}

impl Shape {
    pub const fn new(h: usize) -> Shape {
        let numbers = ROWS * h;
        let base = numbers + GLOBALS * h;
        let cells = base + h;
        let dense = cells + ORBITS * RANKS;
        let out = dense + (h + GLOBALS) * DENSE;
        let bias = out + DENSE;
        let decided = bias + BIASES;
        Shape {
            planes: 0,
            numbers,
            base,
            cells,
            dense,
            out,
            bias,
            decided,
            len: decided + 2,
        }
    }
}

/// The weights of a network of `units` units.
#[derive(Clone, Debug, PartialEq)]
pub struct Weights {
    pub units: usize,
    pub values: Vec<f32>,
}

impl Weights {
    /// Weights to start a training from.
    pub fn random(units: usize, seed: u64) -> Weights {
        let shape = Shape::new(units);
        let mut rng = Rng::new(seed);
        let mut values = vec![0.0; shape.len];
        let mut fill = |from: usize, count: usize, scale: f64| {
            for value in &mut values[from..from + count] {
                // A normal draw (Box and Muller).
                let radius = (-2.0 * (1.0 - rng.unit()).ln()).sqrt();
                *value = (scale * radius * (std::f64::consts::TAU * rng.unit()).cos()) as f32;
            }
        };
        fill(shape.planes, ROWS * units, 0.03);
        fill(shape.numbers, GLOBALS * units, 0.1);
        fill(shape.cells, ORBITS * RANKS, 0.3);
        let width = (units + GLOBALS) as f64;
        fill(shape.dense, (units + GLOBALS) * DENSE, 1.4 / width.sqrt());
        fill(shape.out, DENSE, 0.1 / (DENSE as f64).sqrt());
        values[shape.base..shape.base + units].fill(0.5);
        // The first factor starts the same for all cells.
        for row in values[shape.cells..shape.dense].chunks_exact_mut(RANKS) {
            row[0] = 1.0;
        }
        values[shape.decided] = 4.0;
        values[shape.decided + 1] = -4.0;
        Weights { units, values }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let mut bytes = MAGIC.to_vec();
        bytes.extend((self.units as u32).to_le_bytes());
        bytes.extend(self.values.iter().flat_map(|value| value.to_le_bytes()));
        std::fs::write(path, bytes).map_err(|err| format!("{}: {err}", path.display()))
    }

    pub fn load(path: &Path) -> Result<Weights, String> {
        let name = path.display();
        let bytes = std::fs::read(path).map_err(|err| format!("{name}: {err}"))?;
        let rest = bytes
            .strip_prefix(MAGIC)
            .ok_or(format!("{name}: not a network's file"))?;
        let (numbers, []) = rest.as_chunks::<4>() else {
            return Err(format!("{name}: cut short"));
        };
        let (units, values) = numbers.split_first().ok_or(format!("{name}: cut short"))?;
        let units = u32::from_le_bytes(*units) as usize;
        if ![64, 128, 256].contains(&units) || values.len() != Shape::new(units).len {
            return Err(format!("{name}: {units} units, {} weights", values.len()));
        }
        Ok(Weights {
            units,
            values: values
                .iter()
                .map(|bytes| f32::from_le_bytes(*bytes))
                .collect(),
        })
    }

    /// The network's output for `record`.
    pub fn output(&self, record: &Record) -> f32 {
        with_units!(self.units, H => forward::<H>(&self.values, record).out)
    }
}

/// `count` rows of `N` weights from `from` on.
fn rows<const N: usize>(values: &[f32], from: usize, count: usize) -> &[[f32; N]] {
    values[from..from + count * N].as_chunks().0
}

fn rows_mut<const N: usize>(values: &mut [f32], from: usize, count: usize) -> &mut [[f32; N]] {
    values[from..from + count * N].as_chunks_mut().0
}

fn row_mut<const N: usize>(values: &mut [f32], from: usize) -> &mut [f32; N] {
    &mut rows_mut(values, from, 1)[0]
}

/// `k * a + b`, in one instruction where the processor has it.
#[inline(always)]
fn fused(k: f32, a: f32, b: f32) -> f32 {
    if cfg!(target_feature = "fma") {
        k.mul_add(a, b)
    } else {
        k * a + b
    }
}

/// The product of two rows, summed in 16 lanes.
fn dot<const N: usize>(a: &[f32; N], b: &[f32; N]) -> f32 {
    let mut lanes = [0f32; 16];
    for (a, b) in a.as_chunks::<16>().0.iter().zip(b.as_chunks::<16>().0) {
        for lane in 0..16 {
            lanes[lane] = fused(a[lane], b[lane], lanes[lane]);
        }
    }
    halve::<16, 8>(lanes)
}

/// The sum of `N` lanes, `M` being half of `N`, in pairs, which the
/// processor adds many at once.
fn halve<const N: usize, const M: usize>(lanes: [f32; N]) -> f32 {
    let half: [f32; M] = std::array::from_fn(|i| lanes[i] + lanes[i + M]);
    let four: [f32; 4] = std::array::from_fn(|i| half[i] + half[i + 4]);
    (four[0] + four[2]) + (four[1] + four[3])
}

/// Adds `k` times `b` to `a`.
fn add<const N: usize>(a: &mut [f32; N], k: f32, b: &[f32; N]) {
    for (a, b) in a.iter_mut().zip(b) {
        *a = fused(k, *b, *a);
    }
}

/// Adds to `a` the eight rows of `b`, each times its number of `k`.
fn add_eight<const N: usize>(a: &mut [f32; N], k: &[f32; 8], b: [&[f32; N]; 8]) {
    for (i, sum) in a.iter_mut().enumerate() {
        for (k, row) in k.iter().zip(&b) {
            *sum = fused(*k, row[i], *sum);
        }
    }
}

/// The number of each cell up to the map's symmetry.
const ORBIT: [u8; 144] = {
    let mut table = [0; 144];
    let (mut y, mut next) = (0, 0);
    while y < 12 {
        let mut x = y;
        while x < 12 {
            table[y * 12 + x] = next;
            table[x * 12 + y] = next;
            next += 1;
            x += 1;
        }
        y += 1;
    }
    table
};

/// Calls `visit` with the orbit of each cell of `board`.
fn orbits(board: Board, mut visit: impl FnMut(usize)) {
    for (i, mut word) in board.into_iter().enumerate() {
        while word != 0 {
            visit(usize::from(ORBIT[48 * i + word.trailing_zeros() as usize]));
            word &= word - 1;
        }
    }
}

/// The positions whose gradient is summed at once: the weights of a bitboard
/// stay in the processor's nearest memory from one to the next, which is
/// where most of the time of a training goes.
pub(crate) const BLOCK: usize = 32;

/// What the output of a position leaves for its gradient.
pub(crate) struct Pass<const H: usize> {
    planes: [Board; PLANES],
    /// The sum of the cells' factors of each bitboard.
    sums: [[f32; RANKS]; PLANES],
    numbers: [f32; GLOBALS],
    /// The first layer, not clipped, and the second, not rectified.
    first: [f32; H],
    second: [f32; DENSE],
    /// The entry of the bias, and the share of the next one.
    bias: (usize, f32),
    pub out: f32,
}

impl<const H: usize> Pass<H> {
    /// The inputs, and the first layer without the bitboards.
    fn new(values: &[f32], shape: &Shape, record: &Record) -> Pass<H> {
        let numbers = inputs::numbers(record);
        let mut first = rows::<H>(values, shape.base, 1)[0];
        for (number, row) in numbers.iter().zip(rows(values, shape.numbers, GLOBALS)) {
            add(&mut first, *number, row);
        }
        let phase = ((f32::from(record.turn) - 4.0) / 2.0).clamp(0.0, 6.999);
        Pass {
            planes: inputs::planes(record),
            sums: [[0.0; RANKS]; PLANES],
            numbers,
            first,
            second: [0.0; DENSE],
            bias: (phase as usize, phase.fract()),
            out: 0.0,
        }
    }

    /// Adds the bitboard `plane` to the first layer.
    fn see(&mut self, plane: usize, cells: &[[f32; RANKS]], factors: &[[f32; H]; RANKS]) {
        if inputs::is_empty(self.planes[plane]) {
            return;
        }
        let mut sums = [0.0; RANKS];
        orbits(self.planes[plane], |orbit| {
            add(&mut sums, 1.0, &cells[orbit]);
        });
        add_eight(&mut self.first, &sums, factors.each_ref());
        self.sums[plane] = sums;
    }

    /// The layers after the first.
    fn finish(&mut self, values: &[f32], shape: &Shape, record: &Record) {
        for (input, row) in self
            .first
            .iter()
            .map(|unit| unit.clamp(0.0, 1.0))
            .chain(self.numbers)
            .zip(rows::<DENSE>(values, shape.dense, H + GLOBALS))
        {
            if input != 0.0 {
                add(&mut self.second, input, row);
            }
        }
        let (entry, part) = self.bias;
        let bias = &values[shape.bias..shape.bias + BIASES];
        self.out = dot(
            &self.second.map(|x| x.max(0.0)),
            &rows(values, shape.out, 1)[0],
        ) + bias[entry] * (1.0 - part)
            + bias[entry + 1] * part;
        if let Some(at) = decided(record) {
            self.out += values[shape.decided + at];
        }
    }

    /// What the first layer's factors multiply, by bitboard and rank.
    pub(crate) fn sums(&self) -> impl Iterator<Item = f32> + '_ {
        self.sums.iter().flatten().copied()
    }

    /// What the second layer reads.
    pub(crate) fn inputs(&self) -> impl Iterator<Item = f32> + '_ {
        let units = self.first.iter().map(|unit| unit.clamp(0.0, 1.0));
        units.chain(self.numbers)
    }
}

/// Which of the weights [`Shape::decided`] a position adds, if any.
fn decided(record: &Record) -> Option<usize> {
    if record.flags & flag::WINS != 0 {
        Some(0)
    } else if record.flags & flag::THREATENED != 0 {
        Some(1)
    } else {
        None
    }
}

/// The factors of the bitboard `plane`.
fn factors_of<const H: usize>(factors: &[[f32; H]], plane: usize) -> &[[f32; H]; RANKS] {
    &factors.as_chunks().0[plane]
}

pub(crate) fn forward<const H: usize>(values: &[f32], record: &Record) -> Pass<H> {
    let shape = Shape::new(H);
    let cells = rows::<RANKS>(values, shape.cells, ORBITS);
    let factors = rows::<H>(values, shape.planes, ROWS);
    let mut pass = Pass::new(values, &shape, record);
    for plane in 0..PLANES {
        pass.see(plane, cells, factors_of(factors, plane));
    }
    pass.finish(values, &shape, record);
    pass
}

/// Adds to `gradient` that of the sum over `records` of `loss`, which gives
/// the loss of the record of an index from the network's output and its slope
/// there; returns the sum.
pub(crate) fn accumulate<const H: usize>(
    values: &[f32],
    records: &[&Record; BLOCK],
    loss: impl Fn(usize, f32) -> (f32, f32),
    gradient: &mut [f32],
) -> f32 {
    let shape = Shape::new(H);
    let cells = rows::<RANKS>(values, shape.cells, ORBITS);
    let factors = rows::<H>(values, shape.planes, ROWS);
    let mut passes = records.map(|record| Pass::<H>::new(values, &shape, record));
    for plane in 0..PLANES {
        for pass in &mut passes {
            pass.see(plane, cells, factors_of(factors, plane));
        }
    }
    // The slope of the loss in each unit of the first layer.
    let mut slopes = [[0f32; H]; BLOCK];
    let mut total = 0.0;
    for (index, (pass, slopes)) in passes.iter_mut().zip(&mut slopes).enumerate() {
        pass.finish(values, &shape, records[index]);
        let (value, slope) = loss(index, pass.out);
        total += value;
        if slope != 0.0 {
            pass.back(
                values,
                &shape,
                decided(records[index]),
                slope,
                slopes,
                gradient,
            );
        }
    }
    for plane in 0..PLANES {
        let factors = factors_of(factors, plane);
        let mut of_cells = [[0f32; RANKS]; ORBITS];
        for (pass, slopes) in passes.iter().zip(&slopes) {
            let board = pass.planes[plane];
            if !inputs::is_empty(board) {
                let slopes = factors.each_ref().map(|row| dot(row, slopes));
                orbits(board, |orbit| add(&mut of_cells[orbit], 1.0, &slopes));
            }
        }
        let rows = rows_mut::<RANKS>(gradient, shape.cells, ORBITS);
        for (row, slopes) in rows.iter_mut().zip(&of_cells) {
            add(row, 1.0, slopes);
        }
        let rows = rows_mut::<H>(gradient, shape.planes + plane * RANKS * H, RANKS);
        let eights = passes.as_chunks::<8>().0;
        for (passes, slopes) in eights.iter().zip(slopes.as_chunks::<8>().0) {
            for (rank, row) in rows.iter_mut().enumerate() {
                let sums = passes.each_ref().map(|pass| pass.sums[plane][rank]);
                add_eight(row, &sums, slopes.each_ref());
            }
        }
    }
    total
}

impl<const H: usize> Pass<H> {
    /// Adds to `gradient` the part of the layers after the bitboards, for a
    /// loss of this slope in the output; gives the slopes in the units.
    fn back(
        &self,
        values: &[f32],
        shape: &Shape,
        decided: Option<usize>,
        slope: f32,
        slopes: &mut [f32; H],
        gradient: &mut [f32],
    ) {
        let (entry, part) = self.bias;
        gradient[shape.bias + entry] += slope * (1.0 - part);
        gradient[shape.bias + entry + 1] += slope * part;
        if let Some(at) = decided {
            gradient[shape.decided + at] += slope;
        }
        let on = self.second.map(|x| x.max(0.0));
        add::<DENSE>(row_mut(gradient, shape.out), slope, &on);
        let out = rows::<DENSE>(values, shape.out, 1)[0];
        let second: [f32; DENSE] =
            std::array::from_fn(|i| if on[i] > 0.0 { slope * out[i] } else { 0.0 });
        let dense = rows::<DENSE>(values, shape.dense, H);
        let rows = rows_mut::<DENSE>(gradient, shape.dense, H + GLOBALS);
        for (input, row) in self.inputs().zip(rows) {
            if input != 0.0 {
                add(row, input, &second);
            }
        }
        for ((slope, unit), row) in slopes.iter_mut().zip(self.first).zip(dense) {
            if unit > 0.0 && unit < 1.0 {
                *slope = dot(row, &second);
            }
        }
        let rows = rows_mut::<H>(gradient, shape.numbers, GLOBALS);
        for (number, row) in self.numbers.iter().zip(rows) {
            add(row, *number, slopes);
        }
        add::<H>(row_mut(gradient, shape.base), 1.0, slopes);
    }
}
