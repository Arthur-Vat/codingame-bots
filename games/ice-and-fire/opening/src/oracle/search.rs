//! The exact search: the state key and merging, the turns a side can play,
//! the economy's upper bound, the exhaustive enumeration and the
//! branch-and-bound search.

use std::collections::HashSet;

use ice_and_fire_engine::{Bits, Command, League, State, CELLS, HQ, SIZE};

use crate::econ::distances;
use crate::solo::{self, Decay};

/// A plan: our commands, a list a turn.
pub type Plan = Vec<Vec<Command>>;

/// A state's key for merging: our cells, our units, our gold.
pub type Key = ([u64; 3], [u64; 3], i64);

fn key(state: &State, me: usize) -> Key {
    (
        state.owned(me).words(),
        state.units(me).words(),
        state.gold(me),
    )
}

/// The most steps `me`'s land can reach beyond its cells in `left` more of
/// its turns from its start of turn in `state`. In one turn a unit steps
/// once from the land it stands on, and each training lands next to the
/// active land, so trainings chained after a unit's step reach one step
/// further each: at most `left` steps for the units and one for each
/// training. The trainings are at most the gold, now and from the most
/// income each later turn can bring (its most cells, [`bound`], upkeep left
/// out), over a unit's cost.
pub(super) fn reach(state: &State, me: usize, left: u32) -> i64 {
    let income: i64 = (1..left).map(|j| bound(state, me, j)).sum();
    i64::from(left) + (state.gold(me).max(0) + income) / 10
}

/// The most active cells `me` can hold after `left` more of its turns (this
/// one included) from its start of turn in `state`: every unit takes a new
/// cell every turn and the gold buys level-1 units as soon as it allows.
pub(super) fn bound(state: &State, me: usize, left: u32) -> i64 {
    let mut cells = i64::from(state.active(me).count());
    let mut units = i64::from(state.units(me).count());
    let mut gold = state.gold(me);
    for _ in 0..left {
        let k = (gold / 10).max(0);
        cells += units + k;
        units += k;
        gold += cells - units - 10 * k;
    }
    cells
}

pub(super) fn xy(cell: usize) -> (u8, u8) {
    ((cell % SIZE) as u8, (cell / SIZE) as u8)
}

/// Every turn of `me` from `state` (moves, then trainings), each passed to
/// `out` as the state after it, before the turn ends, with its commands.
/// Moves that take no cell are tried only with `waste`; a unit with no cell
/// to take may always stay.
pub(super) fn turns(state: &State, me: usize, waste: bool, out: &mut dyn FnMut(State, &[Command])) {
    let units: Vec<usize> = state.movable_units().iter().collect();
    let mut after_moves = Vec::new();
    moves(
        state.clone(),
        me,
        &units,
        waste,
        Vec::new(),
        &mut after_moves,
    );
    for (s, commands) in after_moves {
        trainings(s, me, None, Bits::EMPTY, commands, out);
    }
}

fn moves(
    state: State,
    me: usize,
    units: &[usize],
    waste: bool,
    commands: Vec<Command>,
    out: &mut Vec<(State, Vec<Command>)>,
) {
    let Some((&from, rest)) = units.split_first() else {
        out.push((state, commands));
        return;
    };
    let Some((id, level)) = state.unit_at(from) else {
        moves(state, me, rest, waste, commands, out);
        return;
    };
    let enter = state.enterable(me, level) & state.map().valid;
    let mut took = false;
    for to in (Bits::cell(from).neighbours() & enter).iter() {
        let capture = !state.owned(me).test(to);
        if !capture && !waste {
            continue;
        }
        let mut next = state.clone();
        let (x, y) = xy(to);
        let command = Command::Move { id, x, y };
        if next.apply(command) {
            took |= capture;
            let mut more = commands.clone();
            more.push(command);
            moves(next, me, rest, waste, more, out);
        }
    }
    if waste || !took {
        moves(state, me, rest, waste, commands, out);
    }
}

/// The level-1 trainings that may follow: any set of trainable cells, each
/// set once (a cell is picked after a higher one only when that one made it
/// trainable).
fn trainings(
    state: State,
    me: usize,
    last: Option<usize>,
    before: Bits,
    commands: Vec<Command>,
    out: &mut dyn FnMut(State, &[Command]),
) {
    out(state.clone(), &commands);
    if state.gold(me) < 10 {
        return;
    }
    let trainable = (state.near_active(me) & state.enterable(me, 1) & state.map().valid)
        .and_not(state.owned(me));
    for cell in trainable.iter() {
        let new = !before.test(cell);
        if last.is_some_and(|l| cell < l) && !new {
            continue;
        }
        let mut next = state.clone();
        let (x, y) = xy(cell);
        let command = Command::Train { level: 1, x, y };
        if next.apply(command) {
            let mut more = commands.clone();
            more.push(command);
            trainings(next, me, Some(cell), trainable, more, out);
        }
    }
}

