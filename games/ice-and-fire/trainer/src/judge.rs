//! What a network's win chances are worth, beyond its loss: how much of the
//! doubt about the winner they lift, whether they are as sure as they should be,
//! how they rank positions, and how many units work.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Mutex;

use crate::fit::{cross_entropy, odds as odds_of};
use crate::net::{forward, with_units, Weights};
use crate::record::{flag, Record};

/// The first turn of each phase that is told apart.
pub const PHASES: [u8; 4] = [0, 7, 13, 21];
/// The log odds are counted by this many steps of 1 / [`FINE`] on each side of 0.
const HALF: usize = 1200;
const FINE: f32 = 100.0;
/// The calibration error compares win chances and results in this many groups.
const GROUPS: usize = 20;

/// Won and lost games by the log odds that were given to them.
#[derive(Clone)]
pub struct Tally {
    counts: Vec<[f64; 2]>,
    /// The sums of the cross-entropy, of the chance and of the search's, of
    /// their squares, and of their product.
    sums: [f64; 6],
}

impl Default for Tally {
    fn default() -> Tally {
        Tally {
            counts: vec![[0.0; 2]; 2 * HALF + 1],
            sums: [0.0; 6],
        }
    }
}

fn chance(odds: f64) -> f64 {
    1.0 / (1.0 + (-odds).exp())
}

/// The log odds that the score of `record`'s search stands for.
pub fn searched(record: &Record) -> f32 {
    odds_of(f32::from(record.score.clamp(-900, 900)) / 100.0, record).0
}

impl Tally {
    /// Adds a game's result, the log odds given to it, and its search's.
    pub fn add(&mut self, odds: f32, won: bool, search: f32) {
        let at = (odds * FINE).round().clamp(-(HALF as f32), HALF as f32) as i32 + HALF as i32;
        self.counts[at as usize][usize::from(won)] += 1.0;
        let loss = cross_entropy(odds, if won { 1.0 } else { 0.0 }).0;
        let (own, other) = (chance(f64::from(odds)), chance(f64::from(search)));
        let new = [
            f64::from(loss),
            own,
            other,
            own * own,
            other * other,
            own * other,
        ];
        for (sum, new) in self.sums.iter_mut().zip(new) {
            *sum += new;
        }
    }

    fn join(&mut self, other: &Tally) {
        for (own, other) in self.counts.iter_mut().zip(&other.counts) {
            own[0] += other[0];
            own[1] += other[1];
        }
        for (own, other) in self.sums.iter_mut().zip(other.sums) {
            *own += other;
        }
    }

