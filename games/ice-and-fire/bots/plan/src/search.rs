//! The plan search (see the crate's docs): lethal first, then the opening
//! until the middle game, then hill climbing over actions against a memory
//! of the opponent's replies.
//!
//! A climb starts from the state at the start of the turn and adds, one at a
//! time, the action that raises the score of the plan most. Trying every
//! action at every step would cost too much for 10 to 40 ms, so a step is
//! lazy: the actions are tried in the order of the gain each had when last
//! tried (new ones first), and the step stops at the first whose old gain is
//! no more than the best gain found in this step. When a lazy step finds no
//! gain, one full pass tries the actions it skipped, so a climb ends on a
//! plan that no single action improves. A later climb starts from the best
//! gains the actions had in the earlier ones, since its first steps resemble
//! theirs.
//!
//! When a climb has nothing new to learn (it found a plan found before, or
//! the opponent's replies to its plan are in the memory already), the next
//! climb may not start with the first action of any plan found so far
//! (E014), so the climbs keep finding other plans until the time is up.
//!
//! When no first action left improves the plan, so that a climb ends on an
//! empty plan, the time left goes to climbs forced to start with each of the
//! root's other actions in turn, the best gain first (E029): an action that
//! does not pay alone can open a plan that does.
//!
//! Each plan keeps the opponent's replies found for it (E027): the shared
//! memory holds only the most damaging replies over all plans, so a plan's
//! own worst reply could leave it. A plan's final score is the worst over the
//! memory and its own replies, and the plan played must have had its replies
//! searched: a plan found as the time ran out gets them in the time left
//! before the hard limit, and if it then scores lower, the next best is
//! checked in turn.

use std::cell::Cell;
use std::collections::HashMap;
use std::hash::BuildHasherDefault;
use std::time::{Duration, Instant};

use crate::cuts::cuts;
use ice_and_fire_engine::state::BUILD_COST;
use ice_and_fire_engine::{Bits, Command, Outcome, State, HQ, SIZE};
use ice_and_fire_opening::planned::Planned;
use ice_and_fire_policy::greedy_turn;
use ice_and_fire_tactics::chain::{chain_to, cost_to, cost_to_moving, UNREACHABLE};
use ice_and_fire_tactics::cut::FxHasher;
use ice_and_fire_tactics::eval::WIN;

use crate::actions::{generate, generate_with, xy, Action, CUT_LENGTH, MACRO_CUTS};
use crate::eval::{eval, eval_with, TERMS};
use crate::strategy::Guide;

#[cfg(feature = "analysis")]
pub mod judge;
mod steer;

/// The knobs of the duels, by index (scratch).
/// 20 the hand-made evaluation's share, 21 OWN_CELLS, 22 STEP_GUARD, 23
/// FALL_BACK, 24 BLOCK_NEIGHBOURS, 25 BLOCK_LEVEL (0 none), 26 MINE_SPOT, 27
/// the least gain of a step, 28 the lazy pass's stop in %, 29 DEAD_END, 30 the
/// reply's root cuts, 31 REPLY_FRESH_HINTS, 32 one climb in this many mends the
/// best plan, 33 the share of the reply's evaluations a second climb has in %, 34 the
/// share of the mean over the replies in a plan's last score, in %, 35 the
/// points of the net's scores are worth 1 / this (the other knobs in points of 1), 36 what a
/// mended plan loses: 0 one command, the first to the last, 1 the last to the
/// first, 2 the last ones, one more each time.
/// 40 to 58 the shares in % of the hand-made evaluation's terms ([`crate::eval::eval_beside`]):
/// gold, income, cells, units, towers, pressure, standing, debt, shape, strong units, idle,
/// threat, mines, wall, level-3 front, cut threat, kill threat, stuck, over; 59 whether the deep
/// step leaves out the plans whose own replies were not searched; 60 the share of the middle band.
/// The time left over (E221): 61 mended plans once the first actions have run out: 0 none, 1 less
/// one command of each of the best plans, 2 then less two in a row; 62 the rounds of mending the
/// worst reply of the plan chosen; 63 the time of each leaf of the deep step in µs, its candidates
/// taken in order until the time is over (0: the time shared evenly); 64 the share of the turn,
/// in %, at which the main search stops (93: as v049); 65 the mended climbs of each plan's reply;
/// 66 the time of a turn, in %; 67 the whole turns both sides play out after each leaf of the deep
/// step, where the time left allows it, 68 up to this game turn; 69 the deep step's candidates
/// up to that turn (0: as in the others); 70 the terms of the hand-made evaluation left out
/// ([`crate::eval::eval_beside`]).
pub const KNOBS_IN_ALL: usize = 74;
pub const DEFAULTS: [i64; KNOBS_IN_ALL] = [12, 56, 25, 7, 30, 3, 2, 300, 2, 7, 8, 4, 7, 3, 2, 1000, 4, 1, 1 << 40, 99,
    40, 2, 1, 2, 0, 0, 1, 0, 100, 0, 8, 0, 2, 100, 0, 1, 0, 0, 0, 0,
    100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 0, 100, 0, 0, 0, 93, 0, 100, 0, 99, 0, 0, 0, 100, 100];
thread_local! {
    /// The deep steps played with 0, 1, 2... turns played out after their leaves.
    pub static LINES: Cell<[u64; 32]> = const { Cell::new([0; 32]) };
    static KNOBS: Cell<[i64; KNOBS_IN_ALL]> = const { Cell::new(DEFAULTS) };
    static MARK: Cell<u64> = const { Cell::new(0) };
}
#[allow(dead_code)]
pub fn set_knobs(knobs: [i64; KNOBS_IN_ALL]) {
    KNOBS.with(|k| k.set(knobs));
    let mark = [15, 20, 35, 70, 71, 72, 73].into_iter().chain(40..61).fold(7u64, |h, i| (h ^ knobs[i] as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(23));
    MARK.with(|m| m.set(mark));
}
/// The settings that a score kept in a cache depends on.
pub fn knobs_mark() -> u64 {
    MARK.with(Cell::get)
}
pub fn knob(i: usize) -> i64 {
    KNOBS.with(|k| k.get()[i])
}
use steer::Steer;

/// How many times the caps below are multiplied: 1 at CodinGame's limits.
/// A teacher (E117) thinks `THINK_SCALE` times longer and scales its caps
/// with it, since at CodinGame's caps most of its turns end at a cap.
const CAP_SCALE: usize = 1;
/// Cells added to the opponent's cuts in its replies, beyond our own
/// `CUT_LENGTH` (E117's teacher): 0 before E211.
const REPLY_CUT_EXTRA: usize = 2;
/// A deeper teacher (E118, `research/codingame/2026-11-28-deep-teacher.md`):
/// `Some(n)` makes the middle game's turn compare its `n` best plans, and the
/// plan today's search would play, by what our next turn can do after each of
/// the opponent's replies to them (a whole turn search of ours from the state
/// after the reply, its score taken, and the worst reply counting), and play
/// the best. `None`: today's search alone, as in every release. Offline only:
/// a deep turn takes [`DEEP_MS`], far beyond CodinGame's limit.
pub const DEEP: Option<usize> = None;
/// A deep turn's budget in milliseconds at CodinGame's time scale, multiplied
/// by `CG_TIME_SCALE` as the other budgets are (E118). Today's search keeps
/// its own budget at the start of it; the deep step runs until this.
pub const DEEP_MS: f64 = 2000.0;
/// What a lean deep leaf is (E119).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Leaf {
    /// A whole turn search of ours from the state after the reply, with no
    /// deep step, its final score taken (E118's leaf).
    Think,
    /// One climb of ours from that state, with no reply search, its end
    /// scored by `value`: a cheap estimate of our next turn.
    Climb,
    /// E120: a whole turn search where the time left per leaf is at least
    /// [`MIN_THINK_US`] (scaled by the time scale), else, for that candidate,
    /// one climb per leaf as `Climb`.
    Fit,
}

/// A lean deep step (E119, E118 made small enough for CodinGame's limit).
#[derive(Clone, Copy)]
pub struct Lean {
    /// The part of the turn, in percent, that today's search gets: its
    /// climbs, its final choice and its check end there.
    pub share: u32,
    /// The candidates compared: today's choice and the best others by
    /// today's score.
    pub candidates: usize,
    /// The most damaging replies of each candidate searched: its own and the
    /// memory's, without repeats, the worst for the candidate first.
    pub replies: usize,
    /// What a leaf is.
    pub leaf: Leaf,
    /// E120: today's search keeps its whole limits (`share` is not used) and
    /// the deep step runs only in the time it leaves before the hard limit
    /// (with `CG_FIXED_ITERS`, in [`FREE_TRIES_PCT`]% more tries), only when
    /// it ended before its time limit and its tries (at the climb cap or out
    /// of first actions). A `Think` leaf that would get less than
    /// [`MIN_THINK_US`] is skipped, and its candidate not compared; when
    /// today's choice cannot be checked in full, it is played.
    pub free: bool,
}

/// E120: the smallest time, in microseconds at CodinGame's time scale
/// (multiplied by `CG_TIME_SCALE`), a `Think` leaf of a free-time deep step
/// gets; with less, the leaf is skipped.
const MIN_THINK_US: f64 = 1000.0;
/// E120: with `CG_FIXED_ITERS`, the tries of a free-time deep step, in
/// percent of the tries of today's search.
const FREE_TRIES_PCT: u128 = 50;
/// E122: how long before the turn's hard limit, in microseconds at
/// CodinGame's time scale, the free-time deep step stops, so that a stall of
/// CodinGame's machine near the end of a turn is less likely to time it out.
/// 0 for none.
const LEAN_MARGIN_US: f64 = 4000.0;

