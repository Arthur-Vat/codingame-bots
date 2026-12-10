//! Stratified, seeded drawing of the positions a pick page shows.
//!
//! Bias controls enforced here:
//!
//! - equal quotas over the product of the balanced axes' values present (the
//!   remainder goes to cells chosen by the seeded stream, not by name);
//! - at most `max_per_game` positions per game (1 by default), with the cells
//!   served in a seeded order so that no cell gets the first choice of games;
//! - an optional miss:reach ratio, from the reference release's `reach`: the
//!   total number of misses is round(count * m / (m + r)), and each cell's
//!   share of it goes by largest remainder (ties in the seeded cell order), so
//!   small cells do not drift; a cell that lacks candidates of one kind takes
//!   the other (then unknown `reach`), and says so in `fallback`;
//! - one split side only (`Params::split`), so that the held-out third can
//!   stay unseen while rules are tuned;
//! - a seeded presentation order, and unannounced repeats ([`repeats`]) to
//!   measure the labeller's own consistency.
//!
//! The same candidates (in any order), parameters and stream give the same
//! result. Shortfalls are reported, never hidden.

use crate::rng::{shuffle, SplitMix64};
use crate::split::Split;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A position that may be drawn.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Candidate {
    pub pid: String,
    pub game: u64,
    pub split: Split,
    /// Axis name to value, for example `"phase" -> "early"`.
    pub strata: BTreeMap<String, String>,
    /// Does the reference release reach the leading proposal? `None`: unknown.
    pub reach: Option<bool>,
}

/// What to draw.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Params {
    pub count: usize,
    /// Axes whose value combinations get equal quotas. A candidate without
    /// the axis has the value `""`.
    pub balanced_axes: Vec<String>,
    pub max_per_game: usize,
    /// Miss:reach, for example `(2, 1)`, applied within each cell.
    pub ratio: Option<(u32, u32)>,
    /// Only candidates of this side; `None` takes both.
    pub split: Option<Split>,
}

impl Params {
    pub fn new(count: usize) -> Self {
        Self {
            count,
            balanced_axes: Vec::new(),
            max_per_game: 1,
            ratio: None,
            split: None,
        }
    }
}

