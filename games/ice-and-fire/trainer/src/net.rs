//! The network: bitboards and numbers, then units clipped to 0..1, then
//! [`DENSE`] rectified units, then one output, the score of the side to act
//! over 80 points.
//!
//! The rules are the same over the diagonal through the HQs, so the units go
//! by twins (E223): both have the same weights, and one sees the mirror image
//! of the other's map. A unit of the second layer has its twin too, whose
//! weights are its own with the first layer's twins swapped. A position and
//! its mirror image have the same score, and which flank holds what is seen.
//!
//! A unit's weight for a cell of a bitboard is the sum over [`RANKS`] of a
//! factor of the cell times a factor of the bitboard and the unit.
//!
//! The weights are one flat vector, its parts in the order of [`Shape`].

use std::path::Path;

use cg_core::rng::Rng;

use crate::inputs::{self, GLOBALS, OLD, PLANES};
use crate::record::{flag, Record};
use crate::ways::{self, WAYS};
use crate::Board;

/// The units of the second layer, twins included.
pub const DENSE: usize = 32;
/// The pairs of twins there.
pub const PAIRS: usize = DENSE / 2;
/// The parts of a cell's weights.
pub const RANKS: usize = 8;
/// The cells of the map.
pub const CELLS: usize = 144;
/// The output's bias goes from one entry to the next every two turns from 4 on.
pub const BIASES: usize = 8;
/// The first layer's rows.
const ROWS: usize = PLANES * RANKS;
/// The boards that a network of kind [`Kind::mixed`] makes for itself (E229): what a
/// cell counts for in each is a rectified sum of weights of the bitboards that hold
/// it, so that the network sees which of them go together. They then count as the
/// bitboards do.
pub const MIXED: usize = 16;
/// The units that make a cell's factors from what it is on its map, for a network of
/// kind [`Kind::ways`].
pub const TURNS: usize = 16;
/// The sizes of the first layer, in units, that `with_units` knows.
pub const UNITS: [usize; 6] = [32, 64, 128, 256, 512, 1024];
/// The areas of 3 by 3 cells whose land a training can also predict.
pub const AREAS: usize = 16;
/// The first bytes of a network's file.
const MAGIC: &[u8; 7] = b"IAFNET0";

/// What sets a network's design apart from the others'.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Kind {
    /// The units of the first layer are squared.
    pub squared: bool,
    /// The units see the position from the other side too
    /// ([`Record::exchanged`]), with the same weights in the first layer.
    pub both: bool,
    /// The network makes [`MIXED`] boards of its own.
    pub mixed: bool,
    /// A cell's factors also depend on what it is on its map ([`crate::ways`]).
    pub ways: bool,
}

impl Kind {
    /// The digit that ends the first bytes of the network's file.
    fn digit(self) -> u8 {
        b'2' + u8::from(self.squared)
            + 2 * u8::from(self.both)
            + 4 * u8::from(self.mixed)
            + 8 * u8::from(self.ways)
    }

    fn of(digit: u8) -> Option<Kind> {
        let all = (0..16).map(|i| Kind {
            squared: i & 1 != 0,
            both: i & 2 != 0,
            mixed: i & 4 != 0,
            ways: i & 8 != 0,
        });
        all.into_iter().find(|kind| kind.digit() == digit)
    }
}

/// What a unit of the first layer gives, from its sum `x`: between 0 and 1, or
/// the square of that (as in Ultimate Tic-Tac-Toe's networks), which tells apart
/// how many of the things it looks for are there, and pairs of them.
#[inline(always)]
fn unit(x: f32, squared: bool) -> f32 {
    let x = x.clamp(0.0, 1.0);
    if squared {
        x * x
    } else {
        x
    }
}

/// The slope of [`unit`] where `x` is between 0 and 1.
#[inline(always)]
fn bend(x: f32, squared: bool) -> f32 {
    if squared {
        2.0 * x.clamp(0.0, 1.0)
    } else {
        1.0
    }
}

/// Runs the body with `H` the number of pairs of units, known when compiling.
macro_rules! with_units {
    ($units:expr, $h:ident => $body:expr) => {
        match $units {
            32 => {
                const $h: usize = 16;
                $body
            }
            64 => {
                const $h: usize = 32;
                $body
            }
            128 => {
                const $h: usize = 64;
                $body
            }
            256 => {
                const $h: usize = 128;
                $body
            }
            512 => {
                const $h: usize = 256;
                $body
            }
            1024 => {
                const $h: usize = 512;
                $body
            }
            units => panic!(
                "a network of {units} units: {:?} are known",
                $crate::net::UNITS
            ),
        }
    };
}
pub(crate) use with_units;

