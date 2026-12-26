//! Trains a network: Adam on mini-batches drawn at random, spread over
//! threads.
//!
//! Without teachers, a position learns the score that its search found and,
//! when its game was won or lost, the result. With teachers, it learns the
//! mean of their outputs, which luck blurs less (E222).

use std::path::Path;
use std::sync::{Barrier, Mutex, RwLock};
use std::time::Instant;

use cg_core::rng::Rng;

use crate::net::{accumulate, forward, land_len, with_units, Kind, Shape, Weights, AREAS, BLOCK};
use crate::record::{flag, Record, BYTES, GROUP};

/// The log odds of a win, from the network's output, by game turn from 6 to
/// 14 and after: the slope, the offset, and what blue adds and red loses.
/// Logistic fits of the results of playouts on their search's score (E219).
const ODDS: [[f32; 3]; 9] = [
    [2.78, 0.44, -0.23],
    [2.45, 0.24, -0.20],
    [2.25, 0.04, -0.22],
    [1.99, -0.03, -0.22],
    [1.79, -0.09, -0.21],
    [1.62, -0.10, -0.18],
    [1.45, -0.09, -0.16],
    [1.33, -0.06, -0.12],
    [1.25, -0.14, -0.03],
];
/// The games kept aside to measure the network: those of one search in this
/// many.
const ASIDE: u32 = 25;
/// The most positions kept aside.
const MEASURED: usize = 60_000;

/// How to train.
#[derive(Clone, Debug)]
pub struct Settings {
    pub steps: usize,
    /// Positions a step.
    pub batch: usize,
    /// The step's size at first; it falls along a cosine to `last_rate`.
    pub rate: f32,
    pub last_rate: f32,
    /// The weights lose this share of themselves, times the rate, each step.
    pub decay: f32,
    /// The weights kept are a mean of the last steps': the share of the mean
    /// that each step keeps.
    pub mean: f32,
    /// The weights of the loss of the result and of that of the score, for
    /// the positions of won and lost games.
    pub result: f32,
    pub score: f32,
    /// The same share of the results when networks teach.
    pub beside: f32,
    /// The share of a step's positions that are leaves of searches, when
    /// networks teach.
    pub leaves: f32,
    /// The weight, for leaves, of the loss of how those of one search compare.
    pub apart: f32,
    /// The share of a step's positions that are two plans of one search, one
    /// whose game was won and one whose game was lost.
    pub duels: f32,
    /// The weight, for those, of the loss of telling which one won.
    pub duel: f32,
    /// The share of what the search's scores of the two say, in place of the
    /// results, in what those learn.
    pub scored: f32,
    /// The share of a step's positions drawn among those where the search and the
    /// teachers disagree most, when networks teach.
    pub hard: f32,
    /// The share of its slope that a unit out of 0 to 1 learns by.
    pub leak: f32,
    /// The share of the loss of the land predicted for each area; 0 for none.
    pub land: f32,
    /// How many turns ahead that land is.
    pub ahead: u8,
    pub seed: u64,
    pub threads: usize,
}

impl Default for Settings {
    /// Those of E222's networks.
    fn default() -> Settings {
        Settings {
            steps: 110_000,
            batch: 4096,
            rate: 0.003,
            last_rate: 0.0,
            decay: 1e-4,
            mean: 0.9995,
            result: 3.0,
            score: 0.2,
            beside: 0.0,
            leaves: 0.0,
            apart: 0.0,
            duels: 0.0,
            duel: 0.0,
            scored: 0.0,
            hard: 0.0,
            leak: 0.0,
            land: 0.0,
            ahead: 3,
            seed: 1,
            threads: 1,
        }
    }
}

