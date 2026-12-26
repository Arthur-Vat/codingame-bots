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

use std::cmp::Reverse;
use std::collections::HashMap;
use std::hash::BuildHasherDefault;

use ice_and_fire_engine::{guarded, possibly_cut, Bits, Command, Land, State, HQ, SIZE, UPKEEP};

/// Most trainings simulated by one call of [`cuts`], to bound its time.
pub const MAX_NODES: usize = 20_000;

/// How many cuts a search has room for at first.
const ROOM: usize = 56;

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
    after: Lead,
    score: i64,
}

/// What a chain leads to. It changes nothing but who holds the cells it
/// takes, so the two lands ([`Land`]), ours first, tell the states of a
/// search apart; the rest is what each training added so far.
#[derive(Clone, Copy)]
struct Lead {
    lands: [Land; 2],
    /// The gold paid.
    cost: i64,
    /// What the opponent lost ([`Cut`]).
    cells: i64,
    units: i64,
    buildings: i64,
    /// Our income since the start.
    income: i64,
}

/// The search: what it reads of the state, and what it found.
struct Search<'a> {
    state: &'a State,
    me: usize,
    /// Our cells before the first training.
    own: Bits,
    /// The opponent's cells and the cells next to them there.
    zone: Bits,
    /// The cells a level may enter but for the towers' protection.
    open: [Bits; 3],
    /// The opponent's towers.
    towers: Bits,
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
    /// Extends the chain `self.path`, which leads to `from` (its last cell is
    /// `last`). False when the node limit ends the search.
    fn descend(&mut self, from: &Lead, last: Option<usize>) -> bool {
        let [mine, theirs] = from.lands;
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
            let cost = from.cost + 10 * i64::from(level);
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
            let hq = HQ[1 - self.me];
            let mut next = *from;
            next.cost = cost;
            next.lands[0].gain(cell);
            next.income += 1 - UPKEEP[index];
            let joined = next.lands[0].active.and_not(mine.active | Bits::cell(cell));
            if !joined.is_empty() {
                next.income += self.income_on(joined);
            }
            if theirs.own.test(cell) {
                next.lands[1].lose(cell, hq);
                for lost in theirs.active.and_not(next.lands[1].active).iter() {
                    let (units, buildings) = self.worth(lost);
                    next.cells += 1;
                    next.units += units;
                    next.buildings += buildings;
                }
            }
            self.path.push(Command::Train {
                level,
                x: (cell % SIZE) as u8,
                y: (cell / SIZE) as u8,
            });
            self.record(next, cell == hq);
            let deeper = self.path.len() < self.max_len && cell != hq;
            let go_on = !deeper || self.descend(&next, Some(cell));
            self.path.pop();
            if !go_on {
                return false;
            }
        }
        true
    }

    /// The income of our cells `joined`, active again.
    fn income_on(&self, joined: Bits) -> i64 {
        let state = self.state;
        let mut income =
            i64::from(joined.count()) + 4 * i64::from((joined & state.mines()).count());
        for (level, upkeep) in (1..).zip(UPKEEP) {
            let paid = joined & state.units(self.me) & state.units_of_level(level);
            income -= upkeep * i64::from(paid.count());
        }
        income
    }

    /// The training cost of the opponent's unit on `cell`, and how many mines
    /// and towers are there.
    fn worth(&self, cell: usize) -> (i64, i64) {
        let state = self.state;
        let level = |level: u8| state.units_of_level(level).test(cell);
        let cost = (1..=3).find(|&l| level(l)).map_or(0, |l| 10 * i64::from(l));
        let building = state.mines().test(cell) || state.towers().test(cell);
        (cost, i64::from(building))
    }

    /// Keeps the chain `self.path` as a cut if `after`, what it leads to,
    /// shows a gain.
    fn record(&mut self, after: Lead, won: bool) {
        if after.cells == 0 {
            return;
        }
        let score = if won {
            i64::MAX / 2
        } else {
            3 * after.cells + after.units + 10 * after.buildings + 2 * after.income - after.cost
        };
        // One look-up for both cases: the index this set holds, or the one
        // it gets.
        let next = self.found.len();
        let taken = after.lands[0].own.and_not(self.own);
        let at = *self.index.entry(taken.words()).or_insert(next);
        if at < next && after.cost >= self.found[at].after.cost {
            return;
        }
        let cut = Found {
            start: self.chains.len(),
            len: self.path.len(),
            after,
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
    let start = Lead {
        lands: [state.land(me), state.land(opp)],
        cost: 0,
        cells: 0,
        units: 0,
        buildings: 0,
        income: state.income_of(me) - state.income(me),
    };
    let [mine, theirs] = start.lands.map(|land| land.own);
    // Room for most searches at once: growing costs more than looking.
    let mut index = HashMap::default();
    index.reserve(ROOM);
    let mut run = Search {
        state,
        me,
        own: mine,
        zone: theirs | theirs.neighbours(),
        open: state.open_by_level(me),
        towers: state.towers(),
        max_len,
        budget,
        nodes: 0,
        path: Vec::with_capacity(max_len),
        found: Vec::with_capacity(ROOM),
        chains: Vec::with_capacity(4 * ROOM),
        index,
    };
    run.descend(&start, None);
    let Search {
        nodes,
        found,
        chains,
        ..
    } = run;
    // The first found comes first on a tie.
    let key = |&at: &usize| (Reverse(found[at].score), found[at].after.cost, at);
    let mut best: Vec<usize> = (0..found.len()).collect();
    if limit < best.len() {
        best.select_nth_unstable_by_key(limit, key);
        best.truncate(limit);
    }
    best.sort_unstable_by_key(key);
    let cut = |at: usize| {
        let Found {
            start,
            len,
            after,
            score,
        } = found[at];
        Cut {
            commands: chains[start..start + len].to_vec(),
            cost: after.cost,
            cells: after.cells,
            units: after.units,
            buildings: after.buildings,
            income: after.income,
            score,
        }
    };
    (best.into_iter().map(cut).collect(), nodes)
}

/// The search of [`best_worth`].
struct Worth {
    open: [Bits; 3],
    towers: Bits,
    /// The cells to look at: the opponent's and those next to them, not ours.
    zone: Bits,
    gold: i64,
    hq: usize,
    /// The opponent's active cells before.
    cells: i64,
    of: (f32, f32),
    best: f32,
}

impl Worth {
    /// The chains of at most `left` more trainings, the next one on a cell of
    /// `options`, from where the opponent's active cells are `land` and `cost`
    /// was paid.
    fn look(&mut self, land: Bits, options: Bits, cost: i64, left: usize) {
        let splits = possibly_cut(land);
        // The last training is worth its gold only if it splits land off, or
        // takes the first cell.
        let options = match left {
            1 if i64::from(land.count()) < self.cells => options & splits,
            1 => options & land,
            _ => options,
        };
        for cell in options.iter() {
            let blocked = guarded(land, self.towers, cell);
            let Some(level) = (0..3).find(|&i| self.open[i].test(cell) && (i == 2 || !blocked))
            else {
                continue;
            };
            let cost = cost + 10 * (level as i64 + 1);
            if cost > self.gold {
                continue;
            }
            let mut after = Land {
                own: land,
                active: land,
            };
            if splits.test(cell) {
                after.lose(cell, self.hq);
            } else {
                after.active.clear(cell);
            }
            let lost = self.cells - i64::from(after.active.count());
            self.best = self
                .best
                .max(self.of.0 * (lost as f32).sqrt() - self.of.1 * cost as f32);
            if left > 1 && cost + 10 <= self.gold && cell != self.hq {
                self.zone.clear(cell);
                self.look(after.active, Bits::around(cell) & self.zone, cost, left - 1);
                self.zone.set(cell);
            }
        }
    }
}

/// The worth of the best cut of at most `len` trainings that the player to
/// act can pay for: `of.0` for the root of the opponent's active cells that it
/// takes or splits off, less `of.1` for each gold; 0 when none is worth more.
pub fn best_worth(state: &State, len: usize, of: (f32, f32)) -> f32 {
    let me = state.to_act();
    let (mine, theirs) = (state.land(me), state.land(1 - me));
    let zone = (theirs.own | theirs.own.neighbours()).and_not(mine.own);
    let mut worth = Worth {
        open: state.open_by_level(me),
        towers: state.towers() & theirs.own,
        zone,
        gold: state.gold(me),
        hq: HQ[1 - me],
        cells: i64::from(theirs.active.count()),
        of,
        best: 0.0,
    };
    if worth.gold >= 10 {
        worth.look(theirs.active, mine.active.neighbours() & zone, 0, len);
    }
    worth.best
}

#[cfg(test)]
mod tests;
