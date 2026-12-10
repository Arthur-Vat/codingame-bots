//! The search of the proposals: a depth-first branch-and-bound over `me`'s
//! turns for one of the three objectives, with a node limit.

use std::collections::HashSet;

use ice_and_fire_engine::{Bits, Command, State};

use super::measures::{holes, steps, voronoi, Centre};
use super::turns::{turns, Rules};
use crate::oracle::search::{end, Plan};

/// What a plan is the best one found for (the area bank's letters).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Objective {
    /// A, the control: the most active cells at the horizon (the oracle's
    /// objective, no mines), ties broken by the fewest centre steps. R10 is
    /// not applied.
    Cells,
    /// B, the centre and the mines (R1 adapted): the most cells plus 4 for
    /// each mine on active land, among the plans whose centre steps are at
    /// most A's plus one, with R10.
    CentreAndMines,
    /// C, the share (R2, R4): the Voronoi count against the enemy's own A
    /// plan, less 2 for each hole cell, plus 1 for each flank held, with R10.
    Share,
}

impl Objective {
    pub fn letter(self) -> &'static str {
        match self {
            Objective::Cells => "A",
            Objective::CentreAndMines => "B",
            Objective::Share => "C",
        }
    }
}

/// What a value is multiplied by to make room for the tie-break on the
/// centre steps (at most 143).
const K: i64 = 1024;

/// What the searches of one side share: the map's measures and the cells it
/// never enters.
pub(super) struct Ctx {
    pub me: usize,
    pub valid: Bits,
    /// The other side's land when the search starts, frozen.
    pub frozen: Bits,
    pub spots: Bits,
    pub centre: Centre,
    pub flanks: [Bits; 2],
}

impl Ctx {
    pub fn new(state: &State, me: usize) -> Ctx {
        Ctx {
            me,
            valid: state.map().valid,
            frozen: state.owned(1 - me),
            spots: state.map().spots,
            centre: Centre::new(state.map()),
            flanks: super::measures::flank_cells(state.map()),
        }
    }

    fn flanks_held(&self, active: Bits) -> i64 {
        self.flanks
            .iter()
            .filter(|f| !(**f & active).is_empty())
            .count() as i64
    }

    /// The Share objective's value in halves of a cell: twice the Voronoi
    /// count, less 4 a hole cell, plus 2 a flank held.
    pub fn share(&self, state: &State, theirs: Bits) -> i64 {
        let active = state.active(self.me);
        i64::from(voronoi(self.valid, active, theirs)) - 4 * i64::from(holes(state, self.me))
            + 2 * self.flanks_held(active)
    }
}

/// What a search found.
pub(super) struct Found {
    /// The best plan, when any satisfied the constraints.
    pub plan: Option<Plan>,
    /// Whether no plan does better: the search ended without its limit.
    pub proven: bool,
    pub nodes: u64,
}

/// What the objective needs besides the position.
pub(super) struct Goal {
    pub objective: Objective,
    /// B: the most centre steps the plan may end with.
    pub centre_cap: u32,
    /// C: the enemy's land at the horizon.
    pub theirs: Bits,
}

fn active_mines(state: &State, me: usize) -> i64 {
    i64::from((state.mines() & state.active(me)).count())
}

/// The economy's upper bound on `me`'s active cells after `left` more of its
/// turns, as the oracle's, with `extra` more income each turn (4 for a mine),
/// and the gold received at the starts of the turns in between, at most.
///
/// Every unit takes a new cell every turn and the gold buys level-1 units as
/// soon as it allows; the upkeep of units above level 1 is left out, which
/// only raises the bound. It grows with `extra`: the same argument as for
/// the oracle's, more gold never buys fewer cells in the relaxed economy.
fn econ(state: &State, me: usize, left: u32, extra: i64) -> (i64, i64) {
    let mut cells = i64::from(state.active(me).count());
    let mut units = i64::from(state.units(me).count());
    let mut gold = state.gold(me);
    let mut paid = 0;
    for j in 0..left {
        let k = (gold / 10).max(0);
        cells += units + k;
        units += k;
        let income = cells - units + extra;
        gold += income - 10 * k;
        if j + 1 < left {
            paid += income.max(0);
        }
    }
    (cells, paid)
}