/// Where each part of a network of `h` pairs of units starts, and its size.
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    /// The first layer's factors: a row of `h` for each bitboard and rank.
    pub planes: usize,
    /// The first layer's weights of the numbers: a row of `h` for each.
    pub numbers: usize,
    /// The first layer's bias.
    pub base: usize,
    /// The cells' factors: a row of [`RANKS`] for each.
    pub cells: usize,
    /// The second layer's, for each pair of units: a row of [`PAIRS`] weights
    /// of a unit for the units of its own side, then those for their twins.
    pub dense: usize,
    /// The second layer's of the numbers: a row of [`PAIRS`] for each.
    pub given: usize,
    /// The output's.
    pub out: usize,
    pub bias: usize,
    /// What is added when the side to act wins now: the bot scores those
    /// positions itself and none is learnt, so it only keeps their outputs apart.
    /// The second, for a side whose HQ is threatened, is of no use since E228,
    /// where the network learns such positions as the others.
    pub decided: usize,
    /// The second layer's for the units that see the other side's position, in
    /// the order of `dense`; none without them.
    pub theirs: usize,
    /// The weights of the bitboards in the network's own boards: a row of [`MIXED`]
    /// for each, then the bias; none without them.
    pub mix: usize,
    /// The first layer's factors of these boards, in the order of `planes`.
    pub own: usize,
    /// The weights that make a cell's factors from what it is on its map: a row of
    /// [`TURNS`] for each fact, then a row of [`RANKS`] for each of these units.
    pub ways: usize,
    pub len: usize,
}

impl Shape {
    /// That of a network of this kind.
    pub const fn of(h: usize, kind: Kind) -> Shape {
        let shape = Shape::new(h);
        let mix = shape.len + if kind.both { h * DENSE } else { 0 };
        let own = mix + if kind.mixed { (PLANES + 1) * MIXED } else { 0 };
        let ways = own + if kind.mixed { MIXED * RANKS * h } else { 0 };
        let len = ways + if kind.ways { (WAYS + RANKS) * TURNS } else { 0 };
        Shape {
            mix,
            own,
            ways,
            len,
            ..shape
        }
    }

    /// The matrices that the optimizer Muon moves as a whole: where each starts, its
    /// rows and its columns, never more than its rows.
    pub fn matrices(&self, h: usize) -> Vec<(usize, usize, usize)> {
        let all = [
            (self.planes, self.numbers, h),
            (self.dense, self.given, DENSE),
            (self.theirs, self.mix, DENSE),
            (self.mix, self.own, MIXED),
            (self.own, self.ways, h),
        ];
        let some = all.into_iter().filter(|(from, to, _)| to > from);
        some.map(|(from, to, width)| (from, (to - from) / width, width))
            .collect()
    }

    pub const fn new(h: usize) -> Shape {
        let numbers = ROWS * h;
        let base = numbers + GLOBALS * h;
        let cells = base + h;
        let dense = cells + CELLS * RANKS;
        let given = dense + h * DENSE;
        let out = given + GLOBALS * PAIRS;
        let bias = out + PAIRS;
        let decided = bias + BIASES;
        Shape {
            planes: 0,
            numbers,
            base,
            cells,
            dense,
            given,
            out,
            bias,
            decided,
            theirs: decided + 2,
            mix: decided + 2,
            own: decided + 2,
            ways: decided + 2,
            len: decided + 2,
        }
    }
}

/// The weights of a network of `units` units, twins included.
#[derive(Clone, Debug, PartialEq)]
pub struct Weights {
    pub units: usize,
    pub kind: Kind,
    pub values: Vec<f32>,
}

impl Weights {
    /// Weights to start a training from.
    pub fn random(units: usize, seed: u64, kind: Kind) -> Weights {
        let pairs = units / 2;
        let shape = Shape::of(pairs, kind);
        let mut rng = Rng::new(seed);
        let mut values = vec![0.0; shape.len];
        let mut fill = |from: usize, count: usize, scale: f64| {
            for value in &mut values[from..from + count] {
                // A normal draw (Box and Muller).
                let radius = (-2.0 * (1.0 - rng.unit()).ln()).sqrt();
                *value = (scale * radius * (std::f64::consts::TAU * rng.unit()).cos()) as f32;
            }
        };
        fill(shape.planes, ROWS * pairs, 0.03);
        fill(shape.numbers, GLOBALS * pairs, 0.1);
        fill(shape.cells, CELLS * RANKS, 0.3);
        let width = (units + GLOBALS) as f64;
        fill(
            shape.dense,
            pairs * DENSE + GLOBALS * PAIRS,
            1.4 / width.sqrt(),
        );
        fill(shape.out, PAIRS, 0.1 / (DENSE as f64).sqrt());
        fill(shape.theirs, shape.mix - shape.theirs, 1.4 / width.sqrt());
        fill(shape.mix, shape.own - shape.mix, 0.3);
        fill(shape.own, shape.ways - shape.own, 0.01);
        if kind.ways {
            fill(shape.ways, WAYS * TURNS, 0.3);
            fill(shape.ways + WAYS * TURNS, TURNS * RANKS, 0.05);
        }
        values[shape.base..shape.base + pairs].fill(0.5);
        // The first factor starts the same for all cells.
        for row in values[shape.cells..shape.dense].chunks_exact_mut(RANKS) {
            row[0] = 1.0;
        }
        values[shape.decided] = 4.0;
        values[shape.decided + 1] = -4.0;
        Weights {
            units,
            kind,
            values,
        }
    }

