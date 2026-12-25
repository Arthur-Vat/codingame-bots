//! The plan search (see the crate's docs): lethal first, then hill climbing over actions against a memory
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

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::hash::BuildHasherDefault;
use std::time::{Duration, Instant};

use crate::cuts::cuts;
use ice_and_fire_engine::state::BUILD_COST;
use ice_and_fire_engine::{Bits, Command, Outcome, State, HQ, SIZE};
use ice_and_fire_policy::greedy_turn;
use ice_and_fire_tactics::chain::chain_to;
use ice_and_fire_tactics::cut::{holdings, FxHasher};
use ice_and_fire_tactics::eval::WIN;

use crate::actions::{generate, generate_with, xy, Action, CUT_LENGTH, MACRO_CUTS};
use crate::eval::eval_words;
use crate::net;

#[cfg(feature = "analysis")]
pub mod judge;

/// How many times the caps below are multiplied: 1 at CodinGame's limits.
/// A teacher (E117) thinks `THINK_SCALE` times longer and scales its caps
/// with it, since at CodinGame's caps most of its turns end at a cap.
const CAP_SCALE: usize = 1;
/// Cells added to the opponent's cuts in its replies, beyond our own
/// `CUT_LENGTH` (E117's teacher): 0 before E211.
const REPLY_CUT_EXTRA: usize = 2;
/// The deep step (E119, E120): it runs in the time the search leaves before
/// the hard limit (with `CG_FIXED_ITERS`, in [`FREE_TRIES_PCT`]% more tries),
/// only when the search ended before its time limit and its tries (at the
/// climb cap or out of first actions). A leaf that would get less than
/// [`MIN_THINK_US`] is skipped, and its candidate not compared; when the
/// search's choice cannot be checked in full, it is played.
#[derive(Clone, Copy)]
pub struct Lean {
    /// The candidates compared: the search's choice and the best others by
    /// its score.
    pub candidates: usize,
    /// The most damaging replies of each candidate searched: its own and the
    /// memory's, without repeats, the worst for the candidate first.
    pub replies: usize,
}

/// E120: the smallest time, in microseconds at CodinGame's time scale
/// (multiplied by `CG_TIME_SCALE`), a leaf of the deep step
/// gets; with less, the leaf is skipped.
const MIN_THINK_US: f64 = 1000.0;
/// E222: the first turns' search ends long before its time. Up to game turn
/// [`LINE_UNTIL`], the deep step plays this many whole turns out after each
/// leaf, both sides by turn searches of ours; fewer when the time left does
/// not give each of these searches [`MIN_THINK_US`].
const LINE: u32 = 4;
/// The last game turn on which the deep step plays [`LINE`] turns out.
const LINE_UNTIL: u32 = 2;
/// E120: with `CG_FIXED_ITERS`, the tries of a free-time deep step, in
/// percent of the tries of today's search.
const FREE_TRIES_PCT: u128 = 50;
/// E122: how long before the turn's hard limit, in microseconds at
/// CodinGame's time scale, the free-time deep step stops, so that a stall of
/// CodinGame's machine near the end of a turn is less likely to time it out.
/// 0 for none.
const LEAN_MARGIN_US: f64 = 4000.0;

/// The deep step (E120): the candidates' leaves are searched one candidate
/// after the other, the search's choice first, each leaf by a whole turn
/// search of ours, with the time left divided by the leaves left. 2
/// candidates before E220, 3 before E221.
pub const LEAN_DEPTH: Lean = Lean {
    candidates: 6,
    replies: 2,
};
/// E152: the near ties of today's choice. A plan whose score (its worst
/// reply) is within the first number, in points, of the best plan's, and
/// whose own replies were searched, can be played instead: the one with the
/// best mean of its worst replies, as many as the second number, among the
/// memory's and its own; on a tie the best plan stays. `None`: v041, the best
/// score alone. 15 points before E220.
pub const NEAR_TIE: Option<(i64, usize)> = Some((7, 99));

/// E206: whether a reply's damage, by which the memory keeps the
/// [`MEMORY_CAP`] most damaging, is the evaluation after it less the
/// evaluation after the opponent passes, rather than the evaluation after it
/// alone (false before E206, true since E211).
const RELATIVE_DAMAGE: bool = true;