/// The lean deep step (E119): after today's search, which has `share`% of the
/// turn, the candidates' leaves are searched one candidate after the other,
/// today's choice first, each leaf with the time left divided by the leaves
/// left, up to the turn's hard limit. A candidate with a leaf undone is not
/// compared; with no other complete candidate, today's choice is played.
/// `None`: today's search alone, as in every release before v035. v035
/// (E120) runs it in free time only: 2 candidates, their 2 worst replies,
/// a whole turn search of ours at each leaf, after today's search has
/// stopped on its own.
pub const LEAN_DEPTH: Option<Lean> = Some(Lean {
    share: 100,
    candidates: 2,
    replies: 2,
    leaf: Leaf::Think,
    free: true,
});
/// E152: the near ties of today's choice. A plan whose score (its worst
/// reply) is within the first number, in points, of the best plan's, and
/// whose own replies were searched, can be played instead: the one with the
/// best mean of its worst replies, as many as the second number, among the
/// memory's and its own; on a tie the best plan stays. `None`: v041, the best
/// score alone.
pub const NEAR_TIE: Option<(i64, usize)> = Some((15, 99));

/// E206: whether a reply's damage, by which the memory keeps the
/// [`MEMORY_CAP`] most damaging, is the evaluation after it less the
/// evaluation after the opponent passes, rather than the evaluation after it
/// alone (false before E206, true since E211).
const RELATIVE_DAMAGE: bool = true;

/// E215: whether a plan's rating tries first the remembered reply that
/// refuted the plan rated before it (a score at or below the bound), then the
/// others in the memory's order: the same plans pass, in fewer evaluations,
/// and only the scores of the plans refuted change; false before E215, true
/// in v046.
const KILLER_FIRST: bool = true;

/// Replies kept in the memory: 8 before E211.
pub(crate) const MEMORY_CAP: usize = 12 * CAP_SCALE;
/// The opponent's best cuts added to the memory after a climb.
const REPLY_CUTS: usize = 3 * CAP_SCALE;
/// Most climbs in one turn: 32 before E199.
pub(crate) const MAX_CLIMBS: usize = 56 * CAP_SCALE;
/// E200: a new plan whose score against the memory is no more than the best
/// final score of the plans whose replies were searched, less this margin in
/// points, has its own replies left unsearched, and its first action banned
/// as after a climb that learns nothing; the plan played still has its
/// replies searched (E027). `None`: every new plan's replies are searched
/// (v046).
pub(crate) const SKIP_WEAK: Option<i64> = None;
/// E197: the steps of a climb, from its first, whose actions include the
/// macro cuts (the cut finder was 12% of the search's work in E197's
/// profile of v045); `usize::MAX` for every step (v045).
pub const CUT_STEPS: usize = usize::MAX;
/// E198: the cut finder's length and limit for the macro cuts of our own
/// search's root, whose actions are generated once a turn: v045 uses
/// `CUT_LENGTH` and `MACRO_CUTS` there too, E199 7 and 8. In the CodinGame games, zasmu
/// made the cuts that only 6 or 7 trainings reach about twice as often as
/// we did.
pub const ROOT_CUTS: (usize, usize) = (7, 8);
/// Most plans scored by the opponent's climb in one reply search (E019).
const REPLY_EVALS: u64 = 300 * CAP_SCALE as u64;
/// E207: the opponent's climbs in a reply search, each from a first action
/// the ones before did not start with; 1 before E207, 2 in v046.
const REPLY_CLIMBS: usize = 2;
/// E208: the longest cut and how many cuts the opponent's climb is offered
/// at its first step; (`CUT_LENGTH`, `MACRO_CUTS`) before E211, which took
/// our root's (7, 8) since E198 (`ROOT_CUTS`).
const REPLY_MACRO_CUTS: (usize, usize) = (CUT_LENGTH + 2, 2 * MACRO_CUTS);
/// E208: whether each further climb of the opponent's starts without the
/// gains the climbs before found ([`Search::hints`]); false before E208.
const REPLY_FRESH_HINTS: bool = false;
/// E208: the weights of one more climb of the opponent's, after the others,
/// that scores its plans with these weights instead of [`WEIGHTS`]: another
/// style of opponent. `None` before E208.
///
/// [`WEIGHTS`]: crate::eval::WEIGHTS
const REPLY_STYLE: Option<[i64; TERMS]> = None;
/// Where between the soft and the hard limit the middle game's climbs stop
/// (E027): at 36 ms of a 40 ms turn rather than 24; the rest is for the
/// final choice and its check.
const CLIMB_SHARE: f64 = 0.75;

/// The game turn from which the search plays whatever the opening would do
/// (E067): `None` for never (v026, where the opening plays until we can
/// pay a chain of trainings to an enemy cell); 7 before E189. E189: 6, with
/// the rest of E188's low corner.
pub const HANDOVER_TURN: Option<u32> = Some(6);
/// Whether the search also takes over, for good, at the first turn the
/// opening would buy nothing while we hold [`HANDOVER_GOLD`] or more, from
/// game turn [`HANDOVER_IDLE_FROM`] (E067).
pub const HANDOVER_IDLE: bool = false;
/// The gold of a level-1 training.
pub const HANDOVER_GOLD: i64 = 10;
pub const HANDOVER_IDLE_FROM: u32 = 6;

/// The number of the likeliest kinds of action (`types::Kind`, by the
/// table of zasmu's games for the unit's key) whose moves our own climbs
/// offer a unit (E106, stage 2 of
/// `research/codingame/2026-11-28-type-planner.md`); a move of another kind
/// is not offered. `None`: none removed. Trainings, buildings and macro
/// actions are never removed, and the opponent's model is never pruned.
pub const TYPE_KINDS: Option<usize> = None;
/// Whether our climbs break ties of the last gain by the table's prior (E106):
/// moves by their kind's prior, highest first, then the other actions in the
/// order generated. `false`: the order generated.
pub const TYPE_ORDER: bool = false;
/// The game turn from which [`TYPE_KINDS`] and [`TYPE_ORDER`] apply, by the
/// game turn of a climb's root (E106).
pub const TYPE_FROM_TURN: u32 = 7;

/// When the search stops.
#[derive(Clone, Copy)]
pub struct Limit {
    /// No new climb, reply search or plan scoring starts after this, and a
    /// climb stops at its next try.
    pub soft: Option<Instant>,
    /// The choice among the plans stops scoring more of them after this.
    pub hard: Option<Instant>,
    /// Where a deep turn ends (E118): the deep step, which follows today's
    /// search, stops at this. Only used with [`DEEP`].
    pub deep: Option<Instant>,
    /// Most plans scored (one try of an action is one) during the climbs. The
    /// tests use it in place of a deadline, so that they are deterministic.
    pub max_evals: u64,
}

/// What the search decided.
#[derive(Default)]
pub struct Thought {
    /// The commands to send, each accepted in order on the state searched.
    pub commands: Vec<Command>,
    /// Climbs started.
    pub climbs: usize,
    /// Plans scored during the climbs (actions tried).
    pub evals: u64,
    /// Replies in the memory at the end.
    pub memory: usize,
    /// Different plans found by the climbs.
    pub plans: usize,
    /// Plans whose replies were searched only for the final choice (E027).
    pub checks: usize,
    /// Whether the climbs ran out of first actions and were then forced to
    /// start with each of the others (E029).
    pub forced: usize,
    /// The final score of the plan played, when the search chose among plans
    /// (E118: a leaf's value); `WIN` for a lethal turn.
    pub score: Option<i64>,
    /// Whether the opening played the turn.
    pub opening: bool,
    /// Whether the plan played starts with the strategic turn (E077).
    pub strategic: bool,
    /// The strategic turn's pieces the plan played holds (E077).
    pub pieces: usize,
}

/// Whether the plan played must have had its own replies searched (E027).
const VERIFY: bool = true;

/// One opponent reply: commands, each kept only if the rules accept it, and
/// how much it hurt the plan it was found for (the evaluation after it, from
/// our seat), lower being worse for us.
#[derive(Clone)]
struct Reply {
    commands: Vec<Command>,
    damage: i64,
}

/// A plan: the commands and the state after them.
#[derive(Clone)]
struct Plan {
    commands: Vec<Command>,
    end: State,
    /// The key of its first action, if any.
    first: Option<u64>,
    /// The opponent's replies to this plan, once searched (E027).
    own: Option<Vec<Reply>>,
}

/// The gain an action had when last tried, by [`key`].
type Gains = HashMap<u64, i64, BuildHasherDefault<FxHasher>>;

struct Search {
    me: usize,
    /// Whether this is the opponent's model, which the type switches never
    /// touch (E106).
    opponent: bool,
    limit: Limit,
    evals: u64,
    /// The best gain each action ever had in an earlier climb: where a new
    /// climb tries the actions first, since the first steps of a climb
    /// resemble those of the one before.
    hints: Gains,
    /// The actions of the climbs' root, generated once: every climb of a
    /// search starts from the same state.
    root_actions: Option<Vec<Action>>,
    /// Whether the strike reserve holds this turn (E069).
    strike: bool,
    /// The strategic layer's guide this turn (E077): its plan and the
    /// objectives' term.
    guide: Option<Guide>,
    /// The deep step's candidates and leaves (E118).
    deep_stats: (usize, usize),
    /// The opponent's units at the start of this search, by cell and
    /// training cost, that [`PREY_SHARE`] credits a plan for removing
    /// (E145): in the turn's search and in the whole turn searches at the
    /// leaves of E120's lean step (`Leaf::Think`), which start from their
    /// own position; empty in the opponent's model, the climbs at the
    /// leaves, and at a share of 0.
    prey: Vec<(usize, i64)>,
    /// The weights the evaluation scores plans with, when not the
    /// evaluation's own (E208's [`REPLY_STYLE`]).
    style: Option<[i64; TERMS]>,
    /// The memory's reply that refuted the plan rated last ([`KILLER_FIRST`]).
    killer: Cell<usize>,
}