    /// This network as one of `kind` besides, which has parts that it lacks: drawn at
    /// random, they count for nothing yet.
    pub fn grown(self, kind: Kind, seed: u64) -> Weights {
        let to = Kind {
            mixed: kind.mixed || self.kind.mixed,
            ways: kind.ways || self.kind.ways,
            ..self.kind
        };
        let pairs = self.units / 2;
        let (old, shape) = (Shape::of(pairs, self.kind), Shape::of(pairs, to));
        let mut new = Weights::random(self.units, seed, to);
        new.values[..old.mix].copy_from_slice(&self.values[..old.mix]);
        if self.kind.mixed {
            new.values[shape.mix..shape.ways].copy_from_slice(&self.values[old.mix..old.ways]);
        } else {
            new.values[shape.own..shape.ways].fill(0.0);
        }
        if self.kind.ways {
            new.values[shape.ways..].copy_from_slice(&self.values[old.ways..]);
        } else if to.ways {
            new.values[shape.ways + WAYS * TURNS..].fill(0.0);
        }
        new
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let mut bytes = MAGIC.to_vec();
        bytes.push(self.kind.digit());
        bytes.extend((self.units as u32).to_le_bytes());
        bytes.extend(self.values.iter().flat_map(|value| value.to_le_bytes()));
        std::fs::write(path, bytes).map_err(|err| format!("{}: {err}", path.display()))
    }

    pub fn load(path: &Path) -> Result<Weights, String> {
        let name = path.display();
        let bytes = std::fs::read(path).map_err(|err| format!("{name}: {err}"))?;
        let (kind, rest) = bytes
            .strip_prefix(MAGIC)
            .and_then(|rest| rest.split_first())
            .and_then(|(digit, rest)| Some((Kind::of(*digit)?, rest)))
            .ok_or(format!("{name}: not a network's file"))?;
        let (numbers, []) = rest.as_chunks::<4>() else {
            return Err(format!("{name}: cut short"));
        };
        let (units, values) = numbers.split_first().ok_or(format!("{name}: cut short"))?;
        let units = u32::from_le_bytes(*units) as usize;
        // A network made before E229 knows nothing of the last bitboards.
        let more = (PLANES - OLD) * RANKS * units / 2;
        let old = UNITS.contains(&units) && values.len() + more == Shape::of(units / 2, kind).len;
        let (first, rest) = values.split_at(if old { OLD * RANKS * units / 2 } else { 0 });
        let none = vec![[0; 4]; if old { more } else { 0 }];
        let values = [first, &none, rest].concat();
        if !UNITS.contains(&units) || values.len() != Shape::of(units / 2, kind).len {
            return Err(format!("{name}: {units} units, {} weights", values.len()));
        }
        Ok(Weights {
            units,
            kind,
            values: values
                .iter()
                .map(|bytes| f32::from_le_bytes(*bytes))
                .collect(),
        })
    }

    /// Forgets a bitboard.
    pub fn without(&mut self, plane: usize) {
        let pairs = self.units / 2;
        let from = Shape::of(pairs, self.kind).planes + plane * RANKS * pairs;
        self.values[from..from + RANKS * pairs].fill(0.0);
    }