/// Reads the records of `paths`, in order: all of them, or this share, drawn at
/// random, so that more games fit in the memory. The positions of a playout
/// share its result: half of them teach nearly as much. The leaves of a search
/// stay or go together.
pub fn read(paths: &[impl AsRef<Path>], share: f32) -> Result<Vec<Record>, String> {
    let mut records = Vec::new();
    let mut rng = Rng::new(1);
    let (mut leaves, mut kept) = (0, true);
    for path in paths {
        let name = path.as_ref().display();
        let bytes = std::fs::read(path).map_err(|err| format!("{name}: {err}"))?;
        let (chunks, []) = bytes.as_chunks::<BYTES>() else {
            return Err(format!("{name}: not whole records of {BYTES} bytes"));
        };
        records.extend(chunks.iter().map(Record::read).filter(|record| {
            let leaf = record.flags & flag::LEAF != 0;
            if !leaf || leaves % GROUP == 0 {
                kept = share >= 1.0 || (rng.unit() as f32) < share;
            }
            leaves += usize::from(leaf);
            kept
        }));
    }
    Ok(records)
}

/// The scores of `records` in the network's units, for `later`.
pub fn scores(records: &[Record]) -> Vec<f32> {
    let score = |record: &Record| f32::from(record.score.clamp(-900, 900)) / 100.0;
    records.iter().map(score).collect()
}

/// Mixes each label with those of the later turns of its playout, on the
/// flattened scale: `share` of the next turn's, itself so mixed, for the side to
/// act. What a position leads to is less biased than what its search found, and
/// blurred by less luck than the result (Sutton's TD(lambda), 1988). The label
/// of a position where an HQ can fall, which teachers never learnt, is its
/// search's score.
pub fn later(labels: &mut [f32], records: &[Record], share: f32) {
    let flat = |x: f32| (x / 3.0).tanh();
    let side = |record: &Record| record.flags & flag::BLUE;
    let at = |record: &Record| 2 * u32::from(record.turn) + u32::from(side(record));
    let scores = scores(records);
    let mut next: Option<(&Record, f32)> = None;
    for ((label, record), score) in labels.iter_mut().zip(records).zip(scores).rev() {
        let mut mixed = flat(if record.decided() { score } else { *label });
        // The records of a playout follow each other, from its first turn on.
        if let Some((after, value)) =
            next.filter(|(after, _)| after.start == record.start && at(after) > at(record))
        {
            let value = if side(after) == side(record) {
                value
            } else {
                -value
            };
            mixed = (1.0 - share) * mixed + share * value;
        }
        next = Some((record, mixed));
        *label = 3.0 * mixed.clamp(-0.9999, 0.9999).atanh();
    }
}

/// How many network units a point of the search's score is worth to the teachers
/// (least squares), over the positions that neither calls won.
pub fn unit(aims: &[f32], records: &[Record]) -> f32 {
    let (mut both, mut own) = (0.0, 0.0);
    for (&aim, record) in aims.iter().zip(records) {
        let score = f64::from(record.score);
        if !record.decided() && record.flags & flag::LEAF == 0 && score.abs() < 300.0 {
            both += f64::from(aim) * score;
            own += score * score;
        }
    }
    (both / f64::max(own, 1.0)) as f32
}

/// Mixes the share `told` of the search's score into each of the teachers' means;
/// gives how far apart the two were, as chances to win. The scores of positions
/// where an HQ can fall, which the network does not learn, are left out: 0.
pub fn told(aims: &mut [f32], records: &[Record], told: f32) -> Vec<f32> {
    let unit = unit(aims, records);
    let chance = |z: f32| 1.0 / (1.0 + (-2.0 * z).exp());
    let mix = |(aim, record): (&mut f32, &Record)| {
        if record.decided() || record.flags & flag::LEAF != 0 {
            return 0.0;
        }
        let score = unit * f32::from(record.score.clamp(-900, 900));
        let apart = (chance(score) - chance(*aim)).abs();
        *aim += told * (score - *aim);
        apart
    };
    aims.iter_mut().zip(records).map(mix).collect()
}

/// The fifth of `among` whose entries of `apart` are the largest.
fn hardest(among: &[u32], apart: &[f32]) -> Vec<u32> {
    let mut some = among.to_vec();
    let count = some.len().div_ceil(5);
    some.select_nth_unstable_by(count - 1, |&a, &b| {
        apart[b as usize].total_cmp(&apart[a as usize])
    });
    some.truncate(count);
    some.sort_unstable();
    some
}