/// Ends our turn and the passing opponent's: our next start of turn.
pub(super) fn end(mut state: State) -> State {
    state.play_turn(&[]);
    if state.outcome().is_none() {
        state.play_turn(&[]);
    }
    state
}

/// The set of cells whose words, as [`Bits::words`] stores them, are
/// `words`: 48 cells a word.
pub fn from_words(words: [u64; 3]) -> Bits {
    let mut bits = Bits::EMPTY;
    for (i, &word) in words.iter().enumerate() {
        let mut w = word;
        while w != 0 {
            bits.set(i * 48 + w.trailing_zeros() as usize);
            w &= w - 1;
        }
    }
    bits
}

/// What the search needs to rebuild a state from its [`Key`]: the map, the
/// enemy's fixed cells, the initial input and our seat.
struct Frame {
    initial: String,
    valid: Bits,
    theirs: Bits,
    their_gold: i64,
    me: usize,
}

impl Frame {
    fn new(state: &State, me: usize) -> Frame {
        Frame {
            initial: state.initial_input(me),
            valid: state.map().valid,
            theirs: state.owned(1 - me),
            their_gold: state.gold(1 - me),
            me,
        }
    }

    /// The state at our start of `game_turn` with the cells, units and gold
    /// of `key`, all our units free to move. All our cells are active: a
    /// side alone only ever takes cells next to its active land.
    fn rebuild(&self, key: &Key, game_turn: u32) -> State {
        let ours = from_words(key.0);
        let units = from_words(key.1);
        let income = i64::from(ours.count()) - i64::from(units.count());
        let mut text = format!("{}\n{}\n{}\n0\n", key.2, income, self.their_gold);
        for y in 0..SIZE {
            for x in 0..SIZE {
                let c = y * SIZE + x;
                text.push(if !self.valid.test(c) {
                    '#'
                } else if ours.test(c) {
                    'O'
                } else if self.theirs.test(c) {
                    'X'
                } else {
                    '.'
                });
            }
            text.push('\n');
        }
        let (mx, my) = xy(HQ[self.me]);
        let (tx, ty) = xy(HQ[1 - self.me]);
        text.push_str(&format!(
            "2\n0 0 {mx} {my}\n1 0 {tx} {ty}\n{}\n",
            units.count()
        ));
        for (i, cell) in units.iter().enumerate() {
            let (x, y) = xy(cell);
            text.push_str(&format!("0 {} 1 {x} {y}\n", i + 1));
        }
        State::read(&self.initial, &text, League::Bronze, game_turn)
            .expect("a state the engine wrote")
    }
}

/// The end keys of `me`'s `t` turns from `state`: with `prune`, those whose
/// cells may still reach `target` (a superset of those that do); without
/// it, all of them. `None` past `cap` keys in a layer; else also the most
/// keys in a layer. Layers hold keys only; each state is rebuilt from its
/// key when it is expanded.
pub fn solve(
    state: &State,
    me: usize,
    t: u32,
    target: i64,
    prune: bool,
    cap: usize,
) -> Option<(Vec<Key>, usize)> {
    let frame = Frame::new(state, me);
    let first_turn = state.game_turn();
    let mut layer: HashSet<Key> = HashSet::new();
    layer.insert(key(state, me));
    let mut peak = 1;
    for done in 0..t {
        let left = t - done;
        let mut next: HashSet<Key> = HashSet::new();
        let mut over = false;
        for k in &layer {
            let s = if done == 0 {
                state.clone()
            } else {
                frame.rebuild(k, first_turn + done)
            };
            let slack = bound(&s, me, left) - target;
            if prune && slack < 0 {
                continue;
            }
            let waste = !prune || slack >= 1;
            turns(&s, me, waste, &mut |after, _| {
                if over {
                    return;
                }
                let child = end(after);
                if prune && bound(&child, me, left - 1) < target {
                    return;
                }
                next.insert(key(&child, me));
                if next.len() > cap {
                    over = true;
                }
            });
            if over {
                return None;
            }
        }
        peak = peak.max(next.len());
        layer = next;
    }
    Some((layer.into_iter().collect(), peak))
}

/// A weight for each cell.
pub type Weights = [i64; CELLS];

/// Weight 1 on the cells of `zone`.
pub fn ones(zone: Bits) -> Weights {
    let mut w = [0; CELLS];
    for c in zone.iter() {
        w[c] = 1;
    }
    w
}