    /// The network's output for `record`.
    pub fn output(&self, record: &Record) -> f32 {
        with_units!(self.units, H => forward::<H>(&self.values, self.kind, record).out)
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

/// The product of two rows of any length.
fn dot_any<const N: usize>(a: &[f32; N], b: &[f32; N]) -> f32 {
    if N >= 16 {
        return dot(a, b);
    }
    a.iter().zip(b).map(|(a, b)| a * b).sum()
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

/// The mirror image of a cell over the diagonal through the HQs.
fn mirror(cell: usize) -> usize {
    cell % 12 * 12 + cell / 12
}

/// Calls `visit` with each cell of `board`.
fn each_cell(board: Board, mut visit: impl FnMut(usize)) {
    for (i, mut word) in board.into_iter().enumerate() {
        while word != 0 {
            visit(48 * i + word.trailing_zeros() as usize);
            word &= word - 1;
        }
    }
}

/// The positions whose gradient is summed at once: the weights of a bitboard
/// stay in the processor's nearest memory from one to the next, which is
/// where most of the time of a training goes.
pub(crate) const BLOCK: usize = 32;

/// The factors of the cells on the map of a position, for a network of kind
/// [`Kind::ways`].
pub(crate) struct Place {
    facts: [[f32; WAYS]; CELLS],
    /// The units that make them, not rectified.
    units: [[f32; TURNS]; CELLS],
    /// Each cell's factors, then those of its mirror image.
    cells: [[[f32; RANKS]; CELLS]; 2],
}

impl Place {
    fn new(values: &[f32], shape: &Shape, record: &Record) -> Place {
        let [valid, spots, ..] = record.boards();
        let facts = ways::ways(valid, spots);
        let weights = rows::<TURNS>(values, shape.ways, WAYS);
        let outs = rows::<RANKS>(values, shape.ways + WAYS * TURNS, TURNS);
        let fixed = rows::<RANKS>(values, shape.cells, CELLS);
        let mut units = [[0.0; TURNS]; CELLS];
        let mut cells = [[[0.0; RANKS]; CELLS]; 2];
        each_cell(valid, |cell| {
            for (fact, row) in facts[cell].iter().zip(weights) {
                add(&mut units[cell], *fact, row);
            }
            let mut more = [0.0; RANKS];
            for (unit, row) in units[cell].iter().zip(outs) {
                if *unit > 0.0 {
                    add(&mut more, *unit, row);
                }
            }
            for (cells, at) in cells.iter_mut().zip([cell, mirror(cell)]) {
                cells[cell] = std::array::from_fn(|rank| fixed[at][rank] + more[rank]);
            }
        });
        Place {
            facts,
            units,
            cells,
        }
    }

    /// Adds to `gradient` the part of the weights that make these factors, for these
    /// slopes in what they add to each cell's.
    fn back(
        &self,
        values: &[f32],
        shape: &Shape,
        slopes: &[[f32; RANKS]; CELLS],
        gradient: &mut [f32],
    ) {
        let from = shape.ways + WAYS * TURNS;
        let outs = rows::<RANKS>(values, from, TURNS);
        for ((facts, units), slopes) in self.facts.iter().zip(&self.units).zip(slopes) {
            if facts[0] == 0.0 {
                continue;
            }
            let mut back = [0.0; TURNS];
            for (unit, x) in units.iter().enumerate().filter(|(_, x)| **x > 0.0) {
                back[unit] = dot_any(&outs[unit], slopes);
                add::<RANKS>(row_mut(gradient, from + unit * RANKS), *x, slopes);
            }
            let rows = rows_mut::<TURNS>(gradient, shape.ways, WAYS);
            for (fact, row) in facts.iter().zip(rows) {
                add(row, *fact, &back);
            }
        }
    }
}

/// What the output of a position leaves for its gradient.
pub(crate) struct Pass<const H: usize> {
    planes: [Board; PLANES],
    place: Option<Box<Place>>,
    /// The sum of the cells' factors of each bitboard, then of its mirror image.
    sums: [[[f32; RANKS]; 2]; PLANES],
    numbers: [f32; GLOBALS],
    /// For a network with boards of its own: the cells of the map, the bitboards that
    /// hold each and what it counts for in each of these boards; then their `sums`.
    cells: Vec<(u8, u128, [f32; MIXED])>,
    own: [[[f32; RANKS]; 2]; MIXED],
    /// The first layer, not clipped, and the second, not rectified: the units,
    /// then their twins.
    first: [[f32; H]; 2],
    second: [[f32; PAIRS]; 2],
    /// The entry of the bias, and the share of the next one.
    bias: (usize, f32),
    squared: bool,
    pub out: f32,
}

impl<const H: usize> Pass<H> {
    /// The inputs, and the first layer without the bitboards.
    fn new(values: &[f32], shape: &Shape, squared: bool, record: &Record) -> Pass<H> {
        let place = (shape.len > shape.ways).then(|| Box::new(Place::new(values, shape, record)));
        let numbers = inputs::numbers(record);
        let mut first = rows::<H>(values, shape.base, 1)[0];
        for (number, row) in numbers.iter().zip(rows(values, shape.numbers, GLOBALS)) {
            add(&mut first, *number, row);
        }
        let phase = ((f32::from(record.turn) - 4.0) / 2.0).clamp(0.0, 6.999);
        Pass {
            planes: inputs::planes(record),
            place,
            sums: [[[0.0; RANKS]; 2]; PLANES],
            numbers,
            cells: Vec::new(),
            own: [[[0.0; RANKS]; 2]; MIXED],
            first: [first; 2],
            second: [[0.0; PAIRS]; 2],
            bias: (phase as usize, phase.fract()),
            squared,
            out: 0.0,
        }
    }

    /// Adds the bitboard `plane` to the first layer.
    fn see(&mut self, plane: usize, cells: &[[f32; RANKS]], factors: &[[f32; H]; RANKS]) {
        if inputs::is_empty(self.planes[plane]) {
            return;
        }
        let mut sums = [[0.0; RANKS]; 2];
        if let Some(place) = &self.place {
            each_cell(self.planes[plane], |cell| {
                add(&mut sums[0], 1.0, &place.cells[0][cell]);
                add(&mut sums[1], 1.0, &place.cells[1][cell]);
            });
        } else {
            each_cell(self.planes[plane], |cell| {
                add(&mut sums[0], 1.0, &cells[cell]);
                add(&mut sums[1], 1.0, &cells[mirror(cell)]);
            });
        }
        for (first, sums) in self.first.iter_mut().zip(&sums) {
            add_eight(first, sums, factors.each_ref());
        }
        self.sums[plane] = sums;
    }

    /// The factors of a cell of the position, then of its mirror image.
    fn factors_at(&self, cells: &[[f32; RANKS]], cell: usize) -> [[f32; RANKS]; 2] {
        match &self.place {
            Some(place) => [place.cells[0][cell], place.cells[1][cell]],
            None => [cells[cell], cells[mirror(cell)]],
        }
    }

    /// Makes the network's own boards from the weights at `mix` and adds them to the
    /// first layer, `factors` being theirs there.
    fn mix(&mut self, mix: &[[f32; MIXED]], cells: &[[f32; RANKS]], factors: &[[f32; H]]) {
        let mut held = [0u128; CELLS];
        for (plane, board) in self.planes.iter().enumerate() {
            each_cell(*board, |cell| held[cell] |= 1 << plane);
        }
        for (cell, &held) in held.iter().enumerate().filter(|(_, held)| **held != 0) {
            let mut counts = mix[PLANES];
            let mut rest = held;
            while rest != 0 {
                add(&mut counts, 1.0, &mix[rest.trailing_zeros() as usize]);
                rest &= rest - 1;
            }
            let counts = counts.map(|x| x.max(0.0));
            let [here, twin] = self.factors_at(cells, cell);
            for (sums, count) in self.own.iter_mut().zip(counts) {
                add(&mut sums[0], count, &here);
                add(&mut sums[1], count, &twin);
            }
            self.cells.push((cell as u8, held, counts));
        }
        for (own, sums) in self.own.iter().enumerate() {
            for (first, sums) in self.first.iter_mut().zip(sums) {
                add_eight(first, sums, factors_of(factors, own).each_ref());
            }
        }
    }

    /// Adds to `gradient` the part of the network's own boards, for these slopes in
    /// the units.
    fn back_mix(
        &self,
        (shape, cells, factors): (&Shape, &[[f32; RANKS]], &[[f32; H]]),
        slopes: &[[f32; H]; 2],
        gradient: &mut [f32],
        mut places: Option<&mut [[f32; RANKS]; CELLS]>,
    ) {
        let along: [[[f32; RANKS]; 2]; MIXED] = std::array::from_fn(|own| {
            let factors = factors_of(factors, own);
            (slopes.each_ref()).map(|slopes| factors.each_ref().map(|row| dot_any(row, slopes)))
        });
        for (cell, held, counts) in &self.cells {
            let cell = usize::from(*cell);
            let twin = mirror(cell);
            let [here, there] = self.factors_at(cells, cell);
            let mut slope = [0f32; MIXED];
            let (mut of_cell, mut of_twin) = ([0f32; RANKS], [0f32; RANKS]);
            for (own, [one, other]) in along.iter().enumerate() {
                if counts[own] > 0.0 {
                    slope[own] = dot_any(one, &here) + dot_any(other, &there);
                    add(&mut of_cell, counts[own], one);
                    add(&mut of_twin, counts[own], other);
                }
            }
            add::<RANKS>(row_mut(gradient, shape.cells + cell * RANKS), 1.0, &of_cell);
            add::<RANKS>(row_mut(gradient, shape.cells + twin * RANKS), 1.0, &of_twin);
            if let Some(places) = &mut places {
                add(&mut places[cell], 1.0, &of_cell);
                add(&mut places[cell], 1.0, &of_twin);
            }
            let rows = rows_mut::<MIXED>(gradient, shape.mix, PLANES + 1);
            add(&mut rows[PLANES], 1.0, &slope);
            let mut rest = *held;
            while rest != 0 {
                add(&mut rows[rest.trailing_zeros() as usize], 1.0, &slope);
                rest &= rest - 1;
            }
        }
        let rows = rows_mut::<H>(gradient, shape.own, MIXED * RANKS);
        for (rows, sums) in rows.as_chunks_mut::<RANKS>().0.iter_mut().zip(&self.own) {
            for (slopes, sums) in slopes.iter().zip(sums) {
                for (row, sum) in rows.iter_mut().zip(sums) {
                    add(row, *sum, slopes);
                }
            }
        }
    }

    /// The layers after the first, `theirs` being the pass of the same
    /// position seen from the other side, if the network looks at it.
    fn finish(&mut self, values: &[f32], shape: &Shape, record: &Record, theirs: Option<&Self>) {
        let [mut one, mut other] = self.second;
        let theirs = theirs.map(|pass| (&pass.first, shape.theirs));
        for (side, first, from) in std::iter::once((&self.first, shape.dense))
            .chain(theirs)
            .flat_map(|(first, from)| [(0, &first[0], from), (1, &first[1], from)])
        {
            let (own, twins) = if side == 0 {
                (&mut one, &mut other)
            } else {
                (&mut other, &mut one)
            };
            for (sum, row) in first.iter().zip(rows::<DENSE>(values, from, H)) {
                let input = unit(*sum, self.squared);
                if input != 0.0 {
                    let [same, across] = halves(row);
                    add(own, input, same);
                    add(twins, input, across);
                }
            }
        }
        for (number, row) in self
            .numbers
            .iter()
            .zip(rows::<PAIRS>(values, shape.given, GLOBALS))
        {
            add(&mut one, *number, row);
            add(&mut other, *number, row);
        }
        self.second = [one, other];
        let (entry, part) = self.bias;
        let bias = &values[shape.bias..shape.bias + BIASES];
        let on: [f32; PAIRS] = std::array::from_fn(|i| one[i].max(0.0) + other[i].max(0.0));
        self.out = dot(&on, &rows(values, shape.out, 1)[0])
            + bias[entry] * (1.0 - part)
            + bias[entry + 1] * part;
        if let Some(at) = decided(record) {
            self.out += values[shape.decided + at];
        }
    }

    /// What the first layer's factors multiply, by bitboard and rank, for the
    /// units of `side` (0, or 1 for the twins).
    pub(crate) fn sums(&self, side: usize) -> impl Iterator<Item = f32> + '_ {
        self.sums.iter().flat_map(move |sums| sums[side])
    }

    /// [`Pass::sums`], of the network's own boards.
    pub(crate) fn own_sums(&self, side: usize) -> impl Iterator<Item = f32> + '_ {
        self.own.iter().flat_map(move |sums| sums[side])
    }

    /// The units of the first layer, then their twins.
    pub(crate) fn clipped(&self) -> impl Iterator<Item = f32> + '_ {
        let units = self.first.as_flattened().iter();
        units.map(|sum| unit(*sum, self.squared))
    }