/// The cells of the area `area`, three rows and three columns.
const fn area(area: usize) -> [u64; 3] {
    let mut cells = [0; 3];
    let mut i = 0;
    while i < 9 {
        let (y, x) = (area / 4 * 3 + i / 3, area % 4 * 3 + i % 3);
        cells[y / 4] |= 1 << (12 * (y % 4) + x);
        i += 1;
    }
    cells
}

/// What the side to act gains less what the other gains, as a share of each
/// area, from the record `at` to the last one of its playout with the same side
/// to act within `ahead` turns; none when there is no such record.
pub fn land_after(records: &[Record], at: usize, ahead: u8) -> Option<[f32; AREAS]> {
    let now = &records[at];
    let side = now.flags & flag::BLUE;
    // A playout has two records a turn at most, from its first turn on.
    let last = records[at + 1..]
        .iter()
        .take(2 * usize::from(ahead))
        .take_while(|next| {
            next.start == now.start && next.turn >= now.turn && next.turn - now.turn <= ahead
        })
        .filter(|next| next.turn > now.turn && next.flags & flag::BLUE == side)
        .last()?;
    let held = |record: &Record, area: [u64; 3]| {
        let boards = record.boards();
        let count = |board: [u64; 3]| -> i32 {
            (0..3)
                .map(|i| (board[i] & area[i]).count_ones() as i32)
                .sum()
        };
        count(boards[2]) - count(boards[3])
    };
    Some(std::array::from_fn(|i| {
        let cells = area(i);
        (held(last, cells) - held(now, cells)) as f32 / 9.0
    }))
}

/// The mean output of `teachers` for each record.
pub fn taught(records: &[Record], teachers: &[Weights], threads: usize) -> Vec<f32> {
    let mut out = vec![0.0; records.len()];
    let size = records.len().div_ceil(threads.max(1)).max(1);
    std::thread::scope(|scope| {
        for (records, out) in records.chunks(size).zip(out.chunks_mut(size)) {
            scope.spawn(move || {
                for (record, out) in records.iter().zip(out) {
                    let sum: f32 = teachers.iter().map(|net| net.output(record)).sum();
                    *out = sum / teachers.len() as f32;
                }
            });
        }
    });
    out
}

/// The loss of the output `z` against the result (1 won, 0 lost), and its
/// slope, `z` being the log odds.
fn cross_entropy(z: f32, won: f32) -> (f32, f32) {
    let value = z.max(0.0) - z * won + (-z.abs()).exp().ln_1p();
    (value, 1.0 / (1.0 + (-z).exp()) - won)
}

/// The loss of the score of a position, in units of 300 points that flatten
/// out, and its slope. The score is learnt as 100 points a unit of output,
/// while the bot reads 80 (as E222's networks were made).
fn score_loss(z: f32, record: &Record) -> (f32, f32) {
    let flat = |x: f32| (x / 3.0).tanh();
    let off = flat(z) - flat(f32::from(record.score.clamp(-900, 900)) / 100.0);
    (10.0 * off * off, 20.0 * off * (1.0 - flat(z).powi(2)) / 3.0)
}

/// The loss of the output `z` against the result of `record`'s game, and its
/// slope; none when it was a draw.
fn result_loss(z: f32, record: &Record) -> Option<(f32, f32)> {
    if record.result == 0 {
        return None;
    }
    let [k, offset, blue] = ODDS[usize::from(record.turn).saturating_sub(6).min(8)];
    let seat = if record.flags & flag::BLUE != 0 {
        blue
    } else {
        -blue
    };
    let won = if record.result > 0 { 1.0 } else { 0.0 };
    let (lost, steep) = cross_entropy(k * z + offset + seat, won);
    Some((lost, k * steep))
}

/// The loss of the output `z` for `record`, and its slope.
fn loss(z: f32, record: &Record, settings: &Settings) -> (f32, f32) {
    if record.decided() {
        return (0.0, 0.0);
    }
    let (value, slope) = score_loss(z, record);
    match result_loss(z, record) {
        None => (value, slope),
        Some((lost, steep)) => (
            settings.score * value + settings.result * lost,
            settings.score * slope + settings.result * steep,
        ),
    }
}