    /// The log odds of each step, with the games lost and won there.
    fn steps(&self) -> impl DoubleEndedIterator<Item = (f64, f64, f64)> + '_ {
        let odds = |at: usize| (at as f64 - HALF as f64) / f64::from(FINE);
        let counts = self.counts.iter().enumerate();
        counts.map(move |(at, [lost, won])| (odds(at), *lost, *won))
    }

    /// The offset and the slope that make the log odds fit the results best
    /// (Newton's method on the logistic loss).
    fn best_line(&self) -> (f64, f64) {
        let (mut a, mut b) = (0.0, 0.0);
        for _ in 0..20 {
            let mut slope = [0.0; 2];
            let mut bend = [1e-9, 0.0, 1e-9];
            for (odds, lost, won) in self.steps() {
                let (p, n) = (chance(a + b * odds), lost + won);
                let off = n * p - won;
                slope[0] += off;
                slope[1] += off * odds;
                let weight = n * p * (1.0 - p);
                bend[0] += weight;
                bend[1] += weight * odds;
                bend[2] += weight * odds * odds;
            }
            let det = bend[0] * bend[2] - bend[1] * bend[1];
            a -= (bend[2] * slope[0] - bend[1] * slope[1]) / det;
            b -= (bend[0] * slope[1] - bend[1] * slope[0]) / det;
        }
        (a, b)
    }

    pub fn quality(&self) -> Quality {
        let games: f64 = self.counts.iter().flatten().sum();
        let mut quality = Quality {
            games,
            loss: self.sums[0] / games,
            ..Quality::default()
        };
        let (a, b) = self.best_line();
        quality.slope = b;
        let mut groups = [[0.0; 3]; GROUPS];
        // The games lost with lower odds so far, for the ranking.
        let (mut below, mut ranked) = (0.0, 0.0);
        for (odds, lost, won) in self.steps() {
            let (p, n) = (chance(odds), lost + won);
            if n == 0.0 {
                continue;
            }
            let log = |p: f64| p.max(1e-12).ln();
            quality.entropy -= n * (p * log(p) + (1.0 - p) * log(1.0 - p));
            quality.brier += lost * p * p + won * (1.0 - p) * (1.0 - p);
            quality.right += match odds.total_cmp(&0.0) {
                std::cmp::Ordering::Less => lost,
                std::cmp::Ordering::Equal => n / 2.0,
                std::cmp::Ordering::Greater => won,
            };
            let q = chance(a + b * odds);
            quality.fitted -= won * log(q) + lost * log(1.0 - q);
            let group = &mut groups[((p * GROUPS as f64) as usize).min(GROUPS - 1)];
            group[0] += n * p;
            group[1] += won;
            ranked += won * (below + lost / 2.0);
            below += lost;
        }
        for value in [
            &mut quality.entropy,
            &mut quality.brier,
            &mut quality.right,
            &mut quality.fitted,
        ] {
            *value /= games;
        }
        quality.ranks = ranked / (below * (games - below)).max(1.0);
        let off = groups.iter().map(|[said, won, _]| (said - won).abs());
        quality.off = off.sum::<f64>() / games;
        let [_, x, y, xx, yy, xy] = self.sums.map(|sum| sum / games);
        quality.search = (xy - x * y) / ((xx - x * x) * (yy - y * y)).sqrt().max(1e-12);
        quality
    }
}

/// What [`Tally`] says, a mean over the games won and lost.
#[derive(Clone, Copy, Debug, Default)]
pub struct Quality {
    pub games: f64,
    /// The cross-entropy of the results, in nats: `ln 2` for a coin's toss.
    pub loss: f64,
    /// The entropy of the win chances, the loss to expect if they were exact:
    /// a loss above it means too sure, below it not sure enough.
    pub entropy: f64,
    /// The loss once the log odds are multiplied by `slope` (and moved), the
    /// best line there is: what is left is not a matter of scale.
    pub fitted: f64,
    pub slope: f64,
    /// The mean gap between chances and results, by groups of close chances.
    pub off: f64,
    /// The mean square of the gap between a chance and the result.
    pub brier: f64,
    /// The share of games whose winner was the one said.
    pub right: f64,
    /// How often a won game was given better odds than a lost one.
    pub ranks: f64,
    /// The correlation with the chances that the searches gave.
    pub search: f64,
}

impl Quality {
    pub const HEAD: &str =
        "| Positions | Loss | Own entropy | Doubt lifted | Loss if rescaled | Slope | Calibration error | Brier | Winner right | Ranking | With the search |";
}

impl fmt::Display for Quality {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "| {:.0} | {:.4} | {:.4} | {:.1}% | {:.4} | {:.2} | {:.2}% | {:.4} | {:.1}% | {:.4} | {:.3} |",
            self.games,
            self.loss,
            self.entropy,
            100.0 * (1.0 - self.loss / std::f64::consts::LN_2),
            self.fitted,
            self.slope,
            100.0 * self.off,
            self.brier,
            100.0 * self.right,
            self.ranks,
            self.search
        )
    }
}

/// A network's [`Tally`] in each of [`PHASES`], and for each unit of its first
/// layer the positions where it was between 0 and 1, and those where it was 1.
#[derive(Clone, Default)]
pub struct Judged {
    pub phases: [Tally; PHASES.len()],
    pub units: Vec<[u32; 2]>,
    pub seen: u32,
    /// The pairs of [`Judged::close`] in the right order, and all.
    duels: [f64; 2],
}

