//! A cut finder: short chains of trainings that take enemy cells or cut them
//! off from the enemy HQ.
//!
//! A cell is active only while it is joined to its owner's HQ through the
//! owner's cells (RULES.md, "Active cells"). A unit on a cell that is no longer
//! active dies at its owner's start of turn, and an inactive cell earns
//! nothing, so taking the one cell that joins a region to its HQ takes the
//! whole region out of the game. [`cuts`] looks for such cells with a
//! depth-first search over the chains of trainings that stay on the enemy's
//! territory and the cells next to it.

use std::collections::HashMap;
use std::hash::BuildHasherDefault;

use ice_and_fire_engine::{guarded, Bits, Command, Land, State, HQ, SIZE, UPKEEP};

use crate::eval::unit_cost;

/// Most trainings simulated by one call of [`cuts`], to bound its time.
pub const MAX_NODES: usize = 20_000;

/// A short chain of trainings that removes opponent cells from its HQ's territory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cut {
    pub commands: Vec<Command>,
    /// Gold the trainings cost.
    pub cost: i64,
    /// Opponent active cells before minus after (taken or cut off).
    pub cells: i64,
    /// Training cost (10, 20, 30 by level) of opponent units on active cells, before minus after (killed, or left on cells that are no longer active, where they die at the opponent's start of turn).
    pub units: i64,
    /// Opponent mines and towers on its active cells, before minus after.
    pub buildings: i64,
    /// The cutting player's income after minus before.
    pub income: i64,
    /// 3 × cells + units + 10 × buildings + 2 × income − cost.
    pub score: i64,
}

/// A fast hasher for keys made of whole words, with no random keys: a
/// multiply and rotate a word, as rustc's own `FxHasher`.
#[derive(Clone, Copy, Default)]
pub struct FxHasher(u64);

impl std::hash::Hasher for FxHasher {
    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 29)
    }

    fn write(&mut self, bytes: &[u8]) {
        // A key of whole words arrives as one slice of bytes: a word at a
        // time, then the rest a byte at a time. The hash only places keys
        // in the map, which is never iterated.
        let mut words = bytes.chunks_exact(8);
        for word in &mut words {
            let mut eight = [0u8; 8];
            eight.copy_from_slice(word);
            self.write_u64(u64::from_le_bytes(eight));
        }
        for &byte in words.remainder() {
            self.write_u64(u64::from(byte));
        }
    }

    fn write_u64(&mut self, word: u64) {
        self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(0x517c_c1b7_2722_0a95);
    }

    fn write_usize(&mut self, word: usize) {
        self.write_u64(word as u64);
    }
}

/// A [`Cut`] as the search keeps it: its commands are those of
/// `Search::chains` from `start`, so that only the cuts returned are built.
#[derive(Clone, Copy)]
struct Found {
    start: usize,
    len: usize,
    cost: i64,
    cells: i64,
    units: i64,
    buildings: i64,
    income: i64,
    score: i64,
}

/// The search: what it measures against, and what it found. A chain changes
/// nothing but who holds the cells it takes, so the two lands ([`Land`]) tell
/// its states apart and the rest is read from the original state.
struct Search<'a> {
    state: &'a State,
    me: usize,
    /// Both sides' lands on the original state, ours first.
    lands: [Land; 2],
    /// The opponent's cells and the cells next to them there.
    zone: Bits,
    /// The cells a level may enter but for the towers' protection.
    open: [Bits; 3],
    /// The opponent's towers.
    towers: Bits,
    /// What our income by the rules is above the one the state shows.
    income: i64,
    max_len: usize,
    budget: i64,
    nodes: usize,
    path: Vec<Command>,
    /// The cuts found, in the order found.
    found: Vec<Found>,
    /// The commands of the cuts found, one chain after another.
    chains: Vec<Command>,
    /// For each set of cells the index in `found` of its cut.
    /// Only looked up, never iterated, so the output does not depend on its
    /// order. Its hasher has no random keys: the default one asks the system
    /// for random numbers, which the studio's browser engine does not give
    /// (its WASI has no `random_get`), so a bot using it crashed there.
    index: HashMap<[u64; 3], usize, BuildHasherDefault<FxHasher>>,
}

