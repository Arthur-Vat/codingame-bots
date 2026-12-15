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

use ice_and_fire_engine::{Bits, Outcome, State};
use ice_and_fire_tactics::cut::Cut;

/// Slots of the cache, one entry each.
const SLOTS: usize = 1 << 10;
/// Words of a key.
const WORDS: usize = 40;

type Entry = ([u64; WORDS], Vec<Cut>);

thread_local! {
    static CACHE: RefCell<Vec<Option<Entry>>> = RefCell::new(vec![None; SLOTS]);
}

/// [`ice_and_fire_tactics::cut::cuts`], the same answer, from the cache when
/// a position with the same key was searched.
pub fn cuts(state: &State, max_len: usize, budget: i64, limit: usize) -> Vec<Cut> {
    let (key, hash) = key(state, max_len, budget, limit);
    let slot = (hash as usize) & (SLOTS - 1);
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

fn key(state: &State, max_len: usize, budget: i64, limit: usize) -> ([u64; WORDS], u64) {
    let me = state.to_act();
    let opp = 1 - me;
    let stranded = state.units(me).and_not(state.active(me));
    let counted = state.units(opp) | stranded;
    let mut k = [0u64; WORDS];
    let mut i = 0;
    let mut put = |b: Bits| {
        k[i..i + 3].copy_from_slice(&b.words());
        i += 3;
    };
    put(state.owned(opp));
    put(state.active(opp));
    put(state.units(opp));
    for level in 1..=3u8 {
        put(state.units_of_level(level) & counted);
    }
    put(state.mines());
    put(state.towers());
    put(state.owned(me));
    put(state.active(me));
    put(stranded);
    put(state.map().valid);
    k[36] = state.gold(me) as u64;
    k[37] = state.income(me) as u64;
    k[38] = budget as u64;
    let outcome = match state.outcome() {
        None => 0,
        Some(Outcome::Draw) => 1,
        Some(Outcome::Win(winner)) => 2 + winner as u64,
    };
    k[39] = me as u64
        | (state.league() as u64) << 2
        | outcome << 8
        | (max_len as u64) << 16
        | (limit as u64) << 32;
    let mut h: u64 = 0;
    for w in k {
        h = (h.rotate_left(5) ^ w).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
    (k, h ^ (h >> 29))
}