/// An upper bound on cells + 4 × mines on active land after `left` more
/// turns, and the most steps the land can still advance.
///
/// A mine costs 15 and adds 4 to the value and 4 to each later income. The
/// relaxation builds, at no cost and from the first turn, as many new mines
/// as can be afforded at all and have a spot within reach, and counts the
/// income of all of them from the first turn on. Which is an upper bound:
/// - the new mines are at most the spots not mined, not the enemy's and
///   within reach (`far`, the steps of the oracle's reach with the incomes
///   of the economy that has every such spot mined: more income, more gold,
///   more trainings, a larger reach);
/// - they are also at most the gold ever received over 15, and that gold is
///   at most `gold` plus the incomes of the economy with every spot mined;
/// - with `m` new mines the cells are at most [`econ`] with `4 (e + m)` more
///   income each turn, which no real plan beats (its mines come later and
///   cost gold), and the value adds `4 (e + m)` for the mines.
fn bound_mines(state: &State, ctx: &Ctx, left: u32) -> (i64, i64) {
    let me = ctx.me;
    let e = active_mines(state, me);
    let free = ctx.spots.and_not(state.mines()).and_not(ctx.frozen);
    let all = i64::from(free.count());
    let (_, paid) = econ(state, me, left, 4 * (e + all));
    let far = i64::from(left) + (state.gold(me).max(0) + paid) / 10;
    let d = steps(ctx.valid, state.active(me));
    let reach = free
        .iter()
        .filter(|&c| d[c] != u8::MAX && i64::from(d[c]) <= far)
        .count() as i64;
    let m = reach.min((state.gold(me).max(0) + paid) / 15);
    let (cells, _) = econ(state, me, left, 4 * (e + m));
    (cells + 4 * (e + m), far)
}

/// The memo's key: the cells, mines, gold and units that decide the rest of
/// the search (the units in the order of their ids when R10 breaks its ties
/// by them).
#[derive(Hash, PartialEq, Eq)]
struct Key {
    own: [u64; 3],
    mines: [u64; 3],
    gold: i64,
    units: Vec<(u8, u8)>,
    left: u32,
}

fn key(state: &State, me: usize, by_id: bool, left: u32) -> Key {
    let mut units: Vec<(u32, u8, u8)> = state
        .units(me)
        .iter()
        .map(|c| {
            (
                if by_id {
                    state.unit_id(c).unwrap_or(0)
                } else {
                    0
                },
                c as u8,
                state.unit_level(c).unwrap_or(1),
            )
        })
        .collect();
    units.sort_unstable();
    Key {
        own: state.owned(me).words(),
        mines: (state.mines() & state.owned(me)).words(),
        gold: state.gold(me),
        units: units.into_iter().map(|(_, c, l)| (c, l)).collect(),
        left,
    }
}

struct Dfs<'a> {
    ctx: &'a Ctx,
    goal: &'a Goal,
    turns: u32,
    best: Option<i64>,
    plan: Option<Plan>,
    path: Plan,
    memo: HashSet<Key>,
    nodes: u64,
    limit: u64,
    aborted: bool,
}