/// E215: whether a plan's rating tries first the remembered reply that
/// refuted the plan rated before it (a score at or below the bound), then the
/// others in the memory's order: the same plans pass, in fewer evaluations,
/// and only the scores of the plans refuted change (upper bounds, which the
/// climbs keep as gains); false before E215, true since v046.
const KILLER_FIRST: bool = true;

/// Replies kept in the memory: 8 before E211, 12 before E221.
pub(crate) const MEMORY_CAP: usize = 20 * CAP_SCALE;
/// The opponent's best cuts added to the memory after a climb.
const REPLY_CUTS: usize = 3 * CAP_SCALE;
/// E223: plans checked at the final choice against the cuts that begin with
/// moves; 0 checks none.
const STEPPED: usize = 3;
/// The time that one such check may take, in microseconds.
const STEPPED_US: f64 = 2500.0;
/// E223: pairs of a training and a cut that need not touch, offered to our own
/// climbs at the turn's root.
const STRIKES: usize = 4;
/// Most climbs in one turn: 32 before E199.
pub(crate) const MAX_CLIMBS: usize = 56 * CAP_SCALE;

/// E220: from the third climb on, one climb in this many mends the best plan
/// so far ([`Search::mended`]); 0 for none (v048).
pub(crate) const MEND_EVERY: usize = 2;
/// E200: a new plan whose score against the memory is no more than the best
/// final score of the plans whose replies were searched, less this margin in
/// points, has its own replies left unsearched, and its first action banned
/// as after a climb that learns nothing; the plan played still has its
/// replies searched (E027), the deep step's choice included since E221.
/// `None`: every new plan's replies are searched (v046). E220: 30 points.
pub(crate) const SKIP_WEAK: Option<i64> = Some(30);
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
/// Where between the soft and the hard limit the climbs stop
/// (E027): at 36 ms of a 40 ms turn rather than 24; the rest is for the
/// final choice and its check.
const CLIMB_SHARE: f64 = 0.75;

/// When the search stops.
#[derive(Clone, Copy)]
pub struct Limit {
    /// No new climb, reply search or plan scoring starts after this, and a
    /// climb stops at its next try.
    pub soft: Option<Instant>,
    /// The choice among the plans stops scoring more of them after this.
    pub hard: Option<Instant>,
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
    /// Replies that begin with moves, checked at the final choice (E223).
    pub stepped: usize,
    /// Whether the climbs ran out of first actions and were then forced to
    /// start with each of the others (E029).
    pub forced: usize,
    /// The final score of the plan played, when the search chose among plans
    /// (E118: a leaf's value); `WIN` for a lethal turn.
    pub score: Option<i64>,
}

/// Whether the plan played must have had its own replies searched (E027).
const VERIFY: bool = true;

/// One opponent reply: commands, each kept only if the rules accept it, and
/// how much it hurt the plan it was found for (the evaluation after it, from
/// our seat), lower being worse for us.
#[derive(Clone)]
struct Reply {
    commands: Vec<Command>,
    /// The [`key`] of its commands.
    hash: u64,
    damage: i64,
}

/// A plan: the commands and the state after them.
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
    /// Whether this is the opponent's model.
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
    /// E223: our strikes at the root ([`strikes`]).
    strikes: Vec<Action>,
    /// The opponent's units at the start of this search, by cell and
    /// training cost, that [`PREY_SHARE`] credits a plan for removing
    /// (E145): in the turn's search and in the whole turn searches at the
    /// leaves of the deep step (E120), which start from their
    /// own position; empty in the opponent's model and at a share of 0.
    prey: Vec<(usize, i64)>,
    /// The memory's reply that refuted the plan rated last ([`KILLER_FIRST`]).
    killer: Cell<usize>,
    /// Tells this search's entries of [`RATINGS`] from the others': a reply
    /// names units by numbers that another search may give to others.
    salt: u64,
}

/// The slots of [`RATINGS`], a power of two.
const RATED: usize = 1 << 14;

