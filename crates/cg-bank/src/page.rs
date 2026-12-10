//! The data of a pick page, game-agnostic.
//!
//! A game's renderer turns a [`PagePosition`] into HTML. The slot order of
//! each position comes from a seeded shuffle, so that the proposals' sources
//! never show through their place. Which sources made each proposal is kept
//! in `sources_after_pick`, revealed only after the pick.

use crate::rng::{shuffle, SplitMix64};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// A proposal in a slot.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Slot {
    /// 1-based place on the page.
    pub slot: u8,
    /// The proposal's id.
    pub proposal: String,
    /// Facts measured for the proposal, in the game's format.
    pub facts: Value,
}

/// What a page needs to know about a proposal.
#[derive(Clone, Debug, PartialEq)]
pub struct PageProposal {
    pub proposal: String,
    pub facts: Value,
    /// Proposers that made it (several when identical proposals are merged).
    pub sources: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PagePosition {
    pub pid: String,
    pub slots: Vec<Slot>,
    /// Slot number to the sources behind it: shown after the pick only.
    pub sources_after_pick: BTreeMap<u8, Vec<String>>,
    /// For an unannounced repeat, the position it repeats. Never displayed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat_of: Option<String>,
    /// The position itself, in the game's format.
    pub board: Value,
}

impl PagePosition {
    /// Places the proposals in slots 1.. in a seeded shuffled order. Panics
    /// with more than 255 proposals.
    pub fn build(
        pid: &str,
        proposals: &[PageProposal],
        board: Value,
        repeat_of: Option<String>,
        rng: &mut SplitMix64,
    ) -> Self {
        assert!(
            proposals.len() <= usize::from(u8::MAX),
            "at most 255 proposals per position (slot numbers are u8)"
        );
        let mut order: Vec<&PageProposal> = proposals.iter().collect();
        shuffle(&mut order, rng);
        let mut slots = Vec::new();
        let mut sources_after_pick = BTreeMap::new();
        for (i, p) in order.into_iter().enumerate() {
            let slot = (i + 1) as u8;
            slots.push(Slot {
                slot,
                proposal: p.proposal.clone(),
                facts: p.facts.clone(),
            });
            sources_after_pick.insert(slot, p.sources.clone());
        }
        Self {
            pid: pid.to_string(),
            slots,
            sources_after_pick,
            repeat_of,
            board,
        }
    }
}

#[cfg(test)]
mod tests;