impl Dfs<'_> {
    fn centre(&self) -> Option<&Centre> {
        (self.goal.objective != Objective::Cells).then_some(&self.ctx.centre)
    }

    /// The value of the state at the start of the turn after the horizon, or
    /// `None` when it breaks the objective's constraint.
    fn value(&self, state: &State) -> Option<i64> {
        let ctx = self.ctx;
        let active = state.active(ctx.me);
        let steps = i64::from(ctx.centre.land_steps(active));
        match self.goal.objective {
            Objective::Cells => Some(i64::from(active.count()) * K - steps),
            Objective::CentreAndMines => {
                if steps > i64::from(self.goal.centre_cap) {
                    return None;
                }
                let cells = i64::from(active.count()) + 4 * active_mines(state, ctx.me);
                Some(cells * K - steps)
            }
            Objective::Share => Some(ctx.share(state, self.goal.theirs)),
        }
    }

    /// An upper bound on the value of any state `left` turns on, or `None`
    /// when none can satisfy the constraint.
    fn bound(&self, state: &State, left: u32) -> Option<i64> {
        let ctx = self.ctx;
        match self.goal.objective {
            Objective::Cells => {
                Some(econ(state, ctx.me, left, 4 * active_mines(state, ctx.me)).0 * K)
            }
            Objective::CentreAndMines => {
                let (value, far) = bound_mines(state, ctx, left);
                let now = i64::from(ctx.centre.land_steps(state.active(ctx.me)));
                (now - far <= i64::from(self.goal.centre_cap)).then_some(value * K)
            }
            // No tight bound: every cell ours, both flanks held.
            Objective::Share => Some(2 * i64::from(ctx.valid.count()) + 4),
        }
    }

    /// How promising a child is: higher first.
    fn rank(&self, state: &State, left: u32) -> (i64, i64) {
        let me = self.ctx.me;
        let mines = active_mines(state, me);
        match self.goal.objective {
            Objective::Share => (self.ctx.share(state, self.goal.theirs), 0),
            _ => (
                i64::from(state.active(me).count()) + 4 * mines,
                econ(state, me, left, 4 * mines).0,
            ),
        }
    }

    fn rules<'b>(&'b self, state: &State, left: u32) -> Rules<'b> {
        let ctx = self.ctx;
        let (waste, stay) = match self.goal.objective {
            Objective::Cells => {
                let most = econ(state, ctx.me, left, 4 * active_mines(state, ctx.me)).0;
                let min_cells = self.best.map_or(0, |b| b.div_euclid(K) + 1);
                (most > min_cells, false)
            }
            // A move that takes no cell changes no value on the last turn.
            _ => (left > 1, true),
        };
        Rules {
            me: ctx.me,
            frozen: ctx.frozen,
            centre: self.centre(),
            mines: self.goal.objective != Objective::Cells,
            waste,
            stay,
        }
    }

    fn search(&mut self, state: State, done: u32) {
        if self.aborted {
            return;
        }
        let left = self.turns - done;
        let Some(bound) = self.bound(&state, left) else {
            return;
        };
        if self.best.is_some_and(|b| bound <= b) {
            return;
        }
        let by_id = self.centre().is_some();
        if !self.memo.insert(key(&state, self.ctx.me, by_id, left)) {
            return;
        }
        self.nodes += 1;
        if self.nodes > self.limit {
            self.aborted = true;
            return;
        }
        let rules = self.rules(&state, left);
        if left == 1 {
            let mut found: Option<(i64, Vec<Command>)> = None;
            let mut least = self.best;
            turns(&state, &rules, &mut |after, commands| {
                let child = end(after);
                if let Some(v) = self.value(&child) {
                    if least.is_none_or(|b| v > b) {
                        least = Some(v);
                        found = Some((v, commands.to_vec()));
                    }
                }
            });
            if let Some((v, commands)) = found {
                self.best = Some(v);
                let mut plan = self.path.clone();
                plan.push(commands);
                self.plan = Some(plan);
            }
            return;
        }
        let mut children: Vec<(State, Vec<Command>)> = Vec::new();
        turns(&state, &rules, &mut |after, commands| {
            children.push((end(after), commands.to_vec()))
        });
        let mut ranked: Vec<((i64, i64), State, Vec<Command>)> = children
            .into_iter()
            .map(|(c, commands)| (self.rank(&c, left - 1), c, commands))
            .collect();
        ranked.sort_by_key(|r| std::cmp::Reverse(r.0));
        for (_, child, commands) in ranked {
            self.path.push(commands);
            self.search(child, done + 1);
            self.path.pop();
            if self.aborted {
                return;
            }
        }
    }
}

/// The best plan of `turns` turns for `goal` from `state` (the start of the
/// turn of `ctx.me`), the other side passing and its land frozen, after at
/// most `limit` states expanded.
pub(super) fn search(state: &State, ctx: &Ctx, goal: &Goal, turns: u32, limit: u64) -> Found {
    let mut dfs = Dfs {
        ctx,
        goal,
        turns,
        best: None,
        plan: None,
        path: Vec::new(),
        memo: HashSet::new(),
        nodes: 0,
        limit,
        aborted: false,
    };
    if turns > 0 {
        dfs.search(state.clone(), 0);
    }
    Found {
        plan: dfs.plan,
        proven: !dfs.aborted,
        nodes: dfs.nodes,
    }
}

/// `state` after `plan`, the other side passing.
pub(super) fn play_plan(state: &State, plan: &[Vec<Command>]) -> State {
    let mut s = state.clone();
    for commands in plan {
        s.play_turn(commands);
        if s.outcome().is_none() {
            s.play_turn(&[]);
        }
    }
    s
}