thread_local! {
    /// The scores of our plans after a reply, by the plan's end and the reply:
    /// 7 in 10 of those asked are known, and playing a reply again to find its
    /// score by the position took an eighth of the time (E222). With each,
    /// whether it is exact ([`net::score_between`]).
    static RATINGS: RefCell<Vec<(u64, i64, bool)>> = RefCell::new(vec![(0, 0, false); RATED]);
    /// The searches of this turn so far.
    static SEARCHES: Cell<u64> = const { Cell::new(0) };
}

/// E222: the actions that are nearly never a climb's first ([`later`]) are
/// tried once no other gains, rather than before all others.
const LATER: bool = true;
/// The last game turn without [`LATER`].
const LATER_AFTER: u32 = 6;
/// A climb's last pass leaves out the actions whose last gain is below this:
/// ours, and the opponent's.
const HOPELESS: (i64, i64) = (i64::MIN / 2, -40);

/// Whether `commands` are of the kinds chosen first in less than 1% of climbs:
/// a level-1 unit's move to a cell of ours, a level-1 training on a cell that
/// is not the enemy's active land, and for the `opponent` a building.
fn later(state: &State, commands: &[Command], opponent: bool) -> bool {
    let me = state.to_act();
    let cell = |x: u8, y: u8| usize::from(y) * SIZE + usize::from(x);
    match *commands {
        [Command::Move { id, x, y }] => {
            state.active(me).test(cell(x, y))
                && state
                    .units_of_level(1)
                    .iter()
                    .any(|unit| state.unit_id(unit) == Some(id))
        }
        [Command::Train { level: 1, x, y }] => !state.active(1 - me).test(cell(x, y)),
        [Command::BuildTower { .. } | Command::BuildMine { .. }] => opponent,
        _ => false,
    }
}