    /// What the second layer reads from those units, then the numbers.
    pub(crate) fn inputs(&self, side: usize) -> impl Iterator<Item = f32> + '_ {
        let units = self.first[side].iter().map(|sum| unit(*sum, self.squared));
        units.chain(self.numbers)
    }
}

/// Which of the weights [`Shape::decided`] a position adds, if any.
fn decided(record: &Record) -> Option<usize> {
    if record.flags & flag::WINS != 0 {
        Some(0)
    } else {
        None
    }
}

/// The two halves of a row of the second layer's weights.
fn halves(row: &[f32; DENSE]) -> [&[f32; PAIRS]; 2] {
    let (halves, _) = row.as_chunks::<PAIRS>();
    [&halves[0], &halves[1]]
}

/// The factors of the bitboard `plane`.
fn factors_of<const H: usize>(factors: &[[f32; H]], plane: usize) -> &[[f32; H]; RANKS] {
    &factors.as_chunks().0[plane]
}

pub(crate) fn forward<const H: usize>(values: &[f32], kind: Kind, record: &Record) -> Pass<H> {
    let shape = Shape::of(H, kind);
    let cells = rows::<RANKS>(values, shape.cells, CELLS);
    let factors = rows::<H>(values, shape.planes, ROWS);
    let first = |record: &Record| {
        let mut pass = Pass::new(values, &shape, kind.squared, record);
        for plane in 0..PLANES {
            pass.see(plane, cells, factors_of(factors, plane));
        }
        if kind.mixed {
            let own = rows::<H>(values, shape.own, MIXED * RANKS);
            pass.mix(rows(values, shape.mix, PLANES + 1), cells, own);
        }
        pass
    };
    let theirs = kind.both.then(|| first(&record.exchanged()));
    let mut pass = first(record);
    pass.finish(values, &shape, record, theirs.as_ref());
    pass
}