/// The loss of the output `z` against the teachers' mean `aim`, with `beside`
/// times that of the result, and its slope.
fn taught_loss(z: f32, record: &Record, aim: f32, beside: f32) -> (f32, f32) {
    if record.decided() {
        return (0.0, 0.0);
    }
    let off = z - aim;
    let (value, slope) = if off.abs() < 1.0 {
        (off * off / 2.0, off)
    } else {
        (off.abs() - 0.5, off.signum())
    };
    let (lost, steep) = result_loss(z, record).unwrap_or_default();
    (value + beside * lost, slope + beside * steep)
}

/// Adds to the losses of `block`, groups of leaves of one search each, that of
/// how those of a group compare: `share` times half the square of what each is
/// off its aim, for one of the sides, less the group's mean. A search only
/// compares its leaves, so what they are all off by does not matter to it.
fn compare(
    losses: &mut [(f32, f32); BLOCK],
    block: &[&Record; BLOCK],
    (outs, aims): (&[f32; BLOCK], &[f32; BLOCK]),
    share: f32,
) {
    for from in (0..BLOCK).step_by(GROUP) {
        let sign = |i: usize| {
            if block[i].flags & flag::BLUE == 0 {
                1.0
            } else {
                -1.0
            }
        };
        let off = |i: usize| sign(i) * (outs[i] - aims[i]);
        let mean = (from..from + GROUP).map(off).sum::<f32>() / GROUP as f32;
        for (i, loss) in losses.iter_mut().enumerate().skip(from).take(GROUP) {
            let apart = off(i) - mean;
            loss.0 += share * apart * apart / 2.0;
            loss.1 += share * apart * sign(i);
        }
    }
}

/// What the plans of one search led to: the first positions of the games won by
/// the side to act, and those of the games it lost.
type Duel = [Vec<u32>; 2];

/// The searches whose plans led to both, by the index of their records, among
/// those trained on.
fn duels(records: &[Record], train: &[u32]) -> Vec<Duel> {
    let mut duels = Vec::new();
    // The games of a search follow each other.
    let same = |a: &u32, b: &u32| records[*a as usize].start == records[*b as usize].start;
    for search in train.chunk_by(same) {
        let first = |i: &&u32| records[**i as usize].turn;
        let Some(turn) = search.iter().map(|i| first(&i)).min() else {
            continue;
        };
        let ended = |sign: i8| -> Vec<u32> {
            let these = |i: &&u32| {
                let record = &records[**i as usize];
                first(i) == turn && record.result == sign && !record.decided()
            };
            search.iter().filter(these).copied().collect()
        };
        let duel = [ended(1), ended(-1)];
        if duel.iter().all(|games| !games.is_empty()) {
            duels.push(duel);
        }
    }
    duels
}

/// Adds to the losses of `block`, pairs of a plan that won and one that lost,
/// `share` times that of telling them apart by the outputs `outs`: the first
/// one won, for `1 - scored`, and for the rest it is as likely better as the
/// search's scores of the two say.
fn oppose(
    losses: &mut [(f32, f32); BLOCK],
    block: &[&Record; BLOCK],
    outs: &[f32; BLOCK],
    (share, scored): (f32, f32),
) {
    let flat = |record: &Record| 3.0 * (f32::from(record.score) / 300.0).tanh();
    for won in (0..BLOCK).step_by(2) {
        let [k, ..] = ODDS[usize::from(block[won].turn).saturating_sub(6).min(8)];
        let better = k * (flat(block[won]) - flat(block[won + 1]));
        let aim = 1.0 - scored + scored / (1.0 + (-better).exp());
        let (lost, steep) = cross_entropy(k * (outs[won] - outs[won + 1]), aim);
        losses[won].0 += share * lost;
        losses[won].1 += share * k * steep;
        losses[won + 1].1 -= share * k * steep;
    }
}

/// How a network does on the positions kept aside.
#[derive(Clone, Copy, Debug, Default)]
pub struct Measure {
    /// The mean loss of the score (lower is better).
    pub score: f64,
    /// The mean cross-entropy of the results of won and lost games.
    pub result: f64,
    /// The root mean square distance to the teachers' mean, in points.
    pub from_teachers: Option<f64>,
}