/// The total weight of the cells of `owned`.
pub fn weighed(w: &Weights, owned: Bits) -> i64 {
    owned.iter().map(|c| w[c]).sum()
}

/// The linear central weights of E073 (`Decay::Linear(top)` of the
/// opening's `Order::Central`): `top` less a cell's ring from the middle.
pub fn central(state: &State, top: i64) -> Weights {
    let mut w = [0; CELLS];
    for (c, ring) in solo::rings(state).into_iter().enumerate() {
        if ring != i64::MAX {
            w[c] = Decay::Linear(top).weight(ring);
        }
    }
    w
}

/// The tops of the central goals.
pub const CENTRAL: [u8; 3] = [5, 7, 9];

/// A branch-and-bound search over `me`'s turns, depth first: among the
/// plans that end with at least `min_cells` active cells, the most cells of
/// `zone` held at the end (`None`: whether such a plan exists at all, which
/// it values 1). A state is cut when its cells cannot reach `min_cells`
/// ([`bound`]) or when its zone cannot beat the best found: the zone cells it
/// holds, plus those within the turns left of its land, at most as many as
/// the cells it can still take. States already searched with as many turns
/// left are not searched again. `nodes` counts the states expanded; past
/// `limit` the search stops and `aborted` is set.
pub struct Dfs {
    me: usize,
    t: u32,
    min_cells: i64,
    /// Each cell's weight in the value (a zone weighs 1 a cell).
    zone: Option<Weights>,
    pub best: i64,
    /// The plan of `best` when the search found it (else the caller's).
    pub plan: Option<Plan>,
    /// The commands of the turns from the root to the state searched.
    path: Plan,
    memo: HashSet<(Key, u32)>,
    nodes: u64,
    limit: u64,
    pub aborted: bool,
}

impl Dfs {
    pub fn new(
        me: usize,
        t: u32,
        min_cells: i64,
        zone: Option<Weights>,
        best: i64,
        limit: u64,
    ) -> Dfs {
        Dfs {
            me,
            t,
            min_cells,
            zone,
            best,
            plan: None,
            path: Vec::new(),
            memo: HashSet::new(),
            nodes: 0,
            limit,
            aborted: false,
        }
    }

    fn value(&self, owned: Bits) -> i64 {
        self.zone.as_ref().map_or(1, |z| weighed(z, owned))
    }

    fn zone_bound(&self, state: &State, left: u32) -> i64 {
        let Some(zone) = self.zone.as_ref() else {
            return 1;
        };
        let owned = state.owned(self.me);
        let held = weighed(zone, owned);
        let d = distances(state, owned);
        let far = reach(state, self.me, left);
        // The heaviest cells within reach, at most as many as the cells it
        // can still take.
        let mut near: Vec<i64> = (0..CELLS)
            .filter(|&c| zone[c] > 0 && !owned.test(c))
            .filter(|&c| d[c] != u8::MAX && i64::from(d[c]) <= far)
            .map(|c| zone[c])
            .collect();
        near.sort_unstable_by(|a, b| b.cmp(a));
        let room = (bound(state, self.me, left) - i64::from(owned.count())).max(0);
        held + near.iter().take(room as usize).sum::<i64>()
    }

    pub fn search(&mut self, state: State, done: u32) {
        if self.aborted {
            return;
        }
        let left = self.t - done;
        if left == 0 {
            let value = self.value(state.owned(self.me));
            if i64::from(state.active(self.me).count()) >= self.min_cells && value > self.best {
                self.best = value;
                self.plan = Some(self.path.clone());
            }
            return;
        }
        let most = bound(&state, self.me, left);
        if most < self.min_cells || self.zone_bound(&state, left) <= self.best {
            return;
        }
        if !self.memo.insert((key(&state, self.me), left)) {
            return;
        }
        self.nodes += 1;
        if self.nodes > self.limit {
            self.aborted = true;
            return;
        }
        let me = self.me;
        let mut children: Vec<(State, Vec<Command>)> = Vec::new();
        turns(&state, me, most > self.min_cells, &mut |after, commands| {
            children.push((end(after), commands.to_vec()))
        });
        // The most promising first: the zone held, then the cells bound.
        let zone = self.zone.as_ref();
        children.sort_by_cached_key(|(c, _)| {
            let held = zone.map_or(0, |z| weighed(z, c.owned(me)));
            std::cmp::Reverse((held, bound(c, me, left - 1)))
        });
        for (child, commands) in children {
            self.path.push(commands);
            self.search(child, done + 1);
            self.path.pop();
            if self.aborted {
                return;
            }
        }
    }
}