/// The weights that predict the land, only while training, after those of a
/// network of `h` pairs of units: a row of `h` for each area, then its bias.
pub(crate) const fn land_len(h: usize) -> usize {
    AREAS * (h + 1)
}

/// The mirror image of an area over the diagonal through the HQs.
fn mirror_area(area: usize) -> usize {
    area % 4 * 4 + area / 4
}

/// The slopes in the first layer's units of `share` times the mean square
/// distance between the land predicted for each area and `aims`; adds the
/// gradient of the predicting weights. A twin sees each area's mirror image.
fn predict_land<const H: usize>(
    values: &[f32],
    from: usize,
    (first, squared): (&[[f32; H]; 2], bool),
    (aims, share): (&[f32; AREAS], f32),
    gradient: &mut [f32],
) -> [[f32; H]; 2] {
    let units = first.map(|side| side.map(|sum| unit(sum, squared)));
    let weights = rows::<H>(values, from, AREAS);
    let bias = from + AREAS * H;
    let mut slopes = [[0f32; H]; 2];
    for (area, aim) in aims.iter().enumerate() {
        let seen = [area, mirror_area(area)];
        let mut out = 0.0;
        for (units, at) in units.iter().zip(seen) {
            out += dot(units, &weights[at]) + values[bias + at];
        }
        let slope = share * 2.0 * (out - aim) / AREAS as f32;
        for ((units, slopes), at) in units.iter().zip(&mut slopes).zip(seen) {
            add(slopes, slope, &weights[at]);
            add::<H>(row_mut(gradient, from + at * H), slope, units);
            gradient[bias + at] += slope;
        }
    }
    // As in `back`: a unit out of 0 to 1 learns nothing.
    for (slopes, first) in slopes.iter_mut().zip(first) {
        for (slope, unit) in slopes.iter_mut().zip(first) {
            if *unit <= 0.0 || *unit >= 1.0 {
                *slope = 0.0;
            } else {
                *slope *= bend(*unit, squared);
            }
        }
    }
    slopes
}