/// The strike reserve (E069, stage B of the curriculum in
/// `research/codingame/2026-11-18-zasmu-strategy.md`): when, at the start of
/// the turn, no strike of the opponent's threatens our HQ and our chain of
/// trainings to the enemy HQ (all our units stepping first) is affordable
/// with our gold plus this many turns of income, the search plays no plan
/// that leaves it unaffordable within as many turns. 0 for none (v028,
/// v029); 1 was the probe of E069.
pub const STRIKE_TURNS: i64 = 0;

/// E145: the share, in percent, of the training cost (10 a level) of the
/// opponent's units that a plan of ours removes (their cell taken, or no
/// longer active), added to the plan's score at the root, after the worst
/// modeled reply. Our evaluation rates the cuts it misses lower even if the
/// opponent does nothing, by the upkeep of the units they need and the gold
/// they spend (`research/codingame/2026-12-05-our-cuts.md`). 0: none.
pub const PREY_SHARE: i64 = 25;

/// The blockers offered (E044): towers on our cells that the opponent's
/// remembered replies enter. Towers alone won the screening.
pub const BLOCK_TOWERS: bool = true;
/// Towers also on our free cells next to those cells (a tower guards its
/// neighbours).
pub const BLOCK_NEIGHBOURS: bool = false;
/// A training at this level on those cells when they are empty (`None`:
/// none).
pub const BLOCK_LEVEL: Option<u8> = None;

/// The opponent's units in `state`, by cell and training cost, that
/// [`PREY_SHARE`] credits `me` for removing (E145).
pub(crate) fn prey(state: &State, me: usize) -> Vec<(usize, i64)> {
    state
        .units(1 - me)
        .iter()
        .filter_map(|cell| {
            state
                .unit_at(cell)
                .map(|(_, level)| (cell, 10 * i64::from(level)))
        })
        .collect()
}

/// The training cost of the units of `prey` (the opponent's, by cell and
/// cost) that `end` no longer has: their cell is `me`'s, or no longer
/// active for the opponent (E145).
pub(crate) fn removed_cost(prey: &[(usize, i64)], end: &State, me: usize) -> i64 {
    let (ours, theirs) = (end.owned(me), end.active(1 - me));
    prey.iter()
        .filter(|&&(cell, _)| ours.test(cell) || !theirs.test(cell))
        .map(|&(_, cost)| cost)
        .sum()
}

/// Adds to `out` the blockers of the replies of `memory` (E044), as
/// [`BLOCK_TOWERS`], [`BLOCK_NEIGHBOURS`] and [`BLOCK_LEVEL`] say.
fn blockers(state: &State, memory: &[Reply], out: &mut Vec<Action>) {
    let replies = memory.iter().map(|reply| reply.commands.as_slice());
    blockers_of(
        state,
        replies,
        (BLOCK_TOWERS, knob(24) != 0, (knob(25) > 0).then(|| knob(25) as u8)),
        out,
    );
}

/// Adds to `out` the blockers of the cells of the player to act in `state`
/// that `replies` enter by a training or a move (E044): with `towers`,
/// towers on them (and with `neighbours`, on our free cells next to them);
/// with a `level`, a training at that level on those that are empty; each
/// unless `out` holds the same action already.
pub(crate) fn blockers_of<'a>(
    state: &State,
    replies: impl Iterator<Item = &'a [Command]>,
    (towers, neighbours, level): (bool, bool, Option<u8>),
    out: &mut Vec<Action>,
) {
    let me = state.to_act();
    let mine = state.active(me);
    let mut entered = Bits::EMPTY;
    for reply in replies {
        for command in reply {
            if let Command::Train { x, y, .. } | Command::Move { x, y, .. } = *command {
                let cell = usize::from(y) * SIZE + usize::from(x);
                if mine.test(cell) {
                    entered |= Bits::cell(cell);
                }
            }
        }
    }
    if entered.is_empty() {
        return;
    }
    let free = state.empty_cells() & mine;
    let gold = state.gold(me);
    let push = |command: Command, out: &mut Vec<Action>| {
        if !out.iter().any(|a| a.commands() == [command]) {
            out.push(Action::One(command));
        }
    };
    if towers && gold >= BUILD_COST && state.league().allows_towers() {
        let mut cells = entered;
        if neighbours {
            cells |= entered.neighbours();
        }
        for cell in (cells & free).and_not(state.map().spots).iter() {
            let (x, y) = xy(cell);
            push(Command::BuildTower { x, y }, out);
        }
    }
    if let Some(level) = level.filter(|&level| level <= state.league().max_level()) {
        if gold >= 10 * i64::from(level) {
            for cell in (entered & free).iter() {
                let (x, y) = xy(cell);
                push(Command::Train { level, x, y }, out);
            }
        }
    }
}

/// Whether every command of `commands` is accepted in order by `state`.
fn apply_all(state: &mut State, commands: &[Command]) -> bool {
    commands.iter().all(|&command| state.apply(command))
}

