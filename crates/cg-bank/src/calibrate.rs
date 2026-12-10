//! Calibration of a model panel against the owner: the plan's rules as named
//! constants and functions.
//!
//! A round has [`ROUND`] positions the owner and the panel both labelled. The
//! panel is adopted as a labeller when, on the positions where it was
//! confident, it agrees with the owner at least [`ADOPT_CONFIDENT`] times of
//! [`ROUND`] and at least [`ADOPT_MISTAKES_HOLD`] of the mistakes it named hold
//! when checked. With [`SECOND_ROUND`] agreements it gets a second round.
//! Anything lower, or an adoption whose mistakes do not hold, leaves the
//! panel an explainer: its reasons help the owner, its picks count for
//! nothing.
//!
//! A source is the default when the owner picks it at least
//! [`DEFAULT_SOURCE`] times of a round and at least [`DEFAULT_MARGIN`] more
//! times than any other source.

use std::collections::BTreeMap;

/// Positions in a calibration round.
pub const ROUND: usize = 20;
/// Confident agreements with the owner needed, of [`ROUND`], to adopt.
pub const ADOPT_CONFIDENT: usize = 17;
/// Share of the named mistakes that must hold, to adopt.
pub const ADOPT_MISTAKES_HOLD: f64 = 0.80;
/// Confident agreements that earn a second round.
pub const SECOND_ROUND: std::ops::RangeInclusive<usize> = 14..=16;
/// Picks, of [`ROUND`], that make a source the default.
pub const DEFAULT_SOURCE: usize = 12;
/// Picks by which the default must lead every other source.
pub const DEFAULT_MARGIN: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adoption {
    /// The panel's picks count after the owner's.
    Adopt,
    /// Not decided: another round.
    SecondRound,
    /// The panel only explains.
    Explainer,
}

/// The rule. `confident_agree` of `confident_n` confident positions agree
/// with the owner; `mistakes_hold` of `mistakes_n` named mistakes held. When
/// `confident_n` is not [`ROUND`], the thresholds scale in proportion
/// (17 of 20 is 85 %, 14 of 20 is 70 %), without rounding in the panel's
/// favour; no confident positions is an explainer. An adoption needs mistakes
/// to have been checked: `mistakes_n == 0` does not pass.
pub fn adoption(
    confident_agree: usize,
    confident_n: usize,
    mistakes_hold: usize,
    mistakes_n: usize,
) -> Adoption {
    if confident_n == 0 {
        return Adoption::Explainer;
    }
    let scaled = |need: usize| confident_agree * ROUND >= need * confident_n;
    let mistakes_ok =
        mistakes_n > 0 && mistakes_hold as f64 / mistakes_n as f64 >= ADOPT_MISTAKES_HOLD - 1e-12;
    if scaled(ADOPT_CONFIDENT) && mistakes_ok {
        Adoption::Adopt
    } else if scaled(*SECOND_ROUND.start()) {
        // Includes agreement high enough to adopt whose mistakes did not hold:
        // the plan asks for more evidence, not for a verdict.
        Adoption::SecondRound
    } else {
        Adoption::Explainer
    }
}

/// How many times a source was picked.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PickCount {
    /// Picks whose proposal carries the source, alone or with others.
    pub picked: usize,
    /// Picks whose proposal has the source and no other.
    pub exclusive: usize,
}

/// Counts the picks of each source. A proposal may carry several sources
/// (identical proposals are merged): each of its sources is counted as
/// picked, and only a proposal with a single source counts as exclusive for
/// it. So the `picked` counts of all sources can add up to more than the
/// number of picks; `exclusive` ones never do. A source repeated in one
/// proposal counts once.
pub fn pick_counts(picks: &[Vec<String>]) -> BTreeMap<String, PickCount> {
    let mut out: BTreeMap<String, PickCount> = BTreeMap::new();
    for sources in picks {
        let mut distinct: Vec<&String> = sources.iter().collect();
        distinct.sort();
        distinct.dedup();
        for s in &distinct {
            let c = out.entry((*s).clone()).or_default();
            c.picked += 1;
            if distinct.len() == 1 {
                c.exclusive += 1;
            }
        }
    }
    out
}

/// The default source, if one has `picked >=` [`DEFAULT_SOURCE`] and leads
/// every other source's `picked` by at least [`DEFAULT_MARGIN`]. Merged
/// proposals count for each of their sources, as in [`pick_counts`], which
/// makes the margin the safeguard: sources that always propose the same thing
/// tie, and so none is the default. `exclusive` is not used for the decision;
/// read it beside.
pub fn default_source(pick_counts: &BTreeMap<String, PickCount>) -> Option<String> {
    let (best, count) = pick_counts.iter().max_by_key(|(_, c)| c.picked)?;
    if count.picked < DEFAULT_SOURCE {
        return None;
    }
    let second = pick_counts
        .iter()
        .filter(|(name, _)| *name != best)
        .map(|(_, c)| c.picked)
        .max()
        .unwrap_or(0);
    (count.picked >= second + DEFAULT_MARGIN).then(|| best.clone())
}

#[cfg(test)]
mod tests;