/// Adds to `gradient` that of the sum over `records` of `losses`, which gives
/// the loss of each record and its slope from the network's outputs for all of
/// them; returns the sum. `land` gives what each area's land becomes after the
/// record of an index, if known, and the share of that in the gradient, whose
/// weights then follow the network's.
pub(crate) fn accumulate<const H: usize>(
    (values, kind): (&[f32], Kind),
    records: &[&Record; BLOCK],
    losses: impl FnOnce(&[f32; BLOCK]) -> [(f32, f32); BLOCK],
    land: impl Fn(usize) -> Option<([f32; AREAS], f32)>,
    gradient: &mut [f32],
    leak: f32,
) -> f32 {
    let shape = Shape::of(H, kind);
    let cells = rows::<RANKS>(values, shape.cells, CELLS);
    let factors = rows::<H>(values, shape.planes, ROWS);
    let new = |record: &Record| Pass::<H>::new(values, &shape, kind.squared, record);
    let mut passes: Vec<Pass<H>> = records.iter().map(|record| new(record)).collect();
    if kind.both {
        passes.extend(records.iter().map(|record| new(&record.exchanged())));
    }
    for plane in 0..PLANES {
        for pass in &mut passes {
            pass.see(plane, cells, factors_of(factors, plane));
        }
    }
    if kind.mixed {
        let own = rows::<H>(values, shape.own, MIXED * RANKS);
        for pass in &mut passes {
            pass.mix(rows(values, shape.mix, PLANES + 1), cells, own);
        }
    }
    // The slope of the loss in each unit of the first layer.
    let mut slopes = vec![[[0f32; H]; 2]; passes.len()];
    let mut total = 0.0;
    let (ours, theirs) = passes.split_at_mut(BLOCK);
    let (of_ours, of_theirs) = slopes.split_at_mut(BLOCK);
    for (index, pass) in ours.iter_mut().enumerate() {
        pass.finish(values, &shape, records[index], theirs.get(index));
    }
    let losses = losses(&std::array::from_fn(|index| ours[index].out));
    for (index, (pass, slopes)) in ours.iter().zip(of_ours).enumerate() {
        let (value, slope) = losses[index];
        total += value;
        if slope != 0.0 {
            if let Some((aims, share)) = land(index) {
                *slopes = predict_land(
                    values,
                    shape.len,
                    (&pass.first, kind.squared),
                    (&aims, share),
                    gradient,
                );
            }
            let second = pass.back(values, &shape, decided(records[index]), slope, gradient);
            pass.back_units(
                values,
                (&shape, shape.dense),
                &second,
                leak,
                slopes,
                gradient,
            );
            if let (Some(pass), Some(slopes)) = (theirs.get(index), of_theirs.get_mut(index)) {
                pass.back_units(
                    values,
                    (&shape, shape.theirs),
                    &second,
                    leak,
                    slopes,
                    gradient,
                );
            }
        }
    }
    // The slope in what each position's map adds to the factors of its cells.
    let mut places = vec![[[0f32; RANKS]; CELLS]; if kind.ways { passes.len() } else { 0 }];
    for plane in 0..PLANES {
        let factors = factors_of(factors, plane);
        let mut of_cells = [[0f32; RANKS]; CELLS];
        for (index, (pass, slopes)) in passes.iter().zip(&slopes).enumerate() {
            let board = pass.planes[plane];
            if !inputs::is_empty(board) {
                let [one, other] = slopes
                    .each_ref()
                    .map(|slopes| factors.each_ref().map(|row| dot(row, slopes)));
                each_cell(board, |cell| {
                    add(&mut of_cells[cell], 1.0, &one);
                    add(&mut of_cells[mirror(cell)], 1.0, &other);
                });
                if let Some(places) = places.get_mut(index) {
                    let both = std::array::from_fn(|rank| one[rank] + other[rank]);
                    each_cell(board, |cell| add(&mut places[cell], 1.0, &both));
                }
            }
        }
        let rows = rows_mut::<RANKS>(gradient, shape.cells, CELLS);
        for (row, slopes) in rows.iter_mut().zip(&of_cells) {
            add(row, 1.0, slopes);
        }
        let rows = rows_mut::<H>(gradient, shape.planes + plane * RANKS * H, RANKS);
        let eights = passes.as_chunks::<8>().0;
        for (passes, slopes) in eights.iter().zip(slopes.as_chunks::<8>().0) {
            for side in 0..2 {
                let slopes = slopes.each_ref().map(|slopes| &slopes[side]);
                for (rank, row) in rows.iter_mut().enumerate() {
                    let sums = passes.each_ref().map(|pass| pass.sums[plane][side][rank]);
                    add_eight(row, &sums, slopes);
                }
            }
        }
    }
    if kind.mixed {
        let own = rows::<H>(values, shape.own, MIXED * RANKS);
        for (index, (pass, slopes)) in passes.iter().zip(&slopes).enumerate() {
            let places = places.get_mut(index);
            pass.back_mix((&shape, cells, own), slopes, gradient, places);
        }
    }
    for (pass, slopes) in passes.iter().zip(&places) {
        if let Some(place) = &pass.place {
            place.back(values, &shape, slopes, gradient);
        }
    }
    total
}