impl std::fmt::Display for Measure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "score {:.4} result {:.4}", self.score, self.result)?;
        if let Some(points) = self.from_teachers {
            write!(f, " from the teachers {points:.2} points")?;
        }
        Ok(())
    }
}

/// The records of games trained on and those kept aside to measure the
/// network, by their index.
fn split(records: &[Record]) -> (Vec<u32>, Vec<u32>) {
    let (mut aside, train): (Vec<u32>, Vec<u32>) = (0..records.len() as u32)
        .filter(|&i| records[i as usize].flags & flag::LEAF == 0)
        .partition(|&i| records[i as usize].start.is_multiple_of(ASIDE));
    let mut rng = Rng::new(0);
    rng.shuffle(&mut aside);
    aside.truncate(MEASURED);
    (train, aside)
}

/// The index of the first of each search's leaves, which files hold in whole
/// groups.
fn groups(records: &[Record]) -> Result<Vec<u32>, String> {
    let mut groups = Vec::new();
    let mut at = 0;
    while at < records.len() {
        if records[at].flags & flag::LEAF == 0 {
            at += 1;
            continue;
        }
        let group = records.get(at..at + GROUP).unwrap_or_default();
        let whole = |leaf: &Record| {
            leaf.flags & flag::LEAF != 0 && leaf.start == records[at].start && !leaf.decided()
        };
        if group.is_empty() || !group.iter().all(whole) {
            return Err(format!("record {at}: not {GROUP} leaves of one search"));
        }
        groups.push(at as u32);
        at += GROUP;
    }
    Ok(groups)
}

fn measure(
    weights: &[f32],
    (units, kind): (usize, Kind),
    records: &[Record],
    aims: Option<&[f32]>,
    aside: &[u32],
    threads: usize,
) -> Measure {
    let sums = Mutex::new([0f64; 5]);
    std::thread::scope(|scope| {
        for part in aside.chunks(aside.len().div_ceil(threads).max(1)) {
            let sums = &sums;
            scope.spawn(move || {
                let mut mine = [0f64; 5];
                for &i in part {
                    let record = &records[i as usize];
                    if record.decided() {
                        continue;
                    }
                    let z = with_units!(units, H => forward::<H>(weights, kind, record).out);
                    mine[0] += 1.0;
                    mine[1] += f64::from(score_loss(z, record).0);
                    if record.result != 0 {
                        let won = if record.result > 0 { 1.0 } else { 0.0 };
                        mine[2] += 1.0;
                        mine[3] += f64::from(cross_entropy(2.0 * z, won).0);
                    }
                    if let Some(aims) = aims {
                        mine[4] += f64::from(z - aims[i as usize]).powi(2);
                    }
                }
                let mut sums = sums.lock().expect("a measuring thread panicked");
                for (sum, mine) in sums.iter_mut().zip(mine) {
                    *sum += mine;
                }
            });
        }
    });
    let [count, score, played, result, off] = sums.into_inner().expect("a thread panicked");
    Measure {
        score: score / count.max(1.0),
        result: result / played.max(1.0),
        from_teachers: aims.map(|_| (off / count.max(1.0)).sqrt() * 80.0),
    }
}

