//! The cut finder ([`ice_and_fire_tactics::cut::cuts`]) behind a cache keyed
//! by everything the finder reads.
//!
//! The finder trains only on cells the cutting side does not own, next to
//! the opponent's land, and scores what the opponent loses and what the
//! cutting side's income gains. So it reads the opponent's land, units and
//! buildings, the cutting side's land, gold and income, its units on
//! inactive cells (whose upkeep a reconnection brings back), mines, towers
//! and the map; never the cutting side's units on its active cells, so moves
//! inside its land leave the answer as it was.

use std::cell::RefCell;

use ice_and_fire_engine::{Bits, State};
use ice_and_fire_tactics::cut::Cut;

/// Slots of the cache, one entry each.
const SLOTS: usize = 1 << 10;

type Entry = (Vec<[u64; 3]>, Vec<Cut>);

thread_local! {
    static CACHE: RefCell<Vec<Option<Entry>>> = RefCell::new(vec![None; SLOTS]);
}

/// [`ice_and_fire_tactics::cut::cuts`], the same answer, from the cache when
/// a position with the same key was searched.
pub fn cuts(state: &State, max_len: usize, budget: i64, limit: usize) -> Vec<Cut> {
    let key = key(state, [max_len as u64, budget as u64, limit as u64]);
    let hash = key.as_flattened().iter().fold(0u64, |hash, word| {
        (hash.rotate_left(5) ^ word).wrapping_mul(0x517c_c1b7_2722_0a95)
    });
    let slot = (hash >> 40) as usize % SLOTS;
    let hit = CACHE.with(|c| match &c.borrow()[slot] {
        Some((k, found)) if *k == key => Some(found.clone()),
        _ => None,
    });
    if let Some(found) = hit {
        return found;
    }
    let found = ice_and_fire_tactics::cut::cuts(state, max_len, budget, limit);
    CACHE.with(|c| c.borrow_mut()[slot] = Some((key, found.clone())));
    found
}

/// Everything the finder reads of `state`, and its `limits`.
fn key(state: &State, limits: [u64; 3]) -> Vec<[u64; 3]> {
    let me = state.to_act();
    let opp = 1 - me;
    let stranded = state.units(me).and_not(state.active(me));
    let counted = state.units(opp) | stranded;
    let [one, two, three] = [1, 2, 3].map(|level| state.units_of_level(level) & counted);
    let cells = [
        state.owned(opp),
        state.active(opp),
        state.units(opp),
        one,
        two,
        three,
        state.mines(),
        state.towers(),
        state.owned(me),
        state.active(me),
        state.map().valid,
    ];
    let over = u64::from(state.outcome().is_some());
    let code = me as u64 | over << 1 | (state.league() as u64) << 2;
    let mut key = cells.map(Bits::words).to_vec();
    key.push([state.gold(me) as u64, state.income(me) as u64, code]);
    key.push(limits);
    key
}