/// A new search's `salt`.
fn salt() -> u64 {
    SEARCHES.with(|searches| {
        searches.set(searches.get() + 1);
        searches.get().wrapping_mul(0xd6e8_feb8_6659_fd93)
    })
}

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
    if !BLOCK_TOWERS && BLOCK_LEVEL.is_none() {
        return;
    }
    let replies = memory.iter().map(|reply| reply.commands.as_slice());
    blockers_of(
        state,
        replies,
        (BLOCK_TOWERS, BLOCK_NEIGHBOURS, BLOCK_LEVEL),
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

impl Search {
    /// Whether the climbs must stop.
    fn spent(&self) -> bool {
        self.evals >= self.limit.max_evals || self.limit.soft.is_some_and(|t| Instant::now() >= t)
    }

    /// The score of the plan whose state is `end` against `memory`: the worst
    /// evaluation after a reply, or with an empty memory the evaluation once
    /// our turn has ended and before the opponent plays, plus the credit for
    /// the prey it removed (E145). The replies are tried in the memory's
    /// order, after the one that refuted the plan rated before
    /// ([`KILLER_FIRST`]), and the scoring stops once the score is no more
    /// than `bound`, so a result that is no more than `bound` is an upper
    /// bound. One above it is exact but for the replies that the first
    /// network alone puts far above the worst ([`net::settles`]), which are
    /// left out: of 15,066 final scores, 103 were above the exact worst, by 36
    /// points at most (E222).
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
            net::follow(usize::MAX);
            let bound = bound.saturating_sub(credit);
            let (value, _) = net::score_between(&after_turn(end), self.me, bound, i64::MAX);
            return value.saturating_add(credit);
        }
        let bound = bound.saturating_sub(credit);
        let mut worst = i64::MAX;
        let mut turn = None;
        let plan = self.salt ^ net::mark(&eval_words(end, self.me));
        let first = if KILLER_FIRST {
            self.killer.get().min(memory.len() - 1)
        } else {
            0
        };
        let order = std::iter::once(first).chain((0..memory.len()).filter(|&i| i != first));
        for index in order {
            let reply = &memory[index];
            let key = (plan ^ reply.hash).wrapping_mul(0x9e37_79b9_7f4a_7c15);
            let slot = (key >> 32) as usize % RATED;
            let (known, mut value, whole) = RATINGS.with(|ratings| ratings.borrow()[slot]);
            if known != key || !(whole || net::settles(value, bound, worst)) {
                net::follow(index);
                let turn = turn.get_or_insert_with(|| after_turn(end));
                let after = then_reply(turn, &reply.commands);
                let whole;
                (value, whole) = net::score_between(&after, self.me, bound, worst);
                RATINGS.with(|ratings| ratings.borrow_mut()[slot] = (key, value, whole));
            }
            worst = worst.min(value);
            if worst <= bound {
                self.killer.set(index);
                break;
            }
        }
        worst.saturating_add(credit)
    }

    /// [`PREY_SHARE`]% of the training cost of the root's opponent units
    /// that the plan ending in `end` removed (E145).
    fn credit(&self, end: &State) -> i64 {
        if self.prey.is_empty() {
            return 0;
        }
        removed_cost(&self.prey, end, self.me) * PREY_SHARE / 100
    }

    /// The evaluation of `state` for us.
    fn value(&self, state: &State) -> i64 {
        net::score(state, self.me)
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
        let mut best_score = cur_score;
        for &(old, index) in order {
            if done[index] {
                continue;
            }
            if lazy && old != i64::MAX && old <= best_score - cur_score {
                return (best, true);
            }
            if !lazy
                && old
                    < if self.opponent {
                        HOPELESS.1
                    } else {
                        HOPELESS.0
                    }
            {
                break;
            }
            if self.spent() {
                return (best, false);
            }
            done[index] = true;
            let commands = actions[index].commands();
            let mut next = cur.clone();
            if !apply_all(&mut next, commands) {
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
        while cur.outcome().is_none() && !self.spent() {
            if commands.is_empty() && cached {
                match &self.root_actions {
                    Some(root_actions) => actions.clone_from(root_actions),
                    None => {
                        let macro_cuts = if self.opponent {
                            REPLY_MACRO_CUTS
                        } else {
                            ROOT_CUTS
                        };
                        generate_with(&cur, &mut actions, Some(macro_cuts));
                        actions.append(&mut self.strikes);
                        self.root_actions = Some(actions.clone());
                    }
                }
            } else {
                generate(&cur, &mut actions);
            }
            blockers(&cur, memory, &mut actions);
            if commands.is_empty() && LATER && cur.game_turn() > LATER_AFTER {
                for action in &actions {
                    let k = key(action.commands());
                    if later(&cur, action.commands(), self.opponent)
                        && !gains.contains_key(&k)
                        && !self.hints.contains_key(&k)
                    {
                        gains.insert(k, 0);
                    }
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
            order.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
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
        for cut in cuts(next, CUT_LENGTH + REPLY_CUT_EXTRA, gold, REPLY_CUTS) {
            out.push(cut.commands);
        }
        let mut greedy = Vec::new();
        greedy_turn(next, &mut greedy);
        out.push(greedy);
        // The opponent's own plan (E019): a climb from its seat, with moves,
        // trainings and cuts, scored by the evaluation from its side.
        let mut theirs = Search {
            me: opponent,
            opponent: true,
            limit: Limit {
                max_evals: REPLY_EVALS,
                ..self.limit
            },
            evals: 0,
            hints: Gains::default(),
            root_actions: None,
            strikes: Vec::new(),
            prey: Vec::new(),
            killer: Cell::new(0),
            salt: 0,
        };
        let plan = theirs.climb(next, &[], &[], true);
        let mut banned: Vec<u64> = plan.first.into_iter().collect();
        out.push(plan.commands);
        // E207: more climbs of the opponent's, each barred from the first
        // actions of the ones before, for replies of other kinds.
        let mut climbs = 1;
        while climbs < REPLY_CLIMBS && !banned.is_empty() {
            climbs += 1;
            theirs.evals = 0;
            let plan = theirs.climb(next, &[], &banned, true);
            out.push(plan.commands);
            // A climb that found nothing would bar nothing new.
            let Some(first) = plan.first else { break };
            banned.push(first);
        }
        out.retain(|commands| !commands.is_empty());
        out
    }

    /// The replies to the plan that ends in `end`, each with its damage.
    fn answers(&self, end: &State) -> Vec<Reply> {
        let turn = after_turn(end);
        // E206: measured from the opponent's pass, so that the replies to
        // weak plans do not fill the memory by their plan's weakness alone.
        let base = if RELATIVE_DAMAGE {
            self.value(&then_reply(&turn, &[]))
        } else {
            0
        };
        self.replies(&turn)
            .into_iter()
            .map(|commands| {
                let damage = self.value(&then_reply(&turn, &commands)) - base;
                Reply {
                    hash: key(&commands),
                    commands,
                    damage,
                }
            })
            .collect()
    }

    /// E223: the opponent's cuts that begin with moves, on the plan that ends
    /// in `end`: each step of one of its units onto our land or next to it,
    /// then all such steps together, each followed by its best cut.
    fn stepped(&self, end: &State) -> Vec<Reply> {
        let next = after_turn(end);
        let mut out = Vec::new();
        if next.outcome().is_some() {
            return out;
        }
        let me = next.to_act();
        let gold = next.gold(me);
        let ours = next.owned(1 - me);
        let near = (ours.neighbours() & next.map().valid).and_not(next.owned(me)) | ours;
        let mut all = (Vec::new(), next.clone());
        let mut add = |mut commands: Vec<Command>, state: &State, gold: i64, count: usize| {
            let found = cuts(state, CUT_LENGTH + REPLY_CUT_EXTRA, gold, count);
            for cut in found {
                let size = commands.len();
                commands.extend_from_slice(&cut.commands);
                out.push(Reply {
                    hash: key(&commands),
                    commands: commands.clone(),
                    damage: 0,
                });
                commands.truncate(size);
            }
        };
        // The trainings that need not touch: each first, then the best cut.
        let max = usize::from(next.league().max_level());
        let mut left = (next.near_active(me) & near).and_not(next.owned(me));
        for (index, enter) in next.enterable_by_level(me)[..max].iter().enumerate() {
            let level = index as u8 + 1;
            for cell in (left & *enter).iter() {
                left = left.and_not(Bits::cell(cell));
                let (x, y) = xy(cell);
                let command = Command::Train { level, x, y };
                let mut after = next.clone();
                if after.apply(command) {
                    let gold = after.gold(me);
                    add(vec![command], &after, gold, 2);
                }
            }
        }
        for from in next.movable_units().iter() {
            let Some((id, _)) = next.unit_at(from) else {
                continue;
            };
            let mut moved = false;
            for to in (Bits::cell(from).neighbours() & near).iter() {
                let (x, y) = xy(to);
                let command = Command::Move { id, x, y };
                let mut after = next.clone();
                if after.apply(command) {
                    if !moved && all.1.apply(command) {
                        moved = true;
                        all.0.push(command);
                    }
                    add(vec![command], &after, gold, 1);
                }
            }
        }
        if all.0.len() > 1 {
            add(all.0, &all.1, gold, 2);
        }
        out
    }

    /// E220: the best of `plans` against `memory` without one of its commands,
    /// climbed on from there; the climb may not add that command first. `place`
    /// is the plan mended last (its index plus 1) and its next command to take
    /// out: each climb takes out the next one, from the first again when the
    /// best plan changes. `None` once every command was, or when the rest
    /// wins or loses.
    fn mended(
        &mut self,
        root: &State,
        plans: &[Plan],
        memory: &[Reply],
        place: &mut (usize, usize),
    ) -> Option<Plan> {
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
        let at = place.1;
        let &gone = old.get(at)?;
        place.1 += 1;
        let mut after = root.clone();
        let mut commands = Vec::new();
        for (i, &command) in old.iter().enumerate() {
            // A command that needed the one taken out goes with it.
            if i != at && after.apply(command) {
                commands.push(command);
            }
        }
        if after.outcome().is_some() {
            return None;
        }
        self.evals += 1;
        let rest = self.climb(&after, memory, &[key(&[gone])], false);
        commands.extend_from_slice(&rest.commands);
        Some(Plan {
            commands,
            end: rest.end,
            first: None,
            own: None,
        })
    }

    /// A climb from `root` forced to start with `action` (E029), or `None`
    /// when the rules refuse it.
    fn forced(&mut self, root: &State, action: &Action, memory: &[Reply]) -> Option<Plan> {
        let mut after = root.clone();
        if !apply_all(&mut after, action.commands()) {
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
        match &plan.own {
            Some(own) if !own.is_empty() => score.min(self.rate(&plan.end, own, i64::MIN)),
            _ => score,
        }
    }
}

/// E223: the best `limit` strikes made of a training and then a cut anywhere
/// else, by what they take out of play.
fn strikes(state: &State, limit: usize) -> Vec<Action> {
    let me = state.to_act();
    let worth = |state: &State| {
        let held = holdings(state, 1 - me);
        3 * held.cells + held.units + 10 * held.buildings - 2 * state.income(me) - state.gold(me)
    };
    let before = worth(state);
    let theirs = state.owned(1 - me);
    let near = (theirs.neighbours() & state.map().valid) | theirs;
    let mut left = (state.near_active(me) & near).and_not(state.owned(me));
    let mut found = Vec::new();
    let max = usize::from(state.league().max_level());
    for (index, enter) in state.enterable_by_level(me)[..max].iter().enumerate() {
        for cell in (left & *enter).iter() {
            left = left.and_not(Bits::cell(cell));
            let (x, y) = xy(cell);
            let command = Command::Train {
                level: index as u8 + 1,
                x,
                y,
            };
            let mut after = state.clone();
            if !after.apply(command) {
                continue;
            }
            for cut in cuts(&after, CUT_LENGTH, after.gold(me), 1) {
                let mut end = after.clone();
                if apply_all(&mut end, &cut.commands) && end.outcome().is_none() {
                    let mut commands = vec![command];
                    commands.extend(cut.commands);
                    found.push((before - worth(&end), commands));
                }
            }
        }
    }
    found.sort_by_key(|(gain, _)| -gain);
    found.truncate(limit);
    found
        .into_iter()
        .map(|(_, commands)| Action::Many(commands))
        .collect()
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

    /// The deep step (E119): the index of the plan to play among `plans`, or
    /// `None` to keep the search's choice, `today`. The candidates are that
    /// choice, then the best scored others, `lean.candidates` in all. A
    /// candidate's leaves are the states after its `lean.replies` most
    /// damaging replies (the memory's and its own, by the evaluation after
    /// each from our seat); its deep score is the worst leaf, and only a
    /// candidate with all its leaves done is compared. The leaves share the
    /// time to `full.hard` evenly, each taking the time left divided by the
    /// leaves left; with no clock, [`FREE_TRIES_PCT`]% of the tries. On a tie
    /// the search's choice wins, then the earlier candidate.
    fn lean_step(
        &self,
        plans: &[Plan],
        scores: &[Option<i64>],
        memory: &[Reply],
        (today, lean): (Option<usize>, Lean),
        full: Limit,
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
        let candidates = lean_candidates(plans, scores, today, lean.candidates);
        // Rating the replies takes a good part of a millisecond.
        if full.hard.is_some_and(|hard| Instant::now() >= hard) {
            return None;
        }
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
        let tries = u128::from(full.max_evals) * FREE_TRIES_PCT / 100;
        let min_think =
            Duration::from_secs_f64(MIN_THINK_US / 1e6 * cg_core::time::time_scale().min(100.0));
        let each = (tries / total.max(1) as u128).max(1) as u64;
        let line = if plans[today].end.game_turn() > LINE_UNTIL {
            0
        } else {
            let fits = |line: &u32| {
                full.hard.is_none_or(|hard| {
                    hard.saturating_duration_since(Instant::now())
                        >= min_think * (2 * line + 1) * total as u32
                })
            };
            (1..=LINE).rev().find(fits).unwrap_or(0)
        };
        let mut left = total;
        let mut best: Option<(i64, bool, usize)> = None;
        for (rank, &index) in candidates.iter().enumerate() {
            let mut deep = if leaves[rank].is_empty() {
                self.final_score(&plans[index], memory)
            } else {
                i64::MAX
            };
            // Whether the time left gives each leaf a whole turn search
            // (E120).
            let fits = |left: usize| {
                full.hard.is_none_or(|hard| {
                    hard.saturating_duration_since(Instant::now())
                        .div_f64(left.max(1) as f64)
                        >= min_think
                })
            };
            let mut complete = true;
            if !leaves[rank].is_empty() && !fits(left) {
                if rank == 0 {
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
                if !fits(left) {
                    complete = false;
                    left -= 1;
                    continue;
                }
                // `lean_leaf` sets the soft limit.
                let mut leaf_limit = Limit {
                    soft: None,
                    hard: None,
                    max_evals: each,
                };
                if let Some(hard) = full.hard {
                    let now = Instant::now();
                    let room = hard
                        .saturating_duration_since(now)
                        .div_f64(left.max(1) as f64);
                    leaf_limit.hard = Some(now + room);
                    leaf_limit.max_evals = u64::MAX;
                }
                let value = self.lean_leaf(leaf, line, leaf_limit);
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

    /// The value of the leaf `state`, the start of our next turn, within
    /// `limit`: the score of the plan that a whole turn search of ours finds,
    /// once both sides have played `line` turns, each by such a search in an
    /// even share of what is left of `limit`.
    fn lean_leaf(&self, state: &State, line: u32, limit: Limit) -> i64 {
        let searches = 2 * line + 1;
        let mut state = state.clone();
        for left in (1..=searches).rev() {
            if state.outcome().is_some() {
                break;
            }
            let now = Instant::now();
            let share = limit
                .hard
                .map(|hard| hard.saturating_duration_since(now) / left);
            let limit = Limit {
                soft: share.map(|share| now + share.mul_f64(0.6)),
                hard: share.map(|share| now + share),
                max_evals: (limit.max_evals / u64::from(searches)).max(1),
            };
            let thought = think_in(&state, limit, None);
            if left == 1 {
                return thought.score.unwrap_or_else(|| self.value(&state));
            }
            state.apply_and_end_turn(&thought.commands);
        }
        self.value(&state)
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

/// The plans that the deep step compares, `most` at most: the search's choice
/// `today`, then the others by score, best first. A plan whose own replies
/// were not searched is not among them ([`SKIP_WEAK`]): its score is known
/// against the memory alone.
fn lean_candidates(
    plans: &[Plan],
    scores: &[Option<i64>],
    today: usize,
    most: usize,
) -> Vec<usize> {
    let mut order: Vec<usize> = (0..plans.len())
        .filter(|&index| index != today && scores[index].is_some() && plans[index].own.is_some())
        .collect();
    order.sort_by_key(|&index| std::cmp::Reverse(scores[index]));
    std::iter::once(today)
        .chain(order)
        .take(most.max(1))
        .collect()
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
    memory.truncate(MEMORY_CAP);
    memory.iter().map(|r| &r.commands).ne(&before)
}

/// The commands to play in `state` for the player to act, within `limit`.
pub fn think(state: &State, limit: Limit) -> Thought {
    net::start();
    RATINGS.with(|ratings| ratings.borrow_mut().fill((0, 0, false)));
    SEARCHES.with(|searches| searches.set(0));
    think_in(state, limit, Some(LEAN_DEPTH))
}

/// [`think`], with the deep step `lean`: `None` inside the deep step's own
/// searches, never recursive.
fn think_in(state: &State, limit: Limit, lean: Option<Lean>) -> Thought {
    let me = state.to_act();
    let mut thought = Thought::default();
    if state.outcome().is_some() {
        return thought;
    }
    if let Some(commands) = lethal(state) {
        thought.commands = commands;
        thought.score = Some(WIN);
        return thought;
    }
    let at = |share: f64| match (limit.soft, limit.hard) {
        (Some(soft), Some(hard)) => Some(soft + (hard - soft).mul_f64(share)),
        _ => None,
    };
    let mut search = Search {
        me,
        opponent: false,
        limit: Limit {
            soft: at(CLIMB_SHARE),
            ..limit
        },
        evals: 0,
        hints: Gains::default(),
        root_actions: None,
        strikes: if STRIKES > 0 && lean.is_some() {
            strikes(state, STRIKES)
        } else {
            Vec::new()
        },
        prey: if PREY_SHARE > 0 {
            prey(state, me)
        } else {
            Vec::new()
        },
        killer: Cell::new(0),
        salt: salt(),
    };
    let mut memory = Vec::new();
    let mut plans: Vec<Plan> = Vec::new();
    let mut banned = Vec::new();
    // Set when no first action left improves the plan (E029).
    let mut exhausted = false;
    let mut forced: Vec<Action> = Vec::new();
    // E200: the best final score of the plans whose replies were searched.
    let mut incumbent: Option<i64> = None;
    // E220: the plan mended last and its next command to take out.
    let mut place = (0, 0);
    while thought.climbs < MAX_CLIMBS && (plans.is_empty() || !search.spent()) {
        let mend = if MEND_EVERY > 0
            && thought.climbs >= 2
            && thought.climbs % MEND_EVERY == MEND_EVERY - 1
        {
            search.mended(state, &plans, &memory, &mut place)
        } else {
            None
        };
        let mending = mend.is_some();
        let plan = if let Some(plan) = mend {
            plan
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
        let weak = match (SKIP_WEAK, incumbent) {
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
            if SKIP_WEAK.is_some() {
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
        // A mended plan says nothing of the first actions.
        if !more && !exhausted && !mending {
            match first {
                Some(first) => banned.push(first),
                None => {
                    exhausted = true;
                    forced = search.root_actions.clone().unwrap_or_default();
                    forced.retain(|a| !banned.contains(&key(a.commands())));
                    let gain = |a: &Action| {
                        search
                            .hints
                            .get(&key(a.commands()))
                            .copied()
                            .unwrap_or(i64::MIN)
                    };
                    // Stable, so that ties keep the generator's order; the
                    // best gain last, since the climbs pop from the end.
                    forced.sort_by_key(gain);
                }
            }
        }
    }
    // E120: whether today's search ended before its limits.
    let ended_early = !search.spent();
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
    // E223: the plan played must also stand against the cuts that begin with
    // moves: up to [`STEPPED`] plans are checked, the best of those is kept.
    let mut checked = vec![false; plans.len()];
    for _ in 0..if lean.is_some() { STEPPED } else { 0 } {
        let Some((_, index)) = best else { break };
        let room =
            Duration::from_secs_f64(STEPPED_US / 1e6 * cg_core::time::time_scale().min(100.0));
        let short = limit.hard.is_some_and(|hard| Instant::now() + room >= hard);
        if checked[index] || short {
            break;
        }
        checked[index] = true;
        let found = search.stepped(&plans[index].end);
        thought.stepped += found.len();
        if let Some(own) = &mut plans[index].own {
            own.extend(found);
        }
        scores[index] = Some(search.final_score(&plans[index], &memory));
        best = pick(&scores);
    }
    if let Some((_, index)) = best {
        if checked.contains(&true) && !checked[index] {
            for (score, checked) in scores.iter_mut().zip(&checked) {
                if !checked {
                    *score = None;
                }
            }
            best = pick(&scores);
        }
    }
    // E152: a near tie is broken by the mean of the plans' worst replies.
    if let (Some((near, worst)), Some((top, index))) = (NEAR_TIE, best) {
        if !late() {
            if let Some(other) =
                search.near_tie(&plans, &scores, &memory, (top, index), (near, worst))
            {
                best = Some((scores[other].unwrap_or(i64::MIN), other));
            }
        }
    }
    if let Some(lean) = lean.filter(|_| ended_early) {
        let today = best.map(|(_, index)| index);
        let chosen = search.lean_step(&plans, &scores, &memory, (today, lean), limit);
        if let Some(index) = chosen {
            best = Some((scores[index].unwrap_or(i64::MIN), index));
        }
    }
    // After the deep step, whose leaf searches observe theirs first: the
    // turn's own search is the one recorded.
    #[cfg(feature = "analysis")]
    judge::observe(&search, state, &memory, best);
    thought.score = best.map(|(score, _)| score);
    if let Some((_, index)) = best {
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

#[cfg(test)]
mod tests;