/// The phase of a turn.
pub fn phase(turn: u8) -> usize {
    PHASES.iter().filter(|&&first| turn >= first).count() - 1
}

impl Judged {
    /// All phases together.
    pub fn whole(&self) -> Tally {
        let mut whole = Tally::default();
        self.phases.iter().for_each(|phase| whole.join(phase));
        whole
    }

    /// The shares of the units that are between 0 and 1 in more than one position
    /// in a hundred, that are 1 in some and else 0, and that are never above 0;
    /// then the mean share of the units between 0 and 1.
    pub fn working(&self) -> [f64; 4] {
        let seen = f64::from(self.seen.max(1));
        let mut out = [0.0; 4];
        for [between, full] in self.units.iter().map(|unit| unit.map(f64::from)) {
            let kind = if between > 0.01 * seen {
                0
            } else if full + between > 0.0 {
                1
            } else {
                2
            };
            out[kind] += 1.0;
            out[3] += between / seen;
        }
        out.map(|sum| sum / self.units.len().max(1) as f64)
    }

    /// Adds what `net` says of `records`, of those of won and lost games.
    pub fn read(&mut self, net: &Weights, records: &[Record], threads: usize) {
        self.units.resize(net.units, [0; 2]);
        let units = Mutex::new(&mut self.units);
        let mut odds = vec![0.0; records.len()];
        let size = records.len().div_ceil(threads).max(1);
        std::thread::scope(|scope| {
            for (part, odds) in records.chunks(size).zip(odds.chunks_mut(size)) {
                let units = &units;
                scope.spawn(move || {
                    let mut mine = vec![[0; 2]; net.units];
                    for (record, said) in part.iter().zip(odds).filter(|(r, _)| played(r)) {
                        let out = with_units!(net.units, H => {
                            let pass = forward::<H>(&net.values, net.kind, record);
                            for (count, unit) in mine.iter_mut().zip(pass.clipped()) {
                                count[0] += u32::from(unit > 0.0 && unit < 1.0);
                                count[1] += u32::from(unit >= 1.0);
                            }
                            pass.out
                        });
                        *said = odds_of(out + record.formula(), record).0;
                    }
                    let mut units = units.lock().expect("a judging thread panicked");
                    for (own, mine) in units.as_flattened_mut().iter_mut().zip(mine.as_flattened())
                    {
                        *own += mine;
                    }
                });
            }
        });
        self.add(records, &odds);
    }

    /// Adds the log odds given to `records`.
    pub fn add(&mut self, records: &[Record], odds: &[f32]) {
        let mut close: BTreeMap<_, [Vec<f32>; 2]> = BTreeMap::new();
        for (record, &said) in records.iter().zip(odds).filter(|(r, _)| played(r)) {
            let won = record.result > 0;
            self.seen += 1;
            self.phases[phase(record.turn)].add(said, won, searched(record));
            let blue = record.flags & flag::BLUE;
            let same = close.entry((record.start, record.turn, blue)).or_default();
            same[usize::from(won)].push(said);
        }
        for [lost, won] in close.into_values() {
            for won in &won {
                self.duels[1] += lost.len() as f64;
                let below =
                    |lost: &f32| 0.5 * f64::from(u8::from(lost < won) + u8::from(lost <= won));
                self.duels[0] += lost.iter().map(below).sum::<f64>();
            }
        }
    }

    /// How often a position that won was given better odds than one that lost, of
    /// the same turn and side, in games that began with the same search: they are
    /// close, as the plans are that a search compares.
    pub fn close(&self) -> f64 {
        self.duels[0] / self.duels[1].max(1.0)
    }
}

/// Whether a position is judged on.
fn played(record: &Record) -> bool {
    !record.decided() && record.result != 0
}

#[cfg(test)]
mod tests;