/// A key to remember an action by.
fn key(commands: &[Command]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for command in commands {
        let (kind, a, b, c) = match *command {
            Command::Move { id, x, y } => (1, u64::from(id), x, y),
            Command::Train { level, x, y } => (2, u64::from(level), x, y),
            Command::BuildMine { x, y } => (3, 0, x, y),
            Command::BuildTower { x, y } => (4, 0, x, y),
            Command::Wait => (5, 0, 0, 0),
        };
        let word = kind | a << 8 | u64::from(b) << 40 | u64::from(c) << 48;
        hash = (hash ^ word).wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

/// The state after our plan `end`, the opponent's turn with `reply` and the
/// start of ours.
fn after_reply(end: &State, reply: &[Command]) -> State {
    then_reply(&after_turn(end), reply)
}

/// The state after our plan `end` and the start of the opponent's turn:
/// what every [`after_reply`] to `end` starts from.
fn after_turn(end: &State) -> State {
    let mut next = end.clone();
    next.end_turn();
    next
}

/// [`after_reply`]`(end, reply)` for `turn` = [`after_turn`]`(end)`.
fn then_reply(turn: &State, reply: &[Command]) -> State {
    let mut next = turn.clone();
    next.apply_and_end_turn(reply);
    next
}

/// The plan, a lethal move or chain, that takes the enemy HQ now, if there is
/// one.
fn lethal(state: &State) -> Option<Vec<Command>> {
    let me = state.to_act();
    let target = HQ[1 - me];
    let wins = |trial: &State| trial.outcome() == Some(Outcome::Win(me));
    // A unit next to the HQ steps in.
    for cell in state.movable_units().iter() {
        if state.map().distance(cell, target) != 1 {
            continue;
        }
        let Some((id, _)) = state.unit_at(cell) else {
            continue;
        };
        let (x, y) = xy(target);
        let command = Command::Move { id, x, y };
        let mut trial = state.clone();
        if trial.apply(command) && wins(&trial) {
            return Some(vec![command]);
        }
    }
    let chain = chain_to(state, target, state.gold(me))?;
    let mut trial = state.clone();
    (apply_all(&mut trial, &chain.commands) && wins(&trial)).then_some(chain.commands)
}

/// Whether `seat`'s chain of trainings to the enemy HQ, all its units
/// stepping first, is affordable in `state` with its gold plus `turns`
/// turns of income (E069).
pub(crate) fn strike_within(state: &State, seat: usize, turns: i64) -> bool {
    let cost = cost_to_moving(state, seat, state.units(seat), HQ[1 - seat]);
    cost != UNREACHABLE && state.gold(seat) + turns * state.income(seat) >= cost
}

/// Whether the strike reserve holds in `state`, the start of a turn of the
/// player to act (E069): [`STRIKE_TURNS`] is not 0, the opponent cannot take
/// our HQ at its next turn whatever we do, and our strike is affordable
/// within [`STRIKE_TURNS`] turns.
pub(crate) fn strike_reserve(state: &State) -> bool {
    let me = state.to_act();
    if STRIKE_TURNS == 0 || state.outcome().is_some() {
        return false;
    }
    let mut next = state.clone();
    next.end_turn();
    let threatened =
        next.outcome().is_none() && cost_to(&next, 1 - me, true, HQ[me]) <= next.gold(1 - me);
    !threatened && strike_within(state, me, STRIKE_TURNS)
}

impl Search {
    /// Whether the plan whose state is `end` breaks the strike reserve
    /// (E069): the reserve holds this turn, the plan does not win, and it
    /// leaves our strike unaffordable within [`STRIKE_TURNS`] turns.
    fn breaks_reserve(&self, end: &State) -> bool {
        self.strike
            && end.outcome() != Some(Outcome::Win(self.me))
            && !strike_within(end, self.me, STRIKE_TURNS)
    }

    /// Whether the climbs must stop.
    fn spent(&self) -> bool {
        self.evals >= self.limit.max_evals || self.limit.soft.is_some_and(|t| Instant::now() >= t)
    }

    /// The score of the plan whose state is `end` against `memory`: the worst
    /// evaluation after a reply, or the evaluation of `end` itself with an
    /// empty memory, plus the credit for the prey it removed (E145). The replies are tried most damaging first and the
    /// scoring stops once the score is no more than `bound`, so a result
    /// above `bound` is exact and any other is an upper bound.
    fn score(&mut self, end: &State, memory: &[Reply], bound: i64) -> i64 {
        self.evals += 1;
        self.rate(end, memory, bound)
    }

    fn rate(&self, end: &State, memory: &[Reply], bound: i64) -> i64 {
        if end.outcome() == Some(Outcome::Win(self.me)) {
            return WIN;
        }
        let credit = self.credit(end);
        if memory.is_empty() {
            crate::net::AT.with(|a| a.set(15));
            crate::net::observe(&after_turn(end));
            let value = match crate::net::get() {
                Some(net) => crate::net::after(net, end, self.me),
                None => eval(end, self.me),
            };
            if self.opponent {
                let off = value.saturating_sub(bound.max(-1_000_000));
                crate::net::offer(true, off, || after_turn(end));
            }
            return value.saturating_add(credit);
        }
        let bound = bound.saturating_sub(credit);
        let mut worst = i64::MAX;
        let mut at = 0;
        let turn = after_turn(end);
        let first = self.killer.get().min(memory.len() - 1);
        let order = std::iter::once(first).chain((0..memory.len()).filter(move |&i| i != first));
        for index in order {
            crate::net::AT.with(|a| a.set(index.min(14)));
            let value = self.value(&then_reply(&turn, &memory[index].commands));
            if value < worst {
                worst = value;
                at = index;
            }
            if worst <= bound {
                self.killer.set(index);
                break;
            }
        }
        if !self.opponent {
            let off = if bound < -1_000_000 { 0 } else { worst.saturating_sub(bound) };
            crate::net::offer(false, off, || then_reply(&turn, &memory[at].commands));
        }
        worst.saturating_add(credit)
    }

    /// [`PREY_SHARE`]% of the training cost of the root's opponent units
    /// that the plan ending in `end` removed (E145).
    fn credit(&self, end: &State) -> i64 {
        if self.prey.is_empty() {
            return 0;
        }
        removed_cost(&self.prey, end, self.me) * knob(2) * knob(35) / 100
    }

    /// The evaluation of `state` for us, with the objectives' term of the
    /// guide (E077).
    fn value(&self, state: &State) -> i64 {
        crate::net::observe(state);
        if let Some(net) = crate::net::get() {
            return crate::net::leaf(net, state, self.me);
        }
        let base = match &self.style {
            Some(weights) => eval_with(state, self.me, weights),
            None => eval(state, self.me),
        };
        match &self.guide {
            Some(guide) if state.outcome().is_none() => base + guide.term(state, self.me),
            _ => base,
        }
    }

    /// The typing of a step of a climb from `root`, when [`TYPE_KINDS`] or
    /// [`TYPE_ORDER`] apply to it (E106): ours only, from [`TYPE_FROM_TURN`].
    fn steer(&self, root: &State, cur: &State) -> Option<Steer> {
        // Written as an `if` on the switches, which the bundler folds when
        // they are off (ADR 0068).
        if TYPE_KINDS.is_some() || TYPE_ORDER {
            if !self.opponent && root.game_turn() >= TYPE_FROM_TURN {
                Some(Steer::new(cur))
            } else {
                None
            }
        } else {
            None
        }
    }

    /// Adds the strategic turn's pieces to `actions` (E077).
    fn add_pieces(&self, actions: &mut Vec<Action>) {
        if let Some(guide) = &self.guide {
            for piece in &guide.pieces {
                actions.push(Action::Many(piece.clone()));
            }
        }
    }

    /// One pass over `actions` in `order` from the plan state `cur`: the best
    /// action that scores above `cur_score`, with its state and score. With
    /// `lazy`, stops at the first action whose last gain is no more than the
    /// best gain so far, and says so in the second result. Actions with
    /// `done` set were tried in this step already.
    #[allow(clippy::too_many_arguments)]
    fn pass(
        &mut self,
        cur: &State,
        cur_score: i64,
        actions: &[Action],
        order: &[(i64, usize)],
        done: &mut [bool],
        memory: &[Reply],
        gains: &mut Gains,
        lazy: bool,
    ) -> (Option<(usize, State, i64)>, bool) {
        let mut best = None;
        let mut best_score = cur_score.saturating_add(knob(27) * knob(35));
        for &(old, index) in order {
            if done[index] {
                continue;
            }
            if lazy && old != i64::MAX && old.saturating_mul(knob(28)) <= (best_score - cur_score) * 100 {
                return (best, true);
            }
            if self.spent() {
                return (best, false);
            }
            done[index] = true;
            let commands = actions[index].commands();
            let mut next = cur.clone();
            if !apply_all(&mut next, commands) || self.breaks_reserve(&next) {
                gains.insert(key(commands), i64::MIN / 4);
                continue;
            }
            let score = self.score(&next, memory, best_score);
            gains.insert(key(commands), score - cur_score);
            if score > best_score {
                best_score = score;
                best = Some((index, next, score));
            }
        }
        (best, false)
    }

    /// One climb from `root` against `memory`, never starting with an
    /// action whose key is in `banned`. With `cached`, `root` is the
    /// search's root, whose actions are generated once.
    fn climb(&mut self, root: &State, memory: &[Reply], banned: &[u64], cached: bool) -> Plan {
        let mut first = None;
        let mut cur = root.clone();
        let mut commands = Vec::new();
        let mut cur_score = self.score(&cur, memory, i64::MIN);
        let mut gains = Gains::default();
        let mut actions = Vec::new();
        let mut order = Vec::new();
        let mut steps = 0usize;
        while cur.outcome().is_none() && !self.spent() {
            if commands.is_empty() && cached {
                match &self.root_actions {
                    Some(root_actions) => actions.clone_from(root_actions),
                    None => {
                        let macro_cuts = if self.opponent {
                            (CUT_LENGTH + 2, knob(30) as usize)
                        } else {
                            (knob(9) as usize, knob(10) as usize)
                        };
                        generate_with(&cur, &mut actions, Some(macro_cuts));
                        // The strategic turn as one macro action (E077).
                        if let Some(guide) = self.guide.as_ref().filter(|g| g.offered) {
                            actions.push(Action::Many(guide.plan.clone()));
                        }
                        self.add_pieces(&mut actions);
                        self.root_actions = Some(actions.clone());
                    }
                }
            } else {
                if (steps as i64) < knob(18) {
                    generate(&cur, &mut actions);
                } else {
                    generate_with(&cur, &mut actions, None);
                }
                self.add_pieces(&mut actions);
            }
            blockers(&cur, memory, &mut actions);
            let steer = self.steer(root, &cur);
            if TYPE_KINDS.is_some() {
                if let (Some(steer), Some(k)) = (&steer, TYPE_KINDS) {
                    steer.filter(&cur, k, &mut actions);
                }
            }
            order.clear();
            for (index, action) in actions.iter().enumerate() {
                let k = key(action.commands());
                let old = gains.get(&k).or(self.hints.get(&k)).copied();
                order.push((old.unwrap_or(i64::MAX), index));
            }
            // Highest last gain first, new actions before all, then in the
            // order generated.
            // With [`TYPE_ORDER`], ties go by the prior (E106).
            let mut ranked = false;
            if TYPE_ORDER {
                if let Some(steer) = steer.as_ref() {
                    let priors: Vec<u8> = actions.iter().map(|a| steer.prior(&cur, a)).collect();
                    order.sort_by(|a, b| {
                        (b.0.cmp(&a.0))
                            .then(priors[b.1].cmp(&priors[a.1]))
                            .then(a.1.cmp(&b.1))
                    });
                    ranked = true;
                }
            }
            if !ranked {
                order.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
            }
            let mut done = vec![false; actions.len()];
            if commands.is_empty() {
                for (index, action) in actions.iter().enumerate() {
                    done[index] = banned.contains(&key(action.commands()));
                }
            }
            // A lazy pass, then a full one if the lazy one skipped actions
            // and found no gain.
            let mut best = None;
            for lazy in [true, false] {
                let (found, skipped) = self.pass(
                    &cur, cur_score, &actions, &order, &mut done, memory, &mut gains, lazy,
                );
                best = found;
                if best.is_some() || !skipped {
                    break;
                }
            }
            let Some((index, next, score)) = best else {
                break;
            };
            if commands.is_empty() {
                first = Some(key(actions[index].commands()));
            }
            commands.extend_from_slice(actions[index].commands());
            cur = next;
            cur_score = score;
            steps += 1;
        }
        for (k, gain) in gains {
            let hint = self.hints.entry(k).or_insert(gain);
            *hint = (*hint).max(gain);
        }
        Plan {
            commands,
            end: cur,
            first,
            own: None,
        }
    }

    /// The replies of the opponent to a plan, on `next`, the state after
    /// our turn ends ([`after_turn`]): its lethal chain, its best cuts,
    /// bronze's greedy turn and its own plans ([`REPLY_CLIMBS`] climbs, E207).
    fn replies(&self, next: &State) -> Vec<Vec<Command>> {
        let mut out = Vec::new();
        if next.outcome().is_some() {
            return out;
        }
        let opponent = next.to_act();
        let gold = next.gold(opponent);
        if let Some(chain) = chain_to(next, HQ[self.me], gold) {
            out.push(chain.commands);
        }
        for cut in cuts(next, CUT_LENGTH + knob(6) as usize, gold, knob(5) as usize) {
            out.push(cut.commands);
        }
        let mut greedy = Vec::new();
        greedy_turn(next, &mut greedy);
        out.push(greedy);
        // The opponent's own plan (E019): a climb from its seat, with moves,
        // trainings and cuts, scored by the evaluation from its side.
        let mut theirs = self.theirs(opponent);
        let plan = theirs.climb(next, &[], &[], true);
        let mut banned: Vec<u64> = plan.first.into_iter().collect();
        let mut top = (knob(65) > 0).then(|| plan.clone());
        out.push(plan.commands);
        // E207: more climbs of the opponent's, each barred from the first
        // actions of the ones before, for replies of other kinds.
        let mut climbs = 1;
        while climbs < knob(8) as usize && !banned.is_empty() {
            climbs += 1;
            theirs.evals = 0;
            theirs.limit.max_evals = (knob(7) * knob(33) / 100) as u64;
            if knob(31) != 0 {
                theirs.hints = Gains::default();
            }
            let plan = theirs.climb(next, &[], &banned, true);
            let first = plan.first;
            if let Some(best) = top.as_mut() {
                if theirs.rate(&plan.end, &[], i64::MIN) > theirs.rate(&best.end, &[], i64::MIN) {
                    *best = plan.clone();
                }
            }
            out.push(plan.commands);
            // A climb that found nothing would bar nothing new.
            let Some(first) = first else { break };
            banned.push(first);
        }
        if let Some(best) = top {
            for at in 0..knob(65) as usize {
                theirs.evals = 0;
                theirs.limit.max_evals = knob(7) as u64;
                if let Some(plan) = theirs.without(next, &best.commands, (at, 1), &[]) {
                    out.push(plan.commands);
                }
            }
        }
        // E208: another style of opponent, from the first action it likes.
        if let Some(weights) = REPLY_STYLE {
            theirs.evals = 0;
            theirs.style = Some(weights);
            let plan = theirs.climb(next, &[], &[], true);
            out.push(plan.commands);
        }
        out.retain(|commands| !commands.is_empty());
        out
    }

    /// The opponent's search, in its reply.
    fn theirs(&self, opponent: usize) -> Search {
        Search {
            me: opponent,
            opponent: true,
            limit: Limit {
                max_evals: knob(7) as u64,
                ..self.limit
            },
            evals: 0,
            hints: Gains::default(),
            root_actions: None,
            // The opponent's model keeps no reserve, as before E069.
            strike: false,
            guide: None,
            deep_stats: (0, 0),
            prey: Vec::new(),
            style: None,
            killer: Cell::new(0),
        }
    }

    /// The worst reply known to the plan that ends in `end`, mended: each of its commands is taken
    /// out in turn and the reply climbed on, a better one for the opponent replacing it.
    fn worst_mended(&self, end: &State, known: &[Reply]) -> Option<Reply> {
        let turn = after_turn(end);
        if turn.outcome().is_some() {
            return None;
        }
        let of = |commands: &[Command]| self.value(&then_reply(&turn, commands));
        let (mut value, old) = known.iter().map(|r| (of(&r.commands), &r.commands)).min_by_key(|x| x.0)?;
        let mut commands = old.clone();
        let mut theirs = self.theirs(turn.to_act());
        let (mut at, mut better) = (0, false);
        while at < commands.len() && !theirs.spent() {
            theirs.evals = 0;
            if let Some(plan) = theirs.without(&turn, &commands, (at, 1), &[]) {
                let found = of(&plan.commands);
                if found < value {
                    (value, commands, better) = (found, plan.commands, true);
                }
            }
            at += 1;
        }
        let base = if knob(17) != 0 { of(&[]) } else { 0 };
        better.then(|| Reply { damage: value - base, commands })
    }

    /// The replies to the plan that ends in `end`, each with its damage.
    fn answers(&self, end: &State) -> Vec<Reply> {
        let turn = after_turn(end);
        // E206: measured from the opponent's pass, so that the replies to
        // weak plans do not fill the memory by their plan's weakness alone.
        let base = if knob(17) != 0 {
            self.value(&then_reply(&turn, &[]))
        } else {
            0
        };
        self.replies(&turn)
            .into_iter()
            .map(|commands| {
                let damage = self.value(&then_reply(&turn, &commands)) - base;
                Reply { commands, damage }
            })
            .collect()
    }

    /// A climb from the best of `plans` without its command `at`, which the
    /// climb may not add first; none once `at` is past its end.
    fn mended(&mut self, root: &State, plans: &[Plan], memory: &[Reply], place: &mut (usize, usize)) -> Option<Plan> {
        let mut best: Option<(i64, usize)> = None;
        for (index, plan) in plans.iter().enumerate() {
            let score = self.rate(&plan.end, memory, best.map_or(i64::MIN, |b| b.0));
            if best.is_none_or(|(top, _)| score > top) {
                best = Some((score, index));
            }
        }
        let index = best?.1;
        if place.0 != index + 1 {
            *place = (index + 1, 0);
        }
        let old = &plans[index].commands;
        let mode = knob(36);
        if place.1 >= old.len() {
            return None;
        }
        let at = if mode == 0 { place.1 } else { old.len() - 1 - place.1 };
        place.1 += 1;
        self.without(root, old, if mode == 2 { (at, old.len()) } else { (at, 1) }, memory)
    }

    /// A climb from the plan `old` without its `n` commands from `at` on, the first of which the
    /// climb may not add first.
    fn without(&mut self, root: &State, old: &[Command], (at, n): (usize, usize), memory: &[Reply]) -> Option<Plan> {
        let gone = *old.get(at)?;
        let mut after = root.clone();
        let mut commands = Vec::new();
        for (i, &command) in old.iter().enumerate() {
            if (i < at || i >= at + n) && after.apply(command) {
                commands.push(command);
            }
        }
        if after.outcome().is_some() || self.breaks_reserve(&after) {
            return None;
        }
        self.evals += 1;
        let rest = self.climb(&after, memory, &[key(&[gone])], false);
        commands.extend_from_slice(&rest.commands);
        Some(Plan { commands, end: rest.end, first: None, own: None })
    }

    /// The next mended plan once the first actions have run out: the 6 best plans in order, less
    /// one command, then (`pairs`) less two in a row; `tried` holds the keys of those done.
    fn more(&mut self, root: &State, plans: &[Plan], memory: &[Reply], tried: &mut Vec<u64>, pairs: bool) -> Option<Plan> {
        let mut order: Vec<(i64, usize)> = plans.iter().enumerate().filter(|(_, p)| p.own.is_some()).map(|(i, p)| (self.final_score(p, memory), i)).collect();
        order.sort_by_key(|&(score, i)| std::cmp::Reverse((score, i)));
        order.truncate(6);
        for n in 1..=if pairs { 2 } else { 1 } {
            for &(_, index) in &order {
                let old = &plans[index].commands;
                for at in 0..old.len().saturating_sub(n - 1) {
                    let mut left = old.clone();
                    left.drain(at..at + n);
                    let mark = key(&left) ^ key(&old[at..at + n]).rotate_left(17);
                    if tried.contains(&mark) {
                        continue;
                    }
                    tried.push(mark);
                    if let Some(plan) = self.without(root, old, (at, n), memory) {
                        return Some(plan);
                    }
                }
            }
        }
        None
    }

    /// A climb from `root` forced to start with `action` (E029), or `None`
    /// when the rules refuse it.
    fn forced(&mut self, root: &State, action: &Action, memory: &[Reply]) -> Option<Plan> {
        let mut after = root.clone();
        if !apply_all(&mut after, action.commands()) || self.breaks_reserve(&after) {
            return None;
        }
        self.evals += 1;
        let rest = self.climb(&after, memory, &[], false);
        let mut commands = action.commands().to_vec();
        commands.extend_from_slice(&rest.commands);
        Some(Plan {
            commands,
            end: rest.end,
            first: Some(key(action.commands())),
            own: None,
        })
    }

    /// The score of `plan` for the final choice: the worst over `memory` and
    /// the plan's own replies (E027).
    fn final_score(&self, plan: &Plan, memory: &[Reply]) -> i64 {
        let score = self.rate(&plan.end, memory, i64::MIN);
        let worst = match &plan.own {
            Some(own) if !own.is_empty() => score.min(self.rate(&plan.end, own, i64::MIN)),
            _ => score,
        };
        let share = knob(34);
        if share == 0 || worst.abs() > 5000 * knob(35) || plan.end.outcome().is_some() {
            return worst;
        }
        // The mean over every reply known, none of them worth more than 300
        // points above the worst.
        let turn = after_turn(&plan.end);
        let (mut sum, mut n) = (0, 0);
        for reply in memory.iter().chain(plan.own.iter().flatten()) {
            sum += (self.value(&then_reply(&turn, &reply.commands)) + self.credit(&plan.end)).clamp(worst, worst + 300 * knob(35));
            n += 1;
        }
        if n == 0 { worst } else { worst + (sum / n - worst) * share / 100 }
    }
}

impl Search {
    /// The deep step (E118): the index of the plan to play among `plans`
    /// (scored `scores`, today's choice `today`), compared by what our next
    /// turn can do. The candidates are the `width` best plans and today's; a
    /// candidate's score is the worst over its replies (the memory's and its
    /// own) of the final score of the plan a whole turn search of ours plays
    /// from the state after the reply. The searches share the time to
    /// `limit.deep` evenly, or the tries when there is no clock. On a tie
    /// today's choice wins, then the earlier candidate.
    fn deepen(
        &mut self,
        plans: &[Plan],
        scores: &[Option<i64>],
        memory: &[Reply],
        (today, width): (Option<usize>, usize),
        limit: Limit,
        opening: &mut Planned,
    ) -> Option<usize> {
        let today = today?;
        let score_of = |index: usize| scores[index].unwrap_or(i64::MIN);
        // The best first, the earlier on a tie.
        let mut order: Vec<usize> = (0..plans.len()).collect();
        order.sort_by_key(|&index| std::cmp::Reverse(score_of(index)));
        let mut candidates: Vec<usize> = order.into_iter().take(width).collect();
        if !candidates.contains(&today) {
            candidates.push(today);
        }
        // Each candidate's leaves: the states after its replies.
        let mut leaves: Vec<Vec<State>> = Vec::new();
        for &index in &candidates {
            let plan = &plans[index];
            let mut states = Vec::new();
            if plan.end.outcome().is_none() {
                let mut seen: Vec<&[Command]> = Vec::new();
                let own = plan.own.iter().flatten();
                for reply in memory.iter().chain(own) {
                    if !seen.contains(&reply.commands.as_slice()) {
                        seen.push(&reply.commands);
                        states.push(after_reply(&plan.end, &reply.commands));
                    }
                }
            }
            leaves.push(states);
        }
        let total: usize = leaves.iter().map(Vec::len).sum();
        self.deep_stats = (candidates.len(), total);
        let mut left = total;
        let mut best: Option<(i64, bool, usize)> = None;
        for (rank, &index) in candidates.iter().enumerate() {
            // A plan with no replies to search keeps its final score.
            let mut deep = if leaves[rank].is_empty() {
                self.final_score(&plans[index], memory)
            } else {
                i64::MAX
            };
            for leaf in &leaves[rank] {
                let value = self.leaf_value(leaf, limit, left, opening);
                left -= 1;
                deep = deep.min(value);
            }
            let key = (deep, index == today, std::cmp::Reverse(rank));
            let better = best.is_none_or(|(d, t, r)| key > (d, t, std::cmp::Reverse(r)));
            if better {
                best = Some((deep, index == today, rank));
            }
        }
        best.map(|(_, _, rank)| candidates[rank])
    }

    /// The value of the leaf `state`, the start of our next turn: the final
    /// score of the plan a turn search of ours plays from it, within an even
    /// share of the deep time (or tries) left for the `left` leaves not yet
    /// searched.
    fn leaf_value(&self, state: &State, limit: Limit, left: usize, opening: &mut Planned) -> i64 {
        if state.outcome().is_some() {
            return self.value(state);
        }
        let share = left.max(1);
        let leaf_limit = match limit.deep {
            Some(deep) => {
                let now = Instant::now();
                let room = deep.saturating_duration_since(now).div_f64(share as f64);
                Limit {
                    soft: Some(now + room.mul_f64(0.6)),
                    hard: Some(now + room),
                    deep: None,
                    max_evals: u64::MAX,
                }
            }
            None => Limit {
                soft: None,
                hard: None,
                deep: None,
                max_evals: (limit.max_evals / share as u64).max(1),
            },
        };
        let thought = think_in(state, leaf_limit, opening, None, (None, None));
        thought.score.unwrap_or_else(|| self.value(state))
    }
}

/// E152: among the plans scored within `near` of `top`, their replies
/// searched, the one with the best `mean`, if it is not the best plan `index`
/// itself; on a tie the best plan, then the earlier plan.
pub(crate) fn near_choice(
    scores: &[Option<i64>],
    searched: &[bool],
    (top, index): (i64, usize),
    near: i64,
    mut mean: impl FnMut(usize) -> i64,
) -> Option<usize> {
    let mut chosen = (mean(index), index);
    for (other, score) in scores.iter().enumerate() {
        let close = score.is_some_and(|score| score >= top.saturating_sub(near));
        if other == index || !close || !searched[other] {
            continue;
        }
        let value = mean(other);
        if value > chosen.0 {
            chosen = (value, other);
        }
    }
    (chosen.1 != index).then_some(chosen.1)
}

/// `limit` with its clock and its tries cut to `share`% of what is left.
fn lean_limit(limit: Limit, share: u32) -> Limit {
    let now = Instant::now();
    let part = f64::from(share) / 100.0;
    let cut = |t: Instant| now + t.saturating_duration_since(now).mul_f64(part);
    Limit {
        soft: limit.soft.map(cut),
        hard: limit.hard.map(cut),
        deep: None,
        max_evals: (u128::from(limit.max_evals) * u128::from(share) / 100).max(1) as u64,
    }
}

impl Search {
    /// E152: among the plans scored within `near` points of the best's
    /// `top`, its own replies searched, the one whose `worst` worst replies
    /// (the memory's and its own, by the evaluation after each) have the best
    /// mean, if it is not the best plan `index` itself.
    fn near_tie(
        &self,
        plans: &[Plan],
        scores: &[Option<i64>],
        memory: &[Reply],
        (top, index): (i64, usize),
        (near, worst): (i64, usize),
    ) -> Option<usize> {
        let mean = |plan: &Plan| {
            if plan.end.outcome() == Some(Outcome::Win(self.me)) {
                return WIN;
            }
            let credit = self.credit(&plan.end);
            let own = plan.own.as_deref().unwrap_or(&[]);
            let mut values: Vec<i64> = memory
                .iter()
                .chain(own)
                .map(|reply| self.value(&after_reply(&plan.end, &reply.commands)))
                .collect();
            if values.is_empty() {
                return self.value(&plan.end).saturating_add(credit);
            }
            values.sort_unstable();
            values.truncate(worst.max(1));
            let sum: i64 = values.iter().fold(0i64, |a, &v| a.saturating_add(v));
            (sum / values.len() as i64).saturating_add(credit)
        };
        let searched: Vec<bool> = plans.iter().map(|plan| plan.own.is_some()).collect();
        near_choice(scores, &searched, (top, index), near, |i| mean(&plans[i]))
    }

    /// The lean deep step (E119): the index of the plan to play among
    /// `plans`, or `None` to keep today's choice. The candidates are today's
    /// choice, then the best scored others, `lean.candidates` in all. A
    /// candidate's leaves are the states after its `lean.replies` most
    /// damaging replies (the memory's and its own, by the evaluation after
    /// each from our seat); its deep score is the worst leaf, and only a
    /// candidate with all its leaves done is compared. The leaves share the
    /// time to `full.hard` evenly, each taking the time left divided by the
    /// leaves left; with no clock, the tries `full` keeps beyond today's
    /// share, in the same proportions. On a tie today's choice wins, then the
    /// earlier candidate.
    fn lean_step(
        &self,
        plans: &[Plan],
        scores: &[Option<i64>],
        memory: &[Reply],
        (today, lean): (Option<usize>, Lean),
        (full, opening): (Limit, &mut Planned),
    ) -> Option<usize> {
        let today = today?;
        // E122: the deep step's own hard limit, LEAN_MARGIN_US before the turn's.
        let margin =
            Duration::from_secs_f64(LEAN_MARGIN_US / 1e6 * cg_core::time::time_scale().min(100.0));
        let full = Limit {
            hard: full
                .hard
                .map(|hard| hard.checked_sub(margin).unwrap_or(hard)),
            ..full
        };
        // The leaf's kind, read from the switch.
        let kind = if lean.leaf == Leaf::Climb {
            Leaf::Climb
        } else {
            Leaf::Think
        };
        let mut order: Vec<usize> = (0..plans.len())
            .filter(|&index| index != today && scores[index].is_some() && (knob(59) == 0 || plans[index].own.is_some()))
            .collect();
        order.sort_by_key(|&index| std::cmp::Reverse(scores[index]));
        let candidates: Vec<usize> = std::iter::once(today)
            .chain(order)
            .take(if knob(69) > 0 && plans.first().is_some_and(|p| i64::from(p.end.game_turn()) <= knob(68)) { knob(69) as usize } else { lean.candidates.max(1) })
            .collect();
        // Each candidate's leaves, the worst for it first.
        let mut leaves: Vec<Vec<State>> = Vec::new();
        for &index in &candidates {
            let plan = &plans[index];
            let mut rated: Vec<(i64, State)> = Vec::new();
            if plan.end.outcome().is_none() {
                let mut seen: Vec<&[Command]> = Vec::new();
                let own = plan.own.iter().flatten();
                for reply in memory.iter().chain(own) {
                    if !seen.contains(&reply.commands.as_slice()) {
                        seen.push(&reply.commands);
                        let after = after_reply(&plan.end, &reply.commands);
                        rated.push((self.value(&after), after));
                    }
                }
            }
            // Stable: the memory's order on a tie.
            rated.sort_by_key(|(damage, _)| *damage);
            rated.truncate(lean.replies.max(1));
            leaves.push(rated.into_iter().map(|(_, after)| after).collect());
        }
        let total: usize = leaves.iter().map(Vec::len).sum();
        let tries = if lean.free {
            u128::from(full.max_evals) * FREE_TRIES_PCT / 100
        } else {
            u128::from(full.max_evals) * u128::from(100 - lean.share.min(100)) / 100
        };
        let min_think =
            Duration::from_secs_f64(MIN_THINK_US / 1e6 * cg_core::time::time_scale().min(100.0));
        let each = (tries / total.max(1) as u128).max(1) as u64;
        // The turns played out after each leaf: the same for all, the most that leaves each search
        // its least time.
        let least = if knob(63) > 0 {
            Duration::from_secs_f64(knob(63) as f64 / 1e6 * cg_core::time::time_scale().min(100.0))
        } else {
            min_think
        };
        let now = Instant::now();
        let until = plans.first().is_some_and(|p| i64::from(p.end.game_turn()) <= knob(68));
        let line = (0..=if until && kind == Leaf::Think { knob(67) as u32 } else { 0 })
            .rev()
            .find(|&line| {
                line == 0
                    || full.hard.is_none_or(|hard| {
                        hard.saturating_duration_since(now) >= least * (2 * line + 1) * total as u32
                    })
            })
            .unwrap_or(0);
        LINES.with(|l| {
            let mut n = l.get();
            n[line as usize] += 1;
            l.set(n);
        });
        let mut left = total;
        let mut best: Option<(i64, bool, usize)> = None;
        for (rank, &index) in candidates.iter().enumerate() {
            let mut deep = if leaves[rank].is_empty() {
                self.final_score(&plans[index], memory)
            } else {
                i64::MAX
            };
            // Whether the time left gives each leaf a whole turn search
            // (E120, free time only).
            let fits = |left: usize| match full.hard {
                Some(hard) if lean.free => {
                    hard.saturating_duration_since(Instant::now())
                        .div_f64(left.max(1) as f64)
                        >= min_think
                }
                _ => true,
            };
            let mut kind = kind;
            let mut complete = true;
            if knob(63) == 0 && lean.free && kind == Leaf::Think && !leaves[rank].is_empty() && !fits(left) {
                if lean.leaf == Leaf::Fit {
                    kind = Leaf::Climb;
                } else if rank == 0 {
                    // Today's choice cannot be checked: nothing is compared.
                    return None;
                } else {
                    left -= leaves[rank].len();
                    continue;
                }
            }
            for leaf in &leaves[rank] {
                if full.hard.is_some_and(|hard| Instant::now() >= hard) {
                    return best.map(|(_, _, rank)| candidates[rank]);
                }
                if knob(63) > 0 && best.is_some_and(|(top, _, _)| deep <= top) {
                    break;
                }
                if knob(63) == 0 && kind == Leaf::Think && !fits(left) {
                    complete = false;
                    left -= 1;
                    continue;
                }
                let mut leaf_limit = Limit {
                    soft: None,
                    hard: None,
                    deep: None,
                    max_evals: each,
                };
                if let Some(hard) = full.hard {
                    let now = Instant::now();
                    let mut room = hard
                        .saturating_duration_since(now)
                        .div_f64(left.max(1) as f64);
                    if knob(63) > 0 {
                        let whole = least * (2 * line + 1);
                        if whole > hard.saturating_duration_since(now) {
                            // No time for this leaf: its candidate is not compared.
                            return best.map(|(_, _, rank)| candidates[rank]);
                        }
                        room = whole;
                    }
                    let soft = if kind == Leaf::Think { 0.6 } else { 0.9 };
                    leaf_limit.soft = Some(now + room.mul_f64(soft));
                    leaf_limit.hard = Some(now + room);
                    leaf_limit.max_evals = u64::MAX;
                }
                let value = if line > 0 {
                    self.lean_line(leaf, line, leaf_limit, opening)
                } else {
                    self.lean_leaf(leaf, kind, leaf_limit, opening)
                };
                left -= 1;
                deep = deep.min(value);
            }
            if !complete {
                if rank == 0 {
                    // Today's choice cannot be checked: nothing is compared.
                    return None;
                }
                continue;
            }
            let key = (deep, index == today, std::cmp::Reverse(rank));
            let better = best.is_none_or(|(d, t, r)| key > (d, t, std::cmp::Reverse(r)));
            if better {
                best = Some((deep, index == today, rank));
            }
        }
        best.map(|(_, _, rank)| candidates[rank])
    }

    /// The value of the leaf `state`, the start of our next turn, once both sides have played
    /// `line` whole turns more, each by a turn search in an even share of `limit`: the score of
    /// our turn at the end.
    fn lean_line(&self, state: &State, line: u32, limit: Limit, opening: &mut Planned) -> i64 {
        let searches = 2 * line + 1;
        let mut state = state.clone();
        for step in 0..searches {
            if state.outcome().is_some() {
                break;
            }
            let now = Instant::now();
            let share = |t: Instant| now + t.saturating_duration_since(now) / (searches - step);
            let limit = Limit {
                soft: limit.hard.map(|t| now + (share(t) - now).mul_f64(0.6)),
                hard: limit.hard.map(share),
                deep: None,
                max_evals: if limit.hard.is_some() { u64::MAX } else { (limit.max_evals / u64::from(searches)).max(1) },
            };
            let thought = think_in(&state, limit, opening, None, (None, None));
            if step + 1 == searches {
                return thought.score.unwrap_or_else(|| self.value(&state));
            }
            state.apply_and_end_turn(&thought.commands);
        }
        self.value(&state)
    }

    /// The value of the leaf `state`, the start of our next turn, within
    /// `limit`.
    fn lean_leaf(&self, state: &State, kind: Leaf, limit: Limit, opening: &mut Planned) -> i64 {
        if state.outcome().is_some() {
            return self.value(state);
        }
        match kind {
            Leaf::Think => {
                let thought = think_in(state, limit, opening, None, (None, None));
                thought.score.unwrap_or_else(|| self.value(state))
            }
            Leaf::Climb | Leaf::Fit => {
                if lethal(state).is_some() {
                    return WIN;
                }
                let mut search = Search {
                    me: self.me,
                    opponent: false,
                    limit,
                    evals: 0,
                    hints: Gains::default(),
                    root_actions: None,
                    strike: strike_reserve(state),
                    guide: None,
                    deep_stats: (0, 0),
                    prey: Vec::new(),
                    style: None,
                    killer: Cell::new(0),
                };
                let plan = search.climb(state, &[], &[], true);
                search.rate(&plan.end, &[], i64::MIN)
            }
        }
    }
}

/// The replies already found for a plan that ends in the same position as
/// `end` (E126): plans whose commands differ only in their order often do,
/// and the replies depend on the position alone.
fn known_answers(plans: &[Plan], end: &State) -> Option<Vec<Reply>> {
    plans
        .iter()
        .find(|p| p.own.is_some() && p.end.same_position(end))
        .and_then(|p| p.own.clone())
}

/// Adds the replies `found` that the memory does not hold, then keeps the
/// [`MEMORY_CAP`] most damaging. Whether the memory changed.
fn remember(found: &[Reply], memory: &mut Vec<Reply>) -> bool {
    let before: Vec<_> = memory.iter().map(|r| r.commands.clone()).collect();
    for reply in found {
        if memory.iter().any(|r| r.commands == reply.commands) {
            continue;
        }
        memory.push(reply.clone());
    }
    // Stable: the older reply stays first on a tie.
    memory.sort_by_key(|reply| reply.damage);
    memory.truncate(knob(0) as usize);
    memory.iter().map(|r| &r.commands).ne(&before)
}

/// The commands to play in `state` for the player to act, within `limit`;
/// `opening` plays until the middle game (`ice_and_fire_opening::middle`).
pub fn think(state: &State, limit: Limit, opening: &mut Planned) -> Thought {
    think_with(state, limit, opening, None)
}

/// [`think`] with the strategic layer's guide for the turn (E077): its plan
/// offered as a macro action or as the first climb's start, and the
/// objectives' term added to the score.
pub fn think_with(
    state: &State,
    limit: Limit,
    opening: &mut Planned,
    guide: Option<Guide>,
) -> Thought {
    // E141: the turn the bot plays only (the deep step's and the replies'
    // searches call `think_in`), the lethal chain first.
    let window = crate::mines::in_window(state.game_turn());
    let spent = (crate::mines::EVEN != 0
        && crate::mines::even_window(state.game_turn())
        && lethal(state).is_none())
    .then(|| crate::mines::spend(state))
    .filter(|(_, mines)| !mines.is_empty());
    let start = spent.as_ref().map_or(state, |(after, _)| after);
    let seeded = (crate::mines::SPOT_SEED != 0
        && crate::mines::even_window(state.game_turn())
        && lethal(start).is_none())
    .then(|| crate::mines::seed(start))
    .filter(|(_, units)| !units.is_empty());
    let start = seeded.as_ref().map_or(start, |(after, _)| after);
    let invested = (window && crate::mines::INVEST != 0 && lethal(start).is_none())
        .then(|| crate::mines::invest(start))
        .filter(|(_, mines)| !mines.is_empty());
    let base = invested.as_ref().map_or(start, |(after, _)| after);
    let mut thought = think_in(base, limit, opening, guide, (DEEP, LEAN_DEPTH.map(|l| Lean { candidates: knob(13) as usize, replies: knob(14) as usize, ..l })));
    if let Some((_, mines)) = invested {
        thought.commands.splice(0..0, mines);
    }
    if let Some((_, units)) = seeded {
        thought.commands.splice(0..0, units);
    }
    if let Some((_, mines)) = spent {
        thought.commands.splice(0..0, mines);
    }
    if window && crate::mines::TOWER_TO_MINE && !thought.opening {
        thought.commands = crate::mines::tower_to_mine(state, &thought.commands);
    }
    thought
}

/// [`think_with`] with the deep step's width: `deep` is [`DEEP`] for a turn
/// and `None` inside the deep step's own searches (E118), never recursive.
fn think_in(
    state: &State,
    limit: Limit,
    opening: &mut Planned,
    guide: Option<Guide>,
    (deep, lean): (Option<usize>, Option<Lean>),
) -> Thought {
    let me = state.to_act();
    let begun = Instant::now();
    let mut thought = Thought::default();
    if state.outcome().is_some() {
        return thought;
    }
    if let Some(commands) = lethal(state) {
        thought.commands = commands;
        thought.score = Some(WIN);
        return thought;
    }
    // A time between the soft and the hard limit.
    let at = |share: f64| match (limit.soft, limit.hard) {
        (Some(soft), Some(hard)) => Some(soft + (hard - soft).mul_f64(share)),
        _ => None,
    };
    if i64::from(state.game_turn()) >= knob(16) {
        opening.end();
    }
    if opening.playing(state) {
        // The opening's choice stops at 76% of the turn: the hard limit is
        // the whole budget.
        let commands = opening.turn(state, at(0.4));
        let buys = commands.iter().any(|command| {
            matches!(
                command,
                Command::Train { .. } | Command::BuildMine { .. } | Command::BuildTower { .. }
            )
        });
        let idle = HANDOVER_IDLE
            && !buys
            && state.game_turn() >= HANDOVER_IDLE_FROM
            && state.gold(me) >= HANDOVER_GOLD;
        if !idle {
            thought.opening = true;
            thought.commands = commands;
            return thought;
        }
        // The opening would keep its gold: the search plays from here on.
        opening.end();
    }
    // A lean deep turn (E119) gives today's search a share of the turn.
    let full = limit;
    // A free-time one (E120) leaves today's search all of it.
    let limit = lean
        .filter(|lean| !lean.free)
        .map_or(limit, |lean| lean_limit(limit, lean.share));
    let at = |share: f64| match (limit.soft, limit.hard) {
        (Some(soft), Some(hard)) => Some(soft + (hard - soft).mul_f64(share)),
        _ => None,
    };
    let mut search = Search {
        me,
        opponent: false,
        limit: Limit {
            soft: match (limit.hard, lean) {
                (Some(hard), Some(_)) if knob(64) != 93 => Some(begun + hard.saturating_duration_since(begun).mul_f64(knob(64) as f64 / 100.0)),
                _ => at(CLIMB_SHARE),
            },
            ..limit
        },
        evals: 0,
        hints: Gains::default(),
        root_actions: None,
        strike: strike_reserve(state),
        guide,
        deep_stats: (0, 0),
        prey: if knob(2) > 0 {
            prey(state, me)
        } else {
            Vec::new()
        },
        style: None,
        killer: Cell::new(0),
    };
    let mut memory = Vec::new();
    let mut plans: Vec<Plan> = Vec::new();
    let mut banned = Vec::new();
    // Set when no first action left improves the plan (E029).
    let mut exhausted = false;
    let mut forced: Vec<Action> = Vec::new();
    // E200: the best final score of the plans whose replies were searched.
    let mut incumbent: Option<i64> = None;
    let mut place = (0, 0);
    // The first climb starts with the strategic turn (E077).
    let mut start = search
        .guide
        .as_ref()
        .filter(|g| g.start)
        .map(|g| Action::Many(g.plan.clone()));
    let mut tried: Vec<u64> = Vec::new();
    let extra = lean.is_some() && knob(61) != 0;
    while (extra || thought.climbs < knob(1) as usize) && (plans.is_empty() || !search.spent()) {
        let started = match start.take() {
            Some(action) => search.forced(state, &action, &memory),
            None => None,
        };
        let every = knob(32) as usize;
        let mend = if every > 0 && thought.climbs >= 2 && thought.climbs % every == every - 1 {
            search.mended(state, &plans, &memory, &mut place)
        } else {
            None
        };
        let mut mending = mend.is_some();
        let plan = if let Some(plan) = started {
            plan
        } else if let Some(plan) = mend {
            plan
        } else if extra && (thought.climbs >= knob(1) as usize || exhausted && forced.is_empty()) {
            mending = true;
            match search.more(state, &plans, &memory, &mut tried, knob(61) == 2) {
                Some(plan) => plan,
                None => break,
            }
        } else if exhausted {
            let Some(action) = forced.pop() else {
                break;
            };
            match search.forced(state, &action, &memory) {
                Some(plan) => plan,
                None => continue,
            }
        } else {
            search.climb(state, &memory, &banned, true)
        };
        thought.climbs += 1;
        // A climb that ends on a plan found before has nothing new to learn.
        let same = plans.iter().any(|p| p.commands == plan.commands);
        let first = plan.first;
        // Out of time, the plan is kept and no reply searched yet.
        let stop = search.spent();
        let mut plan = plan;
        let mut more = false;
        // E200: a plan already below the best searched one by the margin
        // keeps its replies unsearched.
        let weak = match ((knob(4) >= 0).then(|| knob(4) * knob(35)), incumbent) {
            (Some(margin), Some(top)) => {
                let bound = top.saturating_sub(margin);
                !stop && !same && search.rate(&plan.end, &memory, bound) <= bound
            }
            _ => false,
        };
        if !stop && !same && !weak {
            let found =
                known_answers(&plans, &plan.end).unwrap_or_else(|| search.answers(&plan.end));
            more = remember(&found, &mut memory);
            plan.own = Some(found);
            if knob(4) >= 0 {
                let score = search.final_score(&plan, &memory);
                incumbent = Some(incumbent.map_or(score, |top| top.max(score)));
            }
        }
        if !same {
            plans.push(plan);
        }
        if stop {
            break;
        }
        // A climb against the same memory would find the same plan again:
        // the next one starts elsewhere (E014). When the plan was empty, no
        // first action left improves it: the next climbs are forced to start
        // with each of the others, the best gain so far first (E029).
        if !more && !exhausted && !mending {
            match first {
                Some(first) => banned.push(first),
                None => {
                    exhausted = true;
                    forced = search.root_actions.clone().unwrap_or_default();
                    forced.retain(|a| !banned.contains(&key(a.commands())));
                    let steer = search.steer(state, state);
                    if TYPE_KINDS.is_some() {
                        if let (Some(steer), Some(k)) = (&steer, TYPE_KINDS) {
                            steer.filter(state, k, &mut forced);
                        }
                    }
                    let gain = |a: &Action| {
                        search
                            .hints
                            .get(&key(a.commands()))
                            .copied()
                            .unwrap_or(i64::MIN)
                    };
                    // Stable, so that ties keep the generator's order; the
                    // best gain last, since the climbs pop from the end.
                    let mut ranked = false;
                    if TYPE_ORDER {
                        if let Some(steer) = steer.as_ref() {
                            forced.sort_by_key(|a| (gain(a), steer.prior(state, a)));
                            ranked = true;
                        }
                    }
                    if !ranked {
                        forced.sort_by_key(gain);
                    }
                }
            }
        }
    }
    // E120: whether today's search ended before its limits.
    let ended_early = !search.spent() || knob(64) != 93;
    thought.forced = usize::from(exhausted);
    thought.evals = search.evals;
    thought.memory = memory.len();
    thought.plans = plans.len();

    // The plan that scores best against the whole memory and its own
    // replies, the latest on a tie. The latest is always scored; earlier ones
    // while time remains.
    let late = || limit.hard.is_some_and(|t| Instant::now() >= t);
    let mut scores: Vec<Option<i64>> = vec![None; plans.len()];
    for index in (0..plans.len()).rev() {
        if index + 1 < plans.len() && late() {
            break;
        }
        scores[index] = Some(search.final_score(&plans[index], &memory));
    }
    let pick = |scores: &[Option<i64>]| {
        let mut best: Option<(i64, usize)> = None;
        for (index, score) in scores.iter().enumerate().rev() {
            if let Some(score) = *score {
                if best.is_none_or(|(top, _)| score > top) {
                    best = Some((score, index));
                }
            }
        }
        best
    };
    let mut best = pick(&scores);
    // The plan played must have had its replies searched (E027): until the
    // best has, its replies are searched in the time left, the opponent's
    // climb stopping at the hard limit, and the choice made again.
    search.limit.soft = limit.hard;
    while let Some((_, index)) = best {
        if !VERIFY || plans[index].own.is_some() || late() {
            break;
        }
        let found = known_answers(&plans, &plans[index].end)
            .unwrap_or_else(|| search.answers(&plans[index].end));
        plans[index].own = Some(found);
        thought.checks += 1;
        scores[index] = Some(search.final_score(&plans[index], &memory));
        best = pick(&scores);
    }
    // E152: a near tie is broken by the mean of the plans' worst replies.
    if let (Some((near, worst)), Some((top, index))) = (Some((knob(3) * knob(35), knob(19) as usize)), best) {
        if !late() {
            if let Some(other) =
                search.near_tie(&plans, &scores, &memory, (top, index), (near, worst))
            {
                best = Some((scores[other].unwrap_or(i64::MIN), other));
            }
        }
    }
    // The plan chosen against harder replies (E221), until it stands.
    if lean.is_some() && knob(62) > 0 {
        search.limit.soft = limit.soft;
        for _ in 0..knob(62) {
            let Some((_, index)) = best else { break };
            if plans[index].end.outcome().is_some() || search.spent() || late() {
                break;
            }
            if plans[index].own.is_none() {
                plans[index].own = Some(search.answers(&plans[index].end));
            }
            let known: Vec<Reply> = memory.iter().chain(plans[index].own.iter().flatten()).cloned().collect();
            let Some(found) = search.worst_mended(&plans[index].end, &known) else { break };
            for (plan, score) in plans.iter().zip(scores.iter_mut()) {
                if let Some(score) = score {
                    *score = (*score).min(search.rate(&plan.end, std::slice::from_ref(&found), i64::MIN));
                }
            }
            memory.push(found);
            best = pick(&scores);
        }
        search.limit.soft = limit.hard;
    }
    if let Some(lean) = lean.filter(|lean| !lean.free || ended_early) {
        let today = best.map(|(_, index)| index);
        let chosen = search.lean_step(&plans, &scores, &memory, (today, lean), (full, opening));
        if let Some(index) = chosen {
            best = Some((scores[index].unwrap_or(i64::MIN), index));
        }
    } else if let Some(width) = deep {
        let started = Instant::now();
        for (index, score) in scores.iter_mut().enumerate() {
            score.get_or_insert_with(|| search.final_score(&plans[index], &memory));
        }
        best = pick(&scores);
        let today = best.map(|(_, index)| index);
        let deep_best = search.deepen(&plans, &scores, &memory, (today, width), limit, opening);
        if let Some(index) = deep_best {
            best = Some((scores[index].unwrap_or(i64::MIN), index));
        }
        eprintln!(
            "DEEP turn={} candidates={} leaves={} differs={} ms={:.1}",
            state.game_turn(),
            search.deep_stats.0,
            search.deep_stats.1,
            u8::from(deep_best.is_some() && deep_best != today),
            started.elapsed().as_secs_f64() * 1000.0
        );
    }
    // After the deep step, whose leaf searches observe theirs first: the
    // turn's own search is the one recorded.
    #[cfg(feature = "analysis")]
    judge::observe(&search, state, &memory, best);
    thought.score = best.map(|(score, _)| score);
    if let Some((_, index)) = best {
        thought.strategic = search
            .guide
            .as_ref()
            .is_some_and(|g| !g.plan.is_empty() && plans[index].commands.starts_with(&g.plan));
        thought.pieces = search.guide.as_ref().map_or(0, |g| {
            g.pieces
                .iter()
                .filter(|p| p.iter().all(|c| plans[index].commands.contains(c)))
                .count()
        });
        // Each command is checked once more, in order, on a scratch copy.
        let mut scratch = state.clone();
        for &command in &plans[index].commands {
            if scratch.apply(command) {
                thought.commands.push(command);
            }
        }
    }
    thought
}