impl<const H: usize> Pass<H> {
    /// Adds to `gradient` the part of the layers after the first, for a loss of
    /// this slope in the output; gives the slopes in the second layer's units.
    fn back(
        &self,
        values: &[f32],
        shape: &Shape,
        decided: Option<usize>,
        slope: f32,
        gradient: &mut [f32],
    ) -> [[f32; PAIRS]; 2] {
        let (entry, part) = self.bias;
        gradient[shape.bias + entry] += slope * (1.0 - part);
        gradient[shape.bias + entry + 1] += slope * part;
        if let Some(at) = decided {
            gradient[shape.decided + at] += slope;
        }
        let out = rows::<PAIRS>(values, shape.out, 1)[0];
        let mut second = [[0f32; PAIRS]; 2];
        for (units, slopes) in self.second.iter().zip(&mut second) {
            add::<PAIRS>(
                row_mut(gradient, shape.out),
                slope,
                &units.map(|x| x.max(0.0)),
            );
            *slopes = std::array::from_fn(|i| if units[i] > 0.0 { slope * out[i] } else { 0.0 });
        }
        let [one, other] = &second;
        let sum: [f32; PAIRS] = std::array::from_fn(|i| one[i] + other[i]);
        let rows = rows_mut::<PAIRS>(gradient, shape.given, GLOBALS);
        for (number, row) in self.numbers.iter().zip(rows) {
            add(row, *number, &sum);
        }
        second
    }

    /// Adds to `gradient` the part of the weights at `dense`, by which the
    /// second layer reads these units, and of the first layer's but for the
    /// bitboards, for these slopes in the second layer's; adds the slopes in the
    /// units to `slopes`. A unit out of 0 to 1 has the share `leak` of its slope
    /// when a step would bring it back: without, it learns nothing.
    fn back_units(
        &self,
        values: &[f32],
        (shape, dense): (&Shape, usize),
        second: &[[f32; PAIRS]; 2],
        leak: f32,
        slopes: &mut [[f32; H]; 2],
        gradient: &mut [f32],
    ) {
        let weights = rows::<DENSE>(values, dense, H);
        for side in 0..2 {
            // The slopes in the order of a row's halves.
            let mut both = [0f32; DENSE];
            both[..PAIRS].copy_from_slice(&second[side]);
            both[PAIRS..].copy_from_slice(&second[1 - side]);
            let rows = rows_mut::<DENSE>(gradient, dense, H);
            for (sum, row) in self.first[side].iter().zip(rows) {
                let input = unit(*sum, self.squared);
                if input != 0.0 {
                    add(row, input, &both);
                }
            }
            for ((slope, unit), row) in slopes[side].iter_mut().zip(self.first[side]).zip(weights) {
                if unit > 0.0 && unit < 1.0 {
                    *slope += dot(row, &both) * bend(unit, self.squared);
                } else if leak > 0.0 {
                    let back = dot(row, &both);
                    if (back > 0.0) == (unit >= 1.0) {
                        *slope += leak * back;
                    }
                }
            }
        }
        let sum: [f32; H] = std::array::from_fn(|i| slopes[0][i] + slopes[1][i]);
        let rows = rows_mut::<H>(gradient, shape.numbers, GLOBALS);
        for (number, row) in self.numbers.iter().zip(rows) {
            add(row, *number, &sum);
        }
        add::<H>(row_mut(gradient, shape.base), 1.0, &sum);
    }
}

#[cfg(test)]
mod tests;
