//! The cut finder ([`ice_and_fire_tactics::cut::cuts`]) behind a cache keyed
//! by what its answer depends on.
//!
//! The finder trains only on cells the cutting side does not own, on or next
//! to the opponent's land, and scores what the opponent loses and what the
//! cutting side's income gains. So it reads the opponent's land, units and
//! buildings, and of the cutting side only: the cells it may start from, those
//! it holds there, its cells cut off from its HQ (which a chain may join again)
//! with their mines and units, and its gold, of which it says from how much to
//! how much the answer is the same.

use std::cell::RefCell;

use ice_and_fire_engine::State;
use ice_and_fire_tactics::cut::{cuts_and_gold, Cut};

/// Slots of the cache, one entry each.
const SLOTS: usize = 1 << 11;
/// The most cuts asked for. That many are kept whatever the number asked: the
/// best 3 are the first 3 of the best 14.
const MOST: usize = 14;

type Key = [[u64; 3]; 12];
type Entry = (Key, [i64; 2], Vec<Cut>);

thread_local! {
    static CACHE: RefCell<Vec<Option<Entry>>> = RefCell::new(vec![None; SLOTS]);
}

/// [`ice_and_fire_tactics::cut::cuts`] for all the gold of the player to act,
/// the same answer, from the cache when a position with the same key was
/// searched.
pub fn cuts(state: &State, max_len: usize, limit: usize) -> Vec<Cut> {
    debug_assert!(limit <= MOST);
    let key = key(state, max_len);
    let hash = key.as_flattened().iter().fold(0u64, |hash, word| {
        (hash.rotate_left(5) ^ word).wrapping_mul(0x517c_c1b7_2722_0a95)
    });
    let slot = (hash >> 40) as usize % SLOTS;
    let gold = state.gold(state.to_act());
    let hit = CACHE.with(|c| match &c.borrow()[slot] {
        Some((k, [from, to], found)) if *k == key && (*from..*to).contains(&gold) => {
            Some(found.iter().take(limit).cloned().collect())
        }
        _ => None,
    });
    if let Some(found) = hit {
        return found;
    }
    let (mut found, golds) = cuts_and_gold(state, max_len, MOST);
    CACHE.with(|c| c.borrow_mut()[slot] = Some((key, golds, found.clone())));
    found.truncate(limit);
    found
}

/// What the finder's answer depends on, but for the gold.
fn key(state: &State, max_len: usize) -> Key {
    let me = state.to_act();
    let opp = 1 - me;
    let theirs = state.owned(opp);
    let (own, active) = (state.owned(me), state.active(me));
    let stranded = own.and_not(active);
    let zone = theirs | theirs.neighbours();
    let read = theirs | stranded;
    let over = u64::from(state.outcome().is_some());
    let code = me as u64 | over << 1 | (state.league() as u64) << 2;
    let owed = state.income_of(me) - state.income(me);
    [
        theirs.words(),
        state.active(opp).words(),
        ((state.units(opp) | state.units(me)) & read).words(),
        (state.units_of_level(2) & read).words(),
        (state.units_of_level(3) & read).words(),
        (state.mines() & read).words(),
        (state.towers() & theirs).words(),
        (own & zone).words(),
        ((active.neighbours() & zone).and_not(own)).words(),
        stranded.words(),
        (state.map().valid & zone).words(),
        [owed as u64, code, max_len as u64],
    ]
}

#[cfg(test)]
mod tests;