impl Search<'_> {
    /// Extends the chain `self.path`, which led to `lands` (its last cell is
    /// `last`) for `cost` gold and `upkeep` a turn. False when the node limit
    /// ends the search.
    fn descend(&mut self, lands: [Land; 2], last: Option<usize>, cost: i64, upkeep: i64) -> bool {
        let [mine, theirs] = lands;
        let options = match last {
            None => mine.active | mine.active.neighbours(),
            Some(cell) => Bits::around(cell),
        } & self.zone;
        let levels = usize::from(self.state.league().max_level());
        for cell in options.and_not(mine.own).iter() {
            let blocked = guarded(theirs.active, self.towers & theirs.own, cell);
            let Some(index) =
                (0..levels).find(|&index| self.open[index].test(cell) && (index == 2 || !blocked))
            else {
                continue;
            };
            let level = index as u8 + 1;
            let cost = cost + 10 * i64::from(level);
            if cost > self.budget {
                continue;
            }
            if self.nodes >= MAX_NODES {
                return false;
            }
            self.nodes += 1;
            if cost > self.state.gold(self.me) {
                continue;
            }
            let upkeep = upkeep + UPKEEP[index];
            let hq = HQ[1 - self.me];
            let mut next = lands;
            next[0].gain(cell);
            if theirs.own.test(cell) {
                next[1].lose(cell, hq);
            }
            self.path.push(Command::Train {
                level,
                x: (cell % SIZE) as u8,
                y: (cell / SIZE) as u8,
            });
            self.record(&next, cell == hq, cost, upkeep);
            let deeper = self.path.len() < self.max_len && cell != hq;
            let go_on = !deeper || self.descend(next, Some(cell), cost, upkeep);
            self.path.pop();
            if !go_on {
                return false;
            }
        }
        true
    }

    /// Keeps the chain `self.path` as a cut if `lands`, those it leads to,
    /// show a gain.
    fn record(&mut self, lands: &[Land; 2], won: bool, cost: i64, upkeep: i64) {
        let lost = self.lands[1].active.and_not(lands[1].active);
        if lost.is_empty() {
            return;
        }
        let state = self.state;
        let units = unit_cost(state, lost & state.units(1 - self.me));
        let cells = i64::from(lost.count());
        let buildings = i64::from((lost & (state.mines() | state.towers())).count());
        // The cells taken, then ours that they join to our land again.
        let taken = lands[0].own.and_not(self.lands[0].own);
        let mut income = self.income + self.path.len() as i64 - upkeep;
        let joined = lands[0].active.and_not(self.lands[0].active).and_not(taken);
        if !joined.is_empty() {
            income += i64::from(joined.count()) + 4 * i64::from((joined & state.mines()).count());
            for (level, upkeep) in (1..).zip(UPKEEP) {
                let paid = joined & state.units(self.me) & state.units_of_level(level);
                income -= upkeep * i64::from(paid.count());
            }
        }
        let score = if won {
            i64::MAX / 2
        } else {
            3 * cells + units + 10 * buildings + 2 * income - cost
        };
        // One look-up for both cases: the index this set holds, or the one
        // it gets.
        let next = self.found.len();
        let at = *self.index.entry(taken.words()).or_insert(next);
        if at < next && cost >= self.found[at].cost {
            return;
        }
        let cut = Found {
            start: self.chains.len(),
            len: self.path.len(),
            cost,
            cells,
            units,
            buildings,
            income,
            score,
        };
        self.chains.extend_from_slice(&self.path);
        if at < next {
            self.found[at] = cut;
        } else {
            self.found.push(cut);
        }
    }
}

/// The best cuts for the player to act: at most `limit`, best `score` first.
///
/// Depth-first over chains of 1 to `max_len` trainings, each on a cell of the
/// opponent's or next to one, at the lowest level that may enter it, the
/// first next to the territory and each next one next to the one before, for
/// at most `budget` gold. Every prefix of a chain is a candidate, kept when
/// it takes opponent cells or units out of play. A chain that takes the HQ
/// scores highest. The same set of cells is kept once, the cheapest. At most
/// [`MAX_NODES`] trainings are simulated. Ties in score go to the lower cost,
/// then to the first found; the output is deterministic.
pub fn cuts(state: &State, max_len: usize, budget: i64, limit: usize) -> Vec<Cut> {
    search(state, max_len, budget, limit).0
}

/// [`cuts`], and the number of trainings simulated.
fn search(state: &State, max_len: usize, budget: i64, limit: usize) -> (Vec<Cut>, usize) {
    if state.outcome().is_some() || max_len == 0 || limit == 0 {
        return (Vec::new(), 0);
    }
    let me = state.to_act();
    let opp = 1 - me;
    let lands = [state.land(me), state.land(opp)];
    let mut run = Search {
        state,
        me,
        lands,
        zone: lands[1].own | lands[1].own.neighbours(),
        open: state.open_by_level(me),
        towers: state.towers(),
        income: state.income_of(me) - state.income(me),
        max_len,
        budget,
        nodes: 0,
        path: Vec::new(),
        found: Vec::new(),
        chains: Vec::new(),
        index: HashMap::default(),
    };
    run.descend(lands, None, 0, 0);
    let nodes = run.nodes;
    let mut found = run.found;
    // The sort is stable: the first found stays first on a tie.
    found.sort_by(|a, b| b.score.cmp(&a.score).then(a.cost.cmp(&b.cost)));
    found.truncate(limit);
    let chains = run.chains;
    let found = found
        .into_iter()
        .map(|cut| Cut {
            commands: chains[cut.start..cut.start + cut.len].to_vec(),
            cost: cut.cost,
            cells: cut.cells,
            units: cut.units,
            buildings: cut.buildings,
            income: cut.income,
            score: cut.score,
        })
        .collect();
    (found, nodes)
}

#[cfg(test)]
mod tests;