/// What one cell (a combination of the balanced axes' values) gave.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CellReport {
    pub key: Vec<String>,
    pub quota: usize,
    /// Candidates of the cell after the split filter.
    pub available: usize,
    pub chosen: usize,
    pub chosen_miss: usize,
    pub chosen_reach: usize,
    /// The cell's share of the miss quota (0 when no ratio is set).
    pub miss_quota: usize,
    /// Positions drawn from the other pool, or with unknown `reach`, because
    /// the cell lacked candidates of the kind its quota asked for.
    pub fallback: usize,
    pub shortfall: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DrawReport {
    /// In order of cell key.
    pub cells: Vec<CellReport>,
    /// Positions drawn whose `reach` is `Some(false)` (a miss), over all cells;
    /// counted whether or not a ratio is set.
    pub total_miss: usize,
    /// Positions drawn whose `reach` is `Some(true)`.
    pub total_reach: usize,
    /// Sum of the cells' shortfalls: `count` minus what was drawn.
    pub shortfall: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draw {
    /// Pids in presentation order.
    pub chosen: Vec<String>,
    pub report: DrawReport,
}

fn take(
    pool: &[&Candidate],
    want: usize,
    games: &mut BTreeMap<u64, usize>,
    max_per_game: usize,
    out: &mut Vec<String>,
) -> usize {
    let mut got = 0;
    for c in pool {
        if got == want {
            break;
        }
        let used = games.entry(c.game).or_insert(0);
        if *used < max_per_game {
            *used += 1;
            out.push(c.pid.clone());
            got += 1;
        }
    }
    got
}

/// Draws `params.count` positions, or fewer with the shortfall reported.
pub fn draw(candidates: &[Candidate], params: &Params, rng: &mut SplitMix64) -> Draw {
    let mut sorted: Vec<&Candidate> = candidates
        .iter()
        .filter(|c| params.split.is_none_or(|s| c.split == s))
        .collect();
    sorted.sort_by(|a, b| a.pid.cmp(&b.pid));
    let mut cells: BTreeMap<Vec<String>, Vec<&Candidate>> = BTreeMap::new();
    for c in sorted {
        let key = params
            .balanced_axes
            .iter()
            .map(|a| c.strata.get(a).cloned().unwrap_or_default())
            .collect();
        cells.entry(key).or_default().push(c);
    }
    let keys: Vec<Vec<String>> = cells.keys().cloned().collect();
    let n = keys.len();
    let mut order: Vec<usize> = (0..n).collect();
    shuffle(&mut order, rng);
    let mut quotas = vec![0usize; n];
    if n > 0 {
        for (rank, &cell) in order.iter().enumerate() {
            quotas[cell] = params.count / n + usize::from(rank < params.count % n);
        }
    }
    let ratio = params.ratio.filter(|&(m, r)| m + r > 0);
    // Total miss count: round(count * m / (m + r)), half up; each cell's share
    // by largest remainder, ties in the seeded cell order.
    let mut miss_quotas = vec![0usize; n];
    if let Some((m, r)) = ratio {
        if params.count > 0 {
            let total = u64::from(m) + u64::from(r);
            let miss_total =
                ((2 * params.count as u64 * u64::from(m) + total) / (2 * total)) as usize;
            let mut rems: Vec<(usize, usize)> = Vec::new(); // (remainder, rank in order)
            let mut given = 0;
            for (rank, &cell) in order.iter().enumerate() {
                let exact = quotas[cell] * miss_total;
                miss_quotas[cell] = exact / params.count;
                given += miss_quotas[cell];
                rems.push((exact % params.count, rank));
            }
            rems.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
            for &(_, rank) in rems.iter().take(miss_total - given) {
                miss_quotas[order[rank]] += 1;
            }
        }
    }
    let mut games: BTreeMap<u64, usize> = BTreeMap::new();
    let mut reports: Vec<Option<CellReport>> = vec![None; n];
    let mut all: Vec<String> = Vec::new();
    let (mut total_miss, mut total_reach) = (0, 0);
    for &cell in &order {
        let mut pool = cells[&keys[cell]].clone();
        shuffle(&mut pool, rng);
        let quota = quotas[cell];
        let mut got = Vec::new();
        let mut fallback = 0;
        if ratio.is_some() {
            let miss_q = miss_quotas[cell];
            let by = |want: Option<bool>| -> Vec<&Candidate> {
                pool.iter().copied().filter(|c| c.reach == want).collect()
            };
            take(
                &by(Some(false)),
                miss_q,
                &mut games,
                params.max_per_game,
                &mut got,
            );
            take(
                &by(Some(true)),
                quota - miss_q,
                &mut games,
                params.max_per_game,
                &mut got,
            );
            // Fill from the other pool, then from unknown `reach`.
            let primary = got.len();
            for want in [Some(true), Some(false), None] {
                let rest: Vec<&Candidate> = by(want)
                    .into_iter()
                    .filter(|c| !got.contains(&c.pid))
                    .collect();
                let left = quota - got.len();
                take(&rest, left, &mut games, params.max_per_game, &mut got);
            }
            fallback = got.len() - primary;
        } else {
            take(&pool, quota, &mut games, params.max_per_game, &mut got);
        }
        let reach_of = |pid: &String| pool.iter().find(|c| &c.pid == pid).and_then(|c| c.reach);
        let miss = got.iter().filter(|p| reach_of(p) == Some(false)).count();
        let reach = got.iter().filter(|p| reach_of(p) == Some(true)).count();
        total_miss += miss;
        total_reach += reach;
        reports[cell] = Some(CellReport {
            key: keys[cell].clone(),
            quota,
            available: pool.len(),
            chosen: got.len(),
            chosen_miss: miss,
            chosen_reach: reach,
            miss_quota: miss_quotas[cell],
            fallback,
            shortfall: quota - got.len(),
        });
        all.extend(got);
    }
    shuffle(&mut all, rng);
    let cells: Vec<CellReport> = reports.into_iter().flatten().collect();
    let shortfall = params.count - all.len();
    Draw {
        chosen: all,
        report: DrawReport {
            cells,
            total_miss,
            total_reach,
            shortfall,
        },
    }
}

/// How a repeated position is shown the second time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RepeatKind {
    /// The board mirrored (the game supplies the mirroring).
    Mirrored,
    /// The same position with the proposals in another slot order.
    Reordered,
}

/// An unannounced repeat of a chosen position.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Repeat {
    /// The repeat's own id (`<of>#r<k>`).
    pub pid: String,
    /// The position repeated.
    pub of: String,
    pub kind: RepeatKind,
    /// Index in `chosen` after which the repeat is shown: always later than
    /// the original's own index.
    pub after: usize,
}

/// `n` repeats of distinct chosen positions (fewer if there is no room: the
/// last position cannot be repeated later), half of each kind, placed later
/// in the order. Sorted by `after`.
pub fn repeats(chosen: &[String], n: usize, rng: &mut SplitMix64) -> Vec<Repeat> {
    let mut idx: Vec<usize> = (0..chosen.len().saturating_sub(1)).collect();
    shuffle(&mut idx, rng);
    idx.truncate(n);
    let mut out: Vec<Repeat> = idx
        .iter()
        .enumerate()
        .map(|(k, &i)| Repeat {
            pid: format!("{}#r{}", chosen[i], k + 1),
            of: chosen[i].clone(),
            kind: if k % 2 == 0 {
                RepeatKind::Mirrored
            } else {
                RepeatKind::Reordered
            },
            after: i + 1 + rng.below((chosen.len() - 1 - i) as u64) as usize,
        })
        .collect();
    out.sort_by(|a, b| (a.after, &a.pid).cmp(&(b.after, &b.pid)));
    out
}

#[cfg(test)]
mod tests;