/// Trains `weights` on `records`, toward `aims` (the teachers' means) when
/// there are any, `apart` saying how far off each the search was ([`told`]); gives
/// a line of progress to `say` five times. The result
/// depends on the number of threads, which each draw their share of a batch,
/// not on their timing.
pub fn train(
    mut weights: Weights,
    records: &[Record],
    aims: Option<&[f32]>,
    apart: &[f32],
    settings: &Settings,
    mut say: impl FnMut(&str),
) -> Result<(Weights, Measure), String> {
    let (units, kind) = (weights.units, weights.kind);
    let size = Shape::of(units / 2, kind).len;
    // The weights that predict the land start at 0 and are dropped at the end.
    let predicts = settings.land > 0.0;
    let count = size + if predicts { land_len(units / 2) } else { 0 };
    weights.values.resize(count, 0.0);
    let (train, aside) = split(records);
    if train.is_empty() || aside.is_empty() {
        return Err("too few positions".to_string());
    }
    // The first leaf of each search.
    let groups = groups(records)?;
    if settings.leaves > 0.0 && (groups.is_empty() || aims.is_none()) {
        return Err("leaves to learn need some, and teachers".to_string());
    }
    say(&format!(
        "{} positions to train on, {} searches' leaves, {} kept aside, {units} units, {size} weights",
        train.len(),
        groups.len(),
        aside.len()
    ));
    let hard = if settings.hard > 0.0 {
        if apart.len() != records.len() {
            return Err("hard positions need teachers to disagree with".to_string());
        }
        let hard = hardest(&train, apart);
        let least = hard.iter().map(|&i| apart[i as usize]).fold(1.0, f32::min);
        say(&format!(
            "{} positions where search and teachers are {:.1}% of a win apart or more",
            hard.len(),
            100.0 * least
        ));
        hard
    } else {
        Vec::new()
    };
    let duels = if settings.duels > 0.0 {
        duels(records, &train)
    } else {
        Vec::new()
    };
    if settings.duels > 0.0 {
        if duels.is_empty() || settings.leaves > 0.0 {
            return Err("duels need searches with games won and lost, and no leaves".to_string());
        }
        say(&format!("{} searches with games won and lost", duels.len()));
    }
    let threads = settings.threads.max(1);
    let blocks = settings.batch.div_ceil(threads * BLOCK).max(1);
    let batch = blocks * threads * BLOCK;
    let measured = |values: &[f32]| measure(values, (units, kind), records, aims, &aside, threads);
    let clock = Instant::now();
    let mut mean = weights.values.clone();
    let mut adam = Adam::new(count);
    let shared = RwLock::new(std::mem::take(&mut weights.values));
    let gradients: Vec<Mutex<(Vec<f32>, f32)>> = (0..threads)
        .map(|_| Mutex::new((vec![0.0; count], 0.0)))
        .collect();
    let gate = Barrier::new(threads + 1);
    std::thread::scope(|scope| {
        for (thread, gradient) in gradients.iter().enumerate() {
            let (shared, gate, train, groups) = (&shared, &gate, &train, &groups);
            let (duels, hard) = (&duels, &hard);
            scope.spawn(move || {
                let seed = settings.seed.wrapping_mul(1_000_003) + thread as u64;
                let mut rng = Rng::new(seed);
                for _ in 0..settings.steps {
                    gate.wait();
                    {
                        let values = shared.read().expect("the main thread panicked");
                        let mut own = gradient.lock().expect("the main thread panicked");
                        let (gradient, total) = &mut *own;
                        gradient.fill(0.0);
                        *total = 0.0;
                        for block in 0..blocks {
                            // Whole blocks of leaves, evenly among the others.
                            let before = |block: usize| (block as f32 * settings.leaves) as usize;
                            let leaves = before(block + 1) > before(block);
                            let fought = |block: usize| (block as f32 * settings.duels) as usize;
                            let duel = fought(block + 1) > fought(block);
                            let mut drawn = [0; BLOCK];
                            if leaves {
                                for part in drawn.chunks_mut(GROUP) {
                                    let first = groups[rng.below(groups.len() as u64) as usize];
                                    for (i, drawn) in part.iter_mut().enumerate() {
                                        *drawn = first as usize + i;
                                    }
                                }
                            } else if duel {
                                for part in drawn.chunks_mut(2) {
                                    let of = &duels[rng.below(duels.len() as u64) as usize];
                                    for (games, drawn) in of.iter().zip(part) {
                                        *drawn =
                                            games[rng.below(games.len() as u64) as usize] as usize;
                                    }
                                }
                            } else {
                                drawn.fill_with(|| {
                                    let hard_one = settings.hard > 0.0
                                        && (rng.unit() as f32) < settings.hard;
                                    let from = if hard_one { hard } else { train };
                                    from[rng.below(from.len() as u64) as usize] as usize
                                });
                            }
                            let some = drawn.map(|i| &records[i]);
                            let judge = |outs: &[f32; BLOCK]| {
                                let Some(aims) = aims else {
                                    let mut losses =
                                        std::array::from_fn(|i| loss(outs[i], some[i], settings));
                                    if duel {
                                        oppose(&mut losses, &some, outs, (settings.duel, settings.scored));
                                    }
                                    return losses;
                                };
                                let aims = drawn.map(|i| aims[i]);
                                let mut losses = std::array::from_fn(|i| {
                                    taught_loss(outs[i], some[i], aims[i], settings.beside)
                                });
                                if duel {
                                    oppose(&mut losses, &some, outs, (settings.duel, settings.scored));
                                }
                                if leaves {
                                    compare(&mut losses, &some, (outs, &aims), settings.apart);
                                }
                                losses
                            };
                            let land = |i: usize| {
                                let aims = if predicts {
                                    land_after(records, drawn[i], settings.ahead)
                                } else {
                                    None
                                };
                                aims.map(|aims| (aims, settings.land))
                            };
                            *total += with_units!(units, H => accumulate::<H>((&values, kind), &some, judge, land, gradient, settings.leak));
                        }
                    }
                    gate.wait();
                }
            });
        }
        let mut average = 0.0;
        for step in 0..settings.steps {
            gate.wait();
            gate.wait();
            let mut values = shared.write().expect("a training thread panicked");
            let mut parts: Vec<_> = gradients
                .iter()
                .map(|part| part.lock().expect("a training thread panicked"))
                .collect();
            let (first, rest) = parts.split_first_mut().expect("a thread at least");
            for part in rest {
                for (sum, value) in first.0.iter_mut().zip(&part.0) {
                    *sum += value;
                }
                first.1 += part.1;
            }
            let seen = first.1 / batch as f32;
            average = if step == 0 {
                seen
            } else {
                0.995 * average + 0.005 * seen
            };
            let turn = std::f32::consts::PI * step as f32 / settings.steps as f32;
            let fall = 0.5 * (1.0 + turn.cos());
            let rate = settings.last_rate + (settings.rate - settings.last_rate) * fall;
            adam.step(&mut values, &first.0, batch as f32, rate, settings.decay);
            // Less at first, so that a short training forgets its random start.
            let keep = settings
                .mean
                .min((step as f32 + 1.0) / (step as f32 + 10.0));
            for (mean, value) in mean.iter_mut().zip(values.iter()) {
                *mean = keep * *mean + (1.0 - keep) * value;
            }
            if (step + 1).is_multiple_of((settings.steps / 5).max(1)) {
                say(&format!(
                    "step {} after {:.0} s: loss {average:.4}, aside {}",
                    step + 1,
                    clock.elapsed().as_secs_f32(),
                    measured(&values)
                ));
            }
        }
    });
    let measure = measured(&mean);
    mean.truncate(size);
    weights.values = mean;
    Ok((weights, measure))
}

/// Adam's moments (Kingma and Ba, 2015), with the decay of the weights apart
/// (Loshchilov and Hutter, 2019).
struct Adam {
    first: Vec<f32>,
    second: Vec<f32>,
    steps: i32,
}

impl Adam {
    fn new(count: usize) -> Adam {
        Adam {
            first: vec![0.0; count],
            second: vec![0.0; count],
            steps: 0,
        }
    }

    /// One step down the gradient `sum / batch`.
    fn step(&mut self, values: &mut [f32], sum: &[f32], batch: f32, rate: f32, decay: f32) {
        self.steps += 1;
        let first = 1.0 / (1.0 - 0.9f32.powi(self.steps));
        let second = 1.0 / (1.0 - 0.999f32.powi(self.steps));
        let moments = self.first.iter_mut().zip(&mut self.second);
        for ((value, sum), (m, v)) in values.iter_mut().zip(sum).zip(moments) {
            let slope = sum / batch;
            *m = 0.9 * *m + 0.1 * slope;
            *v = 0.999 * *v + 0.001 * slope * slope;
            *value -= rate * (*m * first / ((*v * second).sqrt() + 1e-8) + decay * *value);
        }
    }
}

#[cfg(test)]
mod tests;
