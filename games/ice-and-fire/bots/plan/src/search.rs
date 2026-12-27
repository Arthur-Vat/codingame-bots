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
//! Early in the turn a beam takes the place of a climb (E225,
//! [`Search::beam`]): it keeps the two best partial plans of each step,
//! whichever action they come from, and so finds plans whose first actions are
//! not the best alone. The best plan is mended by such beams too: one of its
//! commands taken out, a beam goes on from the rest.
//!
//! Each plan keeps the opponent's replies found for it (E027): the shared
//! memory holds only the most damaging replies over all plans, so a plan's
//! own worst reply could leave it. A plan's final score is the worst over the
//! memory and its own replies, and the plan played must have had its replies
//! searched: a plan found as the time ran out gets them in the time left
//! before the hard limit, and if it then scores lower, the next best is
//! checked in turn.

use crate::knob;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::hash::BuildHasherDefault;
use std::time::{Duration, Instant};

use crate::cuts::cuts;
use ice_and_fire_engine::state::BUILD_COST;
use ice_and_fire_engine::{Bits, Command, Outcome, State, HQ, SIZE};
use ice_and_fire_tactics::chain::chain_to;
use ice_and_fire_tactics::cut::FxHasher;
use ice_and_fire_tactics::eval::WIN;

use crate::actions::{generate, xy, Action, CUT_LENGTH, MACRO_CUTS, MACRO_LENGTH};
use crate::eval::eval_words;
use crate::net;
use crate::SOFT_SHARE;

#[cfg(feature = "analysis")]
pub mod groups;
#[cfg(feature = "analysis")]
pub mod judge;
#[cfg(feature = "analysis")]
pub mod playouts;

/// How many times the caps below are multiplied: 1 at CodinGame's limits.
/// A teacher (E117) thinks `THINK_SCALE` times longer and scales its caps
/// with it, since at CodinGame's caps most of its turns end at a cap.
const CAP_SCALE: usize = 1;
/// Cells added to the opponent's cuts in its replies, beyond our own
/// `CUT_LENGTH` (E117's teacher): 0 before E211.
const REPLY_CUT_EXTRA: usize = 2;
/// E224: once the climbs are over, the best plans are compared by a short game
/// from each, the opponent's turn then ours, both by turn searches of ours
/// ([`Search::play_on`]): this many plans at most.
const PLAYED: usize = 3;
/// The share of the turn's time kept for these games.
const PLAY_SHARE: f64 = 0.32;
/// What the win chances weigh in a plan's value: that of the score its climbs
/// gave it, then those of the scores of the opponent's search and of ours.
const PLAY_WEIGHTS: [f64; 3] = [0.75, 0.7, 0.3];
/// The least time, in microseconds at CodinGame's time scale, that each of
/// their searches must have for these games to be played.
const PLAY_LEAST_US: f64 = 500.0;
/// The rounds of both sides' turns that these games may last, and the least
/// time for each search of a round after the first.
const PLAY_ROUNDS: usize = 2;
const PLAY_MORE_US: f64 = 1500.0;
/// How long before the turn's hard limit, in the same microseconds, these
/// games stop, so that a stall of CodinGame's machine near the end of a turn is
/// less likely to time it out (E122).
const PLAY_MARGIN_US: f64 = 4000.0;
/// With `CG_FIXED_ITERS`, the tries of each of these searches, in percent of
/// the turn's.
const PLAY_TRIES_PCT: u64 = 19;
/// E152: the near ties of today's choice. A plan whose score (its worst
/// reply) is within the first number, in points, of the best plan's, and
/// whose own replies were searched, can be played instead: the one with the
/// best mean of its worst replies, as many as the second number, among the
/// memory's and its own; on a tie the best plan stays. 15 points before E220,
/// 7 before E224.
pub const NEAR_TIE: (i64, usize) = (12, 99);

/// E224: how far above the worst reply so far, in points, one must have been
/// before an action to be left out when the action is tried, unless it enters
/// a cell near what the action changes. Three in four times the worst reply
/// stays the same. 20 before E225, whose networks move the others' scores more.
const FAR: i64 = 30;

/// Replies kept in the memory: 8 before E211, 12 before E221.
pub(crate) const MEMORY_CAP: usize = 20 * CAP_SCALE;
/// The opponent's best cuts added to the memory after a climb: 3 before E225.
const REPLY_CUTS: usize = 2 * CAP_SCALE;
/// Most climbs in one turn: 32 before E199, 56 before E224.
pub(crate) const MAX_CLIMBS: usize = 120 * CAP_SCALE;
/// E224: the climbs start over once a reply lowers the best plan by more points
/// than this ([`Search::deepen`]).
const DEEPER: i64 = 3;
/// E225: one climb in so many attacks the best plan instead ([`Search::deepen`]),
/// in at most as many steps as the second number.
const ATTACK: (usize, usize) = (8, 3);
/// E225: after so many climbs, once a turn, a beam ([`Search::beam`]) takes the
/// place of one. The second number is how many partial plans a beam keeps at
/// each step, this one and those that mend a plan.
const BEAM: (usize, usize) = (2, 2);

/// E220: from the third climb on, one climb in this many mends the best plan
/// so far ([`Search::mended`]); 0 for none (v048).
pub(crate) const MEND_EVERY: usize = 2;
/// E200: a new plan whose score against the memory is no more than the best
/// final score of the plans whose replies were searched, less this margin in
/// points, has its own replies left unsearched, and its first action banned
/// as after a climb that learns nothing; the plan played still has its
/// replies searched (E027), the choice of the short games included.
/// 30 points before E225.
pub(crate) const SKIP_WEAK: i64 = 15;
/// E198: the cut finder's length and limit for the macro cuts of our own
/// search's root, whose actions are generated once a turn: v045 uses
/// `CUT_LENGTH` and `MACRO_CUTS` there too, E199 7 and 8, E225 7 and 14. In the CodinGame games, zasmu
/// made the cuts that only 6 or 7 trainings reach about twice as often as
/// we did.
pub const ROOT_CUTS: (usize, usize) = (7, 14);
/// Most plans scored by the opponent's climb in one reply search (E019).
const REPLY_EVALS: u64 = 300 * CAP_SCALE as u64;
/// E207: the opponent's climbs in a reply search, each from a first action
/// the ones before did not start with; 1 before E207, 2 in v046.
const REPLY_CLIMBS: usize = 2;
/// E208: the longest cut and how many cuts the opponent's climb is offered
/// at its first step; (`CUT_LENGTH`, `MACRO_CUTS`) before E211, which took
/// our root's (7, 8) since E198 (`ROOT_CUTS`).
const REPLY_MACRO_CUTS: (usize, usize) = (CUT_LENGTH + 2, 2 * MACRO_CUTS);
/// Where between the soft and the hard limit the climbs of the short games'
/// searches stop (E027); the rest is for the final choice and its check. Those
/// of the turn stop when the short games' time comes ([`PLAY_SHARE`]).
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
    /// Whether the climbs ran out of first actions and were then forced to
    /// start with each of the others (E029).
    pub forced: usize,
    /// The final score of the plan played, when the search chose among plans
    /// (what a search of the short games says); `WIN` for a lethal turn.
    pub score: Option<i64>,
}

/// One opponent reply: commands, each kept only if the rules accept it, and
/// how much it hurt the plan it was found for (the evaluation after it, from
/// our seat), lower being worse for us.
#[derive(Clone)]
struct Reply {
    commands: Vec<Command>,
    /// E226: our answer to them and the opponent's next turn, or nothing: what
    /// the plan is worth is then read after all three.
    then: Vec<Vec<Command>>,
    /// The [`key`] of its commands.
    hash: u64,
    damage: i64,
    /// The cells it enters or builds on, and those next to them.
    near: Bits,
}

impl Reply {
    /// Where it leads from `turn` ([`after_turn`] of a plan).
    fn after(&self, turn: &State) -> State {
        let mut next = then_reply(turn, &self.commands);
        for commands in &self.then {
            next.apply_and_end_turn(commands);
        }
        next
    }

    /// The points taken off a score read further, where the network says more.
    fn off(&self) -> i64 {
        if self.then.is_empty() {
            0
        } else {
            knob!("long_off")
        }
    }
}

/// Where a search starts, and what it leaves to the next: a plan, and the
/// opponent's replies.
#[derive(Clone, Default)]
pub struct Start {
    commands: Vec<Command>,
    memory: Vec<Reply>,
    /// The best other plans, for the opponent's whole search.
    others: Vec<Vec<Command>>,
}

/// Where the short games of a turn ([`Search::play_on`]) began their searches
/// of our next turn, and what these found: that turn starts from there (E224).
pub type Next = Vec<(State, Start)>;

/// A plan: the commands and the state after them.
#[derive(Clone)]
struct Plan {
    commands: Vec<Command>,
    end: State,
    /// The key of its first action, if any.
    first: Option<u64>,
    /// The opponent's replies to this plan, once searched (E027).
    own: Option<Vec<Reply>>,
    /// The worst reply that [`Search::deepen`] attacked last ([`Reply::hash`]),
    /// and how many of its commands it has taken out.
    tried: (u64, usize),
    /// Whether the opponent's whole search answered it ([`Search::probed`]).
    probed: bool,
}

/// A plan with one action more than the last.
struct Step {
    /// The action's place among those offered.
    index: usize,
    end: State,
    score: i64,
    /// What each reply of the memory makes of it.
    values: Vec<i64>,
}

/// The gain an action had when last tried, by [`key`].
type Gains = HashMap<u64, i64, BuildHasherDefault<FxHasher>>;

/// A partial plan of [`Search::beam`].
#[derive(Clone)]
struct Node {
    /// Stands for the state it leads to ([`net::mark`]).
    mark: u64,
    commands: Vec<Command>,
    end: State,
    score: i64,
    /// What each reply of the memory leaves of it ([`Search::score`]).
    values: Vec<i64>,
}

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
    /// The opponent's units at the start of this search, by cell and
    /// training cost, that [`PREY_SHARE`] credits a plan for removing
    /// (E145): in the turn's search and in those of the short games, each
    /// from its own position; empty in the opponent's model and at a share of 0.
    prey: Vec<(usize, i64)>,
    /// The memory's reply that refuted the plan rated last ([`Search::rate`]).
    killer: Cell<usize>,
    /// What each reply made of that plan, as far as it was asked.
    values: RefCell<Vec<i64>>,
    /// Tells this search's entries of [`RATINGS`] from the others': a reply
    /// names units by numbers that another search may give to others.
    salt: u64,
}

thread_local! {
    /// The scores of our plans after a reply, by the plan's end and the reply:
    /// 7 in 10 of those asked are known, and playing a reply again to find its
    /// score by the position took an eighth of the time (E222). With each,
    /// whether it is exact ([`net::score_between`]).
    static RATINGS: RefCell<net::Known> = RefCell::new(net::Known::new());
    /// The searches of this turn so far.
    static SEARCHES: Cell<u64> = const { Cell::new(0) };
}

/// E222: from the turn after this one, the actions that are nearly never a
/// climb's first ([`later`]) are tried once no other gains, rather than before
/// all others.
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

/// Adds to `out` the blockers of `replies` (E044): a tower on each free cell
/// of the player to act in `state` that one of them enters by a training or a
/// move, unless `out` holds it already. Towers alone won E044's screening,
/// against trainings on those cells and towers next to them.
pub(crate) fn blockers<'a>(
    state: &State,
    replies: impl Iterator<Item = &'a [Command]>,
    out: &mut Vec<Action>,
) {
    let me = state.to_act();
    let mut entered = Bits::EMPTY;
    for reply in replies {
        for command in reply {
            if let Command::Train { x, y, .. } | Command::Move { x, y, .. } = *command {
                entered.set(usize::from(y) * SIZE + usize::from(x));
            }
        }
    }
    if state.gold(me) >= BUILD_COST {
        let free = state.empty_cells() & state.active(me);
        for cell in (entered & free).and_not(state.map().spots).iter() {
            let (x, y) = xy(cell);
            let command = Command::BuildTower { x, y };
            if !out.iter().any(|action| action.commands() == [command]) {
                out.push(Action::One(command));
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
    /// A search that knows nothing yet, for the player `me`.
    fn new(me: usize, opponent: bool, limit: Limit) -> Search {
        Search {
            me,
            opponent,
            limit,
            evals: 0,
            hints: Gains::default(),
            root_actions: None,
            prey: Vec::new(),
            killer: Cell::new(0),
            values: RefCell::default(),
            salt: 0,
        }
    }

    /// Whether the climbs must stop.
    fn spent(&self) -> bool {
        self.evals >= self.limit.max_evals || self.limit.soft.is_some_and(|t| Instant::now() >= t)
    }

    /// The score of the plan whose state is `end` against `memory`: the worst
    /// evaluation after a reply, or with an empty memory the evaluation once
    /// our turn has ended and before the opponent plays, plus the credit for
    /// the prey it removed (E145). The replies are tried in the memory's
    /// order, after the one that refuted the plan rated before, and the scoring stops once the score is no more
    /// than `bound`, so a result that is no more than `bound` is an upper
    /// bound. One above it is exact but for the replies that the first
    /// network alone puts far above the worst ([`net::settles`]), which are
    /// left out: of 15,066 final scores, 103 were above the exact worst, by 36
    /// points at most (E222).
    ///
    /// `from`, the plan that this one adds an action to and what each reply
    /// makes of it, leaves out the replies already far above the worst that
    /// enter nothing near what the action changes ([`FAR`]).
    fn score(
        &mut self,
        end: &State,
        memory: &[Reply],
        bound: i64,
        from: Option<(&State, &[i64])>,
    ) -> i64 {
        self.evals += 1;
        self.rate(end, memory, bound, from)
    }

    fn rate(
        &self,
        end: &State,
        memory: &[Reply],
        bound: i64,
        from: Option<(&State, &[i64])>,
    ) -> i64 {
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
        let mut values = self.values.borrow_mut();
        values.clear();
        values.resize(memory.len(), i64::MIN);
        let first = self.killer.get().min(memory.len() - 1);
        let mut order: Vec<usize> = (0..memory.len()).collect();
        order[..=first].rotate_right(1);
        let mut changed = None;
        for at in 0..order.len() {
            if let (1, Some((_, known))) = (at, from) {
                order[1..].sort_by_key(|&index| known[index]);
            }
            let index = order[at];
            let reply = &memory[index];
            if let (Some((cur, known)), true) = (from, at > 0) {
                if known[index] > worst.saturating_add(inner(knob!("m_far"), knob!("s_far"))) {
                    let changed = *changed.get_or_insert_with(|| self.changed(cur, end));
                    if (changed & reply.near).is_empty() {
                        values[index] = known[index];
                        continue;
                    }
                }
            }
            let key = (plan ^ reply.hash)
                .wrapping_mul(0x9e37_79b9_7f4a_7c15)
                .rotate_left(32);
            let known = RATINGS.with(|ratings| ratings.borrow().get(key));
            let known = known.filter(|&(value, whole)| {
                whole || net::settles(value, bound, worst, end.game_turn())
            });
            let (value, _) = known.unwrap_or_else(|| {
                net::follow(index);
                let turn = turn.get_or_insert_with(|| after_turn(end));
                let after = reply.after(turn);
                let off = reply.off();
                let (value, whole) = net::score_between(
                    &after,
                    self.me,
                    bound.saturating_add(off),
                    worst.saturating_add(off),
                );
                let score = (value - off, whole);
                RATINGS.with(|ratings| ratings.borrow_mut().set(key, score));
                score
            });
            values[index] = value;
            worst = worst.min(value);
            if worst <= bound {
                self.killer.set(index);
                break;
            }
        }
        #[cfg(feature = "analysis")]
        playouts::offer(end, memory, self.me, worst, bound);
        worst.saturating_add(credit)
    }

    /// The cells where the plan `next`, one action more than `cur`, changes our
    /// land, our units, the buildings or the opponent's active land.
    fn changed(&self, cur: &State, next: &State) -> Bits {
        let boards = |state: &State| {
            let (me, them) = (self.me, 1 - self.me);
            let buildings = state.towers() | state.mines();
            [
                state.owned(me),
                state.units(me),
                buildings,
                state.active(them),
            ]
        };
        boards(cur)
            .into_iter()
            .zip(boards(next))
            .fold(Bits::EMPTY, |all, (a, b)| all | a.and_not(b) | b.and_not(a))
    }

    /// [`PREY_SHARE`]% of the training cost of the root's opponent units
    /// that the plan ending in `end` removed (E145).
    fn credit(&self, end: &State) -> i64 {
        if self.prey.is_empty() {
            return 0;
        }
        removed_cost(&self.prey, end, self.me)
            * crate::by_turn!(end.game_turn(), "p6", "p12", "p99")
            / 100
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
        known: &[i64],
    ) -> (Option<Step>, bool) {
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
                        -knob!("m_hopeless")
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
            let score = self.score(&next, memory, best_score, Some((cur, known)));
            gains.insert(key(commands), score - cur_score);
            if score > best_score {
                best_score = score;
                best = Some(Step {
                    index,
                    end: next,
                    score,
                    values: self.values.borrow().clone(),
                });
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
        let mut cur_score = self.score(&cur, memory, i64::MIN, None);
        let mut known = self.values.borrow().clone();
        let mut gains = Gains::default();
        let mut actions = Vec::new();
        let mut order = Vec::new();
        while cur.outcome().is_none() && !self.spent() {
            if commands.is_empty() && cached {
                match &self.root_actions {
                    Some(root_actions) => actions.clone_from(root_actions),
                    None => {
                        let macro_cuts = if self.opponent {
                            (
                                REPLY_MACRO_CUTS.0,
                                inner(REPLY_MACRO_CUTS.1 as i64, knob!("s_macro")) as usize,
                            )
                        } else {
                            (
                                ROOT_CUTS.0,
                                inner(ROOT_CUTS.1 as i64, knob!("s_root")) as usize,
                            )
                        };
                        generate(&cur, &mut actions, macro_cuts);
                        self.root_actions = Some(actions.clone());
                    }
                }
            } else {
                generate(&cur, &mut actions, (MACRO_LENGTH, MACRO_CUTS));
            }
            let replies = memory.iter().map(|reply| reply.commands.as_slice());
            blockers(&cur, replies, &mut actions);
            if commands.is_empty() && cur.game_turn() > LATER_AFTER {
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
                    &cur, cur_score, &actions, &order, &mut done, memory, &mut gains, lazy, &known,
                );
                best = found;
                if best.is_some() || !skipped {
                    break;
                }
            }
            let Some(step) = best else {
                break;
            };
            let action = actions[step.index].commands();
            if commands.is_empty() {
                first = Some(key(action));
            }
            commands.extend_from_slice(action);
            cur = step.end;
            cur_score = step.score;
            known = step.values;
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
            tried: (0, 0),
            probed: false,
        }
    }

    /// The best plan of a beam from `root` against `memory` (E225): each step
    /// goes on from the best partial plans of the one before, as many as
    /// [`BEAM`] says, by every action, and keeps the best of what they make,
    /// all better than the best plan so far. It ends at a step that keeps none.
    /// `root` is the search's (`gone` is none), or what the commands `kept` of a
    /// plan led to once the one whose key is `gone` was taken out: the plan then
    /// begins with `kept`, and `gone` may not come next.
    fn beam(
        &mut self,
        root: &State,
        kept: Vec<Command>,
        gone: Option<u64>,
        memory: &[Reply],
    ) -> Plan {
        let score = self.score(root, memory, i64::MIN, None);
        let mut best = Node {
            mark: 0,
            commands: Vec::new(),
            end: root.clone(),
            score,
            values: self.values.borrow().clone(),
        };
        let mut level = vec![best.clone()];
        let mut actions = Vec::new();
        while !level.is_empty() {
            let mut next: Vec<Node> = Vec::new();
            for node in &level {
                if node.end.outcome().is_some() {
                    continue;
                }
                match &self.root_actions {
                    Some(root_actions) if gone.is_none() && node.commands.is_empty() => {
                        actions.clone_from(root_actions);
                    }
                    _ => generate(&node.end, &mut actions, (MACRO_LENGTH, MACRO_CUTS)),
                }
                let replies = memory.iter().map(|reply| reply.commands.as_slice());
                blockers(&node.end, replies, &mut actions);
                if node.commands.is_empty() {
                    actions.retain(|action| Some(key(action.commands())) != gone);
                }
                // The best gain in the climbs first, so that the scores to beat
                // are high early.
                let gain = |action: &Action| self.hints.get(&key(action.commands())).copied();
                actions.sort_by_key(|action| std::cmp::Reverse(gain(action).unwrap_or(0)));
                for action in &actions {
                    if self.spent() {
                        break;
                    }
                    let mut end = node.end.clone();
                    if !apply_all(&mut end, action.commands()) {
                        continue;
                    }
                    // The same actions in another order.
                    let mark = net::mark(&eval_words(&end, self.me));
                    if next.iter().any(|other| other.mark == mark) {
                        continue;
                    }
                    let least = next
                        .get(knob!("m_width") as usize - 1)
                        .map_or(best.score, |last| last.score);
                    let from = Some((&node.end, node.values.as_slice()));
                    let score = self.score(&end, memory, least, from);
                    if score <= least {
                        continue;
                    }
                    let mut commands = node.commands.clone();
                    commands.extend_from_slice(action.commands());
                    let values = self.values.borrow().clone();
                    let at = next.partition_point(|other| other.score >= score);
                    let made = Node {
                        mark,
                        commands,
                        end,
                        score,
                        values,
                    };
                    next.insert(at, made);
                    next.truncate(knob!("m_width") as usize);
                }
            }
            if let Some(top) = next.first() {
                best = top.clone();
            }
            level = next;
        }
        let mut commands = kept;
        commands.extend(best.commands);
        Plan {
            commands,
            end: best.end,
            first: None,
            own: None,
            tried: (0, 0),
            probed: false,
        }
    }

    /// The limit of a climb of the opponent's.
    fn reply_limit(&self) -> Limit {
        Limit {
            max_evals: REPLY_EVALS,
            ..self.limit
        }
    }

    /// The replies of the opponent to a plan, on `next`, the state after
    /// our turn ends ([`after_turn`]): its lethal chain, its best cuts
    /// and its own plans ([`REPLY_CLIMBS`] climbs, E207), the first of which
    /// goes on from the reply `known` (E224).
    fn replies(&self, next: &State, known: Option<&[Command]>) -> Vec<Vec<Command>> {
        let mut out = Vec::new();
        if next.outcome().is_some() {
            return out;
        }
        let opponent = next.to_act();
        let gold = next.gold(opponent);
        if let Some(chain) = chain_to(next, HQ[self.me], gold) {
            out.push(chain.commands);
        }
        for cut in cuts(
            next,
            CUT_LENGTH + REPLY_CUT_EXTRA,
            inner(REPLY_CUTS as i64, knob!("s_rcuts")) as usize,
        ) {
            out.push(cut.commands);
        }
        // The opponent's own plan (E019): a climb from its seat, with moves,
        // trainings and cuts, scored by the evaluation from its side.
        let mut theirs = Search::new(opponent, true, self.reply_limit());
        let mut after = next.clone();
        let mut kept = known.unwrap_or_default().to_vec();
        kept.retain(|&command| after.apply(command));
        // E207: more climbs of the opponent's, each barred from the first
        // actions of the ones before, for replies of other kinds.
        let mut banned = Vec::new();
        for climb in 0..inner(REPLY_CLIMBS as i64, knob!("s_climbs")) as usize {
            theirs.evals = 0;
            if climb == 0 && !kept.is_empty() && after.outcome().is_none() {
                let kept = std::mem::take(&mut kept);
                out.push(theirs.onward(&after, kept, &[], &[]).commands);
            } else {
                let plan = theirs.climb(next, &[], &banned, true);
                out.push(plan.commands);
                // A climb that found nothing would bar nothing new.
                let Some(first) = plan.first else { break };
                banned.push(first);
            }
        }
        out.retain(|commands| !commands.is_empty());
        out
    }

    /// The replies to the plan that ends in `end`, each with its damage,
    /// searched from the worst of `memory` for this plan.
    fn answers(&self, end: &State, memory: &[Reply]) -> Vec<Reply> {
        let turn = after_turn(end);
        let known = memory
            .iter()
            .filter(|reply| reply.then.is_empty())
            .min_by_key(|reply| self.value(&then_reply(&turn, &reply.commands)));
        self.replies(&turn, known.map(|reply| reply.commands.as_slice()))
            .into_iter()
            .map(|commands| self.reply(&turn, commands))
            .collect()
    }

    /// The reply `commands` to the plan after which the opponent's turn is `turn`.
    fn reply(&self, turn: &State, commands: Vec<Command>) -> Reply {
        // E206: measured from the opponent's pass, so that the replies to
        // weak plans do not fill the memory by their plan's weakness alone.
        let base = self.value(&then_reply(turn, &[]));
        let damage = self.value(&then_reply(turn, &commands)) - base;
        let mut near = Bits::EMPTY;
        for command in &commands {
            if let Command::Train { x, y, .. }
            | Command::Move { x, y, .. }
            | Command::BuildMine { x, y }
            | Command::BuildTower { x, y } = *command
            {
                near.set(usize::from(y) * SIZE + usize::from(x));
            }
        }
        Reply {
            then: Vec::new(),
            near: near | near.neighbours(),
            hash: key(&commands),
            commands,
            damage,
        }
    }

    /// The best of `plans` against `memory` and its own replies: its score and
    /// its index.
    fn best(&self, plans: &[Plan], memory: &[Reply]) -> Option<(i64, usize)> {
        let mut best = None;
        for (index, plan) in plans.iter().enumerate() {
            let bound = best.map_or(i64::MIN, |(top, _)| top);
            if self.rate(&plan.end, memory, bound, None) > bound {
                let score = self.final_score(plan, memory);
                if score > bound {
                    best = Some((score, index));
                }
            }
        }
        best
    }

    /// E224: looks for a worse reply to the best of `plans`: each step takes
    /// one command out of its worst reply and climbs on from there, as
    /// [`Search::mended`] does for our plans. Whether one was found that lowers
    /// the plan by more than [`DEEPER`] points, which `memory` then holds; no
    /// once each command has been taken out in vain, after `steps` of them, or
    /// out of time.
    fn deepen(&self, plans: &mut [Plan], memory: &mut Vec<Reply>, steps: usize) -> bool {
        for _ in 0..steps {
            if self.spent() {
                break;
            }
            let Some((score, index)) = self.best(plans, memory) else {
                return false;
            };
            let plan = &mut plans[index];
            if plan.end.outcome().is_some() {
                return false;
            }
            let searched = plan.own.is_some();
            let mut own = plan.own.take().unwrap_or_default();
            if !searched {
                own = self.answers(&plan.end, memory);
                remember(&own, memory);
            } else {
                let turn = after_turn(&plan.end);
                let worst = (memory.iter().chain(&own))
                    .filter(|reply| reply.then.is_empty())
                    .min_by_key(|reply| self.value(&then_reply(&turn, &reply.commands)));
                let (hash, commands) =
                    worst.map_or((0, &[][..]), |reply| (reply.hash, &reply.commands[..]));
                if plan.tried.0 != hash {
                    plan.tried = (hash, 0);
                }
                let mut after = turn.clone();
                let mut kept = Vec::new();
                for (index, &command) in commands.iter().enumerate() {
                    if index != plan.tried.1 && after.apply(command) {
                        kept.push(command);
                    }
                }
                let gone = commands.get(plan.tried.1).copied();
                plan.tried.1 += 1;
                if let Some(gone) = gone.filter(|_| after.outcome().is_none()) {
                    let mut theirs = Search::new(turn.to_act(), true, self.reply_limit());
                    let found = theirs.onward(&after, kept, &[], &[key(&[gone])]);
                    if !found.commands.is_empty() {
                        own.push(self.reply(&turn, found.commands));
                        remember(&own[own.len() - 1..], memory);
                    }
                }
                if gone.is_none() {
                    plan.own = Some(own);
                    return false;
                }
            }
            plan.own = Some(own);
            let now = self.final_score(plan, memory);
            if now < score - DEEPER {
                return true;
            }
        }
        false
    }

    /// The opponent's whole search, for a twentieth of the turn, against the best
    /// of `plans` when it was not asked before. Whether its answer lowers the plan
    /// by more than [`DEEPER`] points.
    fn probed(&self, plans: &mut [Plan], memory: &mut Vec<Reply>, full: Limit) -> bool {
        let Some((score, index)) = self.best(plans, memory) else {
            return false;
        };
        let plan = &mut plans[index];
        if plan.probed || plan.end.outcome().is_some() || self.spent() {
            return false;
        }
        plan.probed = true;
        let turn = after_turn(&plan.end);
        if turn.outcome().is_some() {
            return false;
        }
        if knob!("p_first") == 1 && plan.own.is_none() {
            let own = self.answers(&plan.end, memory);
            remember(&own, memory);
            plan.own = Some(own);
        }
        let now = Instant::now();
        let share = match (full.soft, full.hard) {
            (Some(soft), Some(hard)) => Some(
                (hard - soft)
                    .div_f64(1.0 - SOFT_SHARE)
                    .mul_f64(knob!("p_share") as f64 / 100.0),
            ),
            _ => None,
        };
        let limit = Limit {
            soft: share.map(|share| now + share.mul_f64(0.6)),
            hard: share.map(|share| now + share),
            max_evals: match share {
                Some(_) => u64::MAX,
                None => (full.max_evals * PLAY_TRIES_PCT / 100).max(1),
            },
        };
        let mut start = Start::default();
        let own = plan.own.iter().flatten();
        if let Some(reply) = own.min_by_key(|reply| reply.damage) {
            start.commands.clone_from(&reply.commands);
        }
        let found = think_in(&turn, limit, &mut start, None).commands;
        if found.is_empty() {
            return false;
        }
        let mut own = plan.own.take().unwrap_or_default();
        let had = own.len();
        if knob!("long") != 0 {
            own.extend(self.further(&turn, &found, share, limit.max_evals));
        }
        own.push(self.reply(&turn, found));
        for other in start.others.into_iter().take(knob!("p_extra") as usize) {
            own.push(self.reply(&turn, other));
        }
        remember(&own[had..], memory);
        plan.own = Some(own);
        self.final_score(plan, memory) < score - DEEPER
    }

    /// E226: the reply `found`, our best answer to it by a search of ours for
    /// `share` of time, and the opponent's worst reply to that, as one.
    fn further(
        &self,
        turn: &State,
        found: &[Command],
        share: Option<Duration>,
        max_evals: u64,
    ) -> Option<Reply> {
        let ours = then_reply(turn, found);
        if ours.outcome().is_some() {
            return None;
        }
        let now = Instant::now();
        let limit = Limit {
            soft: share.map(|share| now + share.mul_f64(0.6)),
            hard: share.map(|share| now + share),
            max_evals,
        };
        let mut start = Start::default();
        let answer = think_in(&ours, limit, &mut start, None).commands;
        let theirs = then_reply(&ours, &answer);
        if theirs.outcome().is_some() {
            return None;
        }
        let next = start
            .memory
            .iter()
            .min_by_key(|reply| self.value(&then_reply(&theirs, &reply.commands)))?;
        let then = vec![answer, next.commands.clone()];
        let hash = then.iter().fold(key(found), |hash, commands| {
            hash.rotate_left(17) ^ key(commands)
        });
        Some(Reply {
            commands: found.to_vec(),
            then,
            hash,
            // Always kept, and looked at whatever an action changes.
            damage: -WIN,
            near: turn.map().valid,
        })
    }

    /// E220: the best of `plans` against `memory` without one of its commands,
    /// and a beam from there, which may not add that command first. `place`
    /// is the plan mended last (its index plus 1) and its next command to take
    /// out: each beam takes out the next one, from the first again when the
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
            let score = self.rate(&plan.end, memory, best.map_or(i64::MIN, |b| b.0), None);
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
        Some(self.beam(&after, commands, Some(key(&[gone])), memory))
    }

    /// The plan of `commands`, which led to `after`, climbed on from there; the
    /// climb may not start with an action whose key is in `banned`. Its first
    /// action is all of `commands`.
    fn onward(
        &mut self,
        after: &State,
        mut commands: Vec<Command>,
        memory: &[Reply],
        banned: &[u64],
    ) -> Plan {
        self.evals += 1;
        let first = Some(key(&commands));
        let rest = self.climb(after, memory, banned, false);
        commands.extend(rest.commands);
        Plan {
            commands,
            end: rest.end,
            first,
            own: None,
            tried: (0, 0),
            probed: false,
        }
    }

    /// A climb from `root` forced to start with `action` (E029), or `None`
    /// when the rules refuse it.
    fn forced(&mut self, root: &State, action: &Action, memory: &[Reply]) -> Option<Plan> {
        let mut after = root.clone();
        let commands = action.commands();
        apply_all(&mut after, commands).then(|| self.onward(&after, commands.to_vec(), memory, &[]))
    }

    /// The score of `plan` for the final choice: the worst over `memory` and
    /// the plan's own replies (E027).
    fn final_score(&self, plan: &Plan, memory: &[Reply]) -> i64 {
        let score = self.rate(&plan.end, memory, i64::MIN, None);
        match &plan.own {
            Some(own) if !own.is_empty() => score.min(self.rate(&plan.end, own, i64::MIN, None)),
            _ => score,
        }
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
                .map(|reply| self.value(&reply.after(&after_turn(&plan.end))) - reply.off())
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

    /// Whether an answer that the same turn's searches `found` in the other short
    /// games is better in `state` than its own, `answer`: the best one then, or
    /// its own, scored against all the replies that these searches know.
    fn crossed(
        &self,
        state: &State,
        answer: &[Command],
        found: &[(State, Start)],
        known: &[Vec<Command>],
        answers: &[(State, Vec<Command>)],
    ) -> Option<(i64, Vec<Command>)> {
        let me = state.to_act();
        let limit = Limit {
            soft: None,
            hard: None,
            max_evals: u64::MAX,
        };
        let mut search = Search::new(me, false, limit);
        search.prey = prey(state, me);
        search.salt = salt();
        let mut memory = Vec::new();
        for (_, start) in found {
            remember(&start.memory, &mut memory);
        }
        for (turn, commands) in answers {
            let reply = search.reply(turn, commands.clone());
            if !memory
                .iter()
                .any(|known: &Reply| known.commands == reply.commands)
            {
                memory.push(reply);
            }
        }
        let mut best: Option<(i64, Vec<Command>)> = None;
        let others = found.iter().map(|(_, start)| &start.commands[..]);
        let more = knob!("xmore") as usize;
        let seconds = (found.iter())
            .flat_map(|(_, start)| start.others.iter().take(more).map(|commands| &commands[..]));
        let known = known.iter().map(|commands| &commands[..]);
        for commands in std::iter::once(answer)
            .chain(others)
            .chain(seconds)
            .chain(known)
        {
            let mut end = state.clone();
            let mut kept = commands.to_vec();
            kept.retain(|&command| end.apply(command));
            let known = (best.iter()).any(|(_, other)| *other == kept);
            if known {
                continue;
            }
            let bound = best.as_ref().map_or(i64::MIN, |(score, _)| *score);
            let score = search.rate(&end, &memory, bound, None);
            if best.is_none() || score > bound {
                best = Some((score, kept));
            }
        }
        best
    }

    /// E224: the plan to play among `plans`, `today` being the search's choice:
    /// from each of the best ([`compared`]), the opponent plays the turn that a
    /// search finds for it, then a search of ours says what that is worth. The
    /// best mean win chance ([`PLAY_WEIGHTS`]) is played, `today` on a tie.
    /// `None`, which keeps `today`, when it wins, is the only one, or time is
    /// short.
    fn play_on(
        &self,
        plans: &mut Vec<Plan>,
        scores: &mut Vec<Option<i64>>,
        today: Option<usize>,
        full: Limit,
        next: &mut Next,
        (root, memory): (&State, &[Reply]),
    ) -> Option<usize> {
        let today = today?;
        if scores[today].is_none_or(|score| score >= WIN / 4) {
            return None;
        }
        let candidates = compared(plans, scores, today, knob!("played") as usize);
        let margin = scaled(PLAY_MARGIN_US);
        let hard = full
            .hard
            .map(|hard| hard.checked_sub(margin).unwrap_or(hard));
        // The searches left in this round, which share the time left evenly.
        let mut left = 2 * candidates.len() as u32;
        let short = |hard: Instant, least: f64, left: u32| {
            hard.saturating_duration_since(Instant::now()) < scaled(least) * left
        };
        if candidates.len() < 2 || hard.is_some_and(|hard| short(hard, PLAY_LEAST_US, left)) {
            return None;
        }
        // Each game: its plan, where it is, and what the opponent's last search,
        // then ours, says of the plan for us.
        let mut games: Vec<(usize, State, [i64; 2])> = candidates
            .into_iter()
            .map(|index| (index, after_turn(&plans[index].end), [0; 2]))
            .collect();
        let mut told: Vec<Vec<i64>> = (games.iter())
            .map(|&(index, _, _)| vec![scores[index].unwrap_or(0)])
            .collect();
        // Where each game stands after the worst reply known, then each search.
        let mut leaves: Vec<Vec<State>> = (games.iter())
            .map(|&(index, _, _)| {
                let end = &plans[index].end;
                let own = plans[index].own.iter().flatten();
                let worst = own.min_by_key(|reply| self.value(&after_reply(end, &reply.commands)));
                vec![worst.map_or_else(
                    || after_turn(end),
                    |reply| after_reply(end, &reply.commands),
                )]
            })
            .collect();
        let mut owns: Vec<i64> = (games.iter())
            .map(|&(index, _, _)| scores[index].unwrap_or(0))
            .collect();
        let mut lost = vec![false; games.len()];
        // Our searches of the round before.
        let mut earlier: Vec<(State, Start)> = Vec::new();
        for round in 0..knob!("rounds") as usize {
            left = 2 * games.len() as u32;
            // Time left over, as in the first turns, plays the games on.
            if round > 0 && hard.is_none_or(|hard| short(hard, PLAY_MORE_US, left)) {
                break;
            }
            // Where the opponent's searches and ours of this round started, and
            // what they found: the next ones start from there.
            let mut found: [Vec<(State, Start)>; 2] = Default::default();
            // Both turns of all the games, so that each answer is tried in the
            // other games too ([`Search::crossed`]); each search in one go or two.
            let passes = knob!("pass") as usize;
            let count = games.len();
            let mut over = lost.clone();
            let mut answers: Vec<Vec<Command>> = vec![Vec::new(); count];
            let crosses = [1, 2].map(|side| knob!("cross") > 0 && knob!("xside") != 3 - side);
            // The search of `turn` from `state`, for one of `left` parts of the time.
            let search = |state: &State, start: &mut Start, part: f64| {
                let now = Instant::now();
                let share = hard.map(|hard| hard.saturating_duration_since(now).mul_f64(part));
                let inner = knob!("inner") as f64 / 100.0;
                let limit = Limit {
                    soft: share.map(|share| now + share.mul_f64(inner)),
                    hard: share.map(|share| now + share),
                    max_evals: match share {
                        Some(_) => u64::MAX,
                        None => (full.max_evals * PLAY_TRIES_PCT / 100 / passes as u64).max(1),
                    },
                };
                think_in(state, limit, start, None)
            };
            let worst_known = |plans: &[Plan], index: usize| {
                let own = plans[index].own.iter().flatten();
                own.min_by_key(|reply| reply.damage)
                    .map(|reply| reply.commands.clone())
            };
            // What a search of each turn weighs, and how many of ours are to come.
            let weighs = [knob!("split") as f64, 100.0 - knob!("split") as f64];
            let ours_most = if knob!("ours") == 1 { 1 } else { usize::MAX };
            // Where each game stood before the opponent's turn, and that turn.
            let mut befores: Vec<(State, Vec<Command>)> = Vec::new();
            let mut middles: Vec<(State, Vec<Command>)> = Vec::new();
            for turn in 0..2 {
                let sign = [-1, 1][turn];
                // A game that the opponent's answers put far below the best is over.
                if turn == 1 && knob!("race") > 0 {
                    let value = |game: usize, said: &[i64; 2]| {
                        let [own, theirs] = [owns[game], said[0]].map(chance);
                        (75.0 * own + 100.0 * theirs) / 1.75
                    };
                    let values: Vec<f64> = (games.iter().enumerate())
                        .map(|(game, (_, _, said))| value(game, said))
                        .collect();
                    let top = values.iter().copied().fold(0.0, f64::max);
                    for (game, value) in values.into_iter().enumerate() {
                        if !over[game] && value < top - knob!("race") as f64 {
                            over[game] = true;
                            lost[game] = true;
                        }
                    }
                }
                // Our turn is searched first, or alone, in the best game.
                let mut turn_order: Vec<usize> = (0..count).collect();
                if turn == 1 && ours_most == 1 {
                    turn_order
                        .sort_by_key(|&game| std::cmp::Reverse(owns[game] + games[game].2[0]));
                }
                for pass in 0..passes {
                    let mut searched = 0;
                    for (at, &game) in turn_order.iter().enumerate() {
                        let (index, state, said) = &mut games[game];
                        let known = match state.outcome() {
                            Some(Outcome::Win(winner)) => {
                                Some(if winner == self.me { WIN } else { -WIN })
                            }
                            Some(Outcome::Draw) => Some(0),
                            None => said.iter().copied().find(|score| score.abs() >= WIN / 4),
                        };
                        if let (Some(score), false) = (known, over[game]) {
                            *said = [score; 2];
                            over[game] = true;
                        }
                        if over[game] {
                            continue;
                        }
                        let near = (found[turn].iter()).min_by_key(|(from, _)| apart(from, state));
                        let mut start = near.map(|(_, start)| start.clone()).unwrap_or_default();
                        // The opponent's starts from the worst reply found for the plan.
                        if turn == 0 && round == 0 && pass == 0 {
                            if let Some(commands) = worst_known(plans, *index) {
                                start.commands = commands;
                            }
                        }
                        // The turn before was searched against replies: the best of
                        // them is where this search starts, if nothing better is known.
                        let from = if turn == 1 { &found[0] } else { &earlier };
                        let down = knob!("down");
                        if down > 1 || (down == 1 && start.commands.is_empty()) {
                            let worth = |commands: &[Command], most: Option<i64>| {
                                let mut end = state.clone();
                                for &command in commands {
                                    end.apply(command);
                                }
                                let most = most.unwrap_or(i64::MIN + 1);
                                let (low, high) = if sign > 0 {
                                    (most, i64::MAX)
                                } else {
                                    (i64::MIN, -most)
                                };
                                let end = after_turn(&end);
                                sign * net::score_between(&end, self.me, low, high).0
                            };
                            let mut most =
                                (!start.commands.is_empty()).then(|| worth(&start.commands, None));
                            let mut better = None;
                            for (_, before) in from {
                                for reply in &before.memory {
                                    let worth = worth(&reply.commands, most);
                                    if most.is_none_or(|most| worth > most) {
                                        most = Some(worth);
                                        better = Some(&reply.commands);
                                    }
                                }
                            }
                            if let Some(commands) = better {
                                start.commands.clone_from(commands);
                            }
                        }
                        if turn == 1 && searched >= ours_most {
                            // The answer found in the best game is tried here.
                            answers[game] = found[1][0].1.commands.clone();
                            let mut end = state.clone();
                            answers[game].retain(|&command| end.apply(command));
                            continue;
                        }
                        searched += 1;
                        let rest = turn_order[at..].iter().filter(|&&game| !over[game]).count();
                        let on = over.iter().filter(|&&over| !over).count();
                        let mine = (passes - 1 - pass) * on + rest;
                        let to_come = if turn == 0 {
                            weighs[0] * mine as f64
                                + weighs[1] * (passes * on.min(ours_most)) as f64
                        } else if ours_most == 1 {
                            weighs[1]
                        } else {
                            weighs[1] * mine as f64
                        };
                        let thought = search(state, &mut start, weighs[turn] / to_come);
                        if pass > 0 {
                            found[turn].retain(|(from, _)| apart(from, state) > 0);
                        }
                        found[turn].push((state.clone(), start));
                        said[turn] = sign * thought.score.unwrap_or(0);
                        if std::env::var("DOWNS").is_ok() {
                            eprintln!(
                                "DOWN {round} {turn} {game} {} {}",
                                thought.score.unwrap_or(0),
                                thought.evals
                            );
                        }
                        answers[game] = thought.commands;
                    }
                    if !crosses[turn] {
                        continue;
                    }
                    let pooled = found[turn].clone();
                    // The worst replies known to each of the plans, tried too.
                    let mut known: Vec<Vec<Command>> = Vec::new();
                    if turn == 0 && round == 0 {
                        for (index, _, _) in &games {
                            let mut own: Vec<_> = plans[*index].own.iter().flatten().collect();
                            own.sort_by_key(|reply| reply.damage);
                            for reply in own.into_iter().take(knob!("xown") as usize) {
                                if !known.contains(&reply.commands) {
                                    known.push(reply.commands.clone());
                                }
                            }
                        }
                    }
                    for (game, (_, state, said)) in games.iter_mut().enumerate() {
                        if over[game] {
                            continue;
                        }
                        if let Some((score, commands)) =
                            self.crossed(state, &answers[game], &pooled, &known, &[])
                        {
                            said[turn] = sign * score;
                            answers[game] = commands;
                        }
                        // The next pass, or our next turn, starts from these.
                        if pass + 1 < passes || knob!("keep") == 1 {
                            for (from, start) in &mut found[turn] {
                                if apart(from, state) == 0 {
                                    start.commands.clone_from(&answers[game]);
                                    for (_, other) in &pooled {
                                        remember(&other.memory, &mut start.memory);
                                    }
                                }
                            }
                        }
                    }
                }
                // What the opponent found in each game answers every plan.
                if knob!("cross") > 1 && turn == 0 && round == 0 {
                    let answered = |plans: &[Plan],
                                    scores: &[Option<i64>],
                                    index: usize,
                                    found: &[(State, Start)]| {
                        let end = &plans[index].end;
                        let after = after_turn(end);
                        let replies: Vec<Reply> = (found.iter())
                            .map(|(_, start)| self.reply(&after, start.commands.clone()))
                            .collect();
                        let score = self.rate(end, &replies, i64::MIN, None);
                        score.min(scores[index].unwrap_or(0))
                    };
                    for (game, (index, _, _)) in games.iter().enumerate() {
                        if !over[game] {
                            owns[game] = answered(plans, scores, *index, &found[0]);
                        }
                    }
                    // A plan that these replies leave above one of the games takes
                    // its place.
                    let least = (0..count)
                        .filter(|&game| !over[game])
                        .min_by_key(|&game| owns[game]);
                    if let (Some(game), 1..) = (least, knob!("swap")) {
                        let new = compared(plans, scores, today, 8)
                            .into_iter()
                            .filter(|index| games.iter().all(|(other, _, _)| other != index))
                            .map(|index| (answered(plans, scores, index, &found[0]), index))
                            .max_by_key(|&(score, index)| (score, std::cmp::Reverse(index)));
                        if let Some((score, index)) =
                            new.filter(|&(score, _)| score > owns[game] + knob!("swap") - 1)
                        {
                            if std::env::var("SWAPS").is_ok() {
                                eprintln!(
                                    "SWAP {} {} {:?}",
                                    state_turn(&plans[index].end),
                                    score,
                                    owns
                                );
                            }
                            let state = after_turn(&plans[index].end);
                            let near =
                                (found[0].iter()).min_by_key(|(from, _)| apart(from, &state));
                            let mut start =
                                near.map(|(_, start)| start.clone()).unwrap_or_default();
                            if let Some(commands) = worst_known(plans, index) {
                                start.commands = commands;
                            }
                            let thought = search(&state, &mut start, 1.0 / 7.0);
                            found[0].push((state.clone(), start));
                            let (score, commands) = self
                                .crossed(&state, &thought.commands, &found[0], &[], &[])
                                .unwrap_or((thought.score.unwrap_or(0), thought.commands));
                            answers[game] = commands;
                            owns[game] = answered(plans, scores, index, &found[0]);
                            told[game] = vec![scores[index].unwrap_or(0)];
                            leaves[game] = vec![state.clone()];
                            games[game] = (index, state, [-score, 0]);
                        }
                    }
                    // The best plan mended against these replies, when they hurt it.
                    let on = || (0..count).filter(|&game| !over[game]);
                    let (Some(least), Some(top)) = (
                        on().min_by_key(|&game| owns[game]),
                        on().max_by_key(|&game| (owns[game], std::cmp::Reverse(game))),
                    ) else {
                        continue;
                    };
                    let was = on().filter_map(|game| scores[games[game].0]).max();
                    let hurt = was.unwrap_or(0) - owns[top];
                    if knob!("fix") > 0 && hurt >= knob!("fix_least") {
                        let now = Instant::now();
                        let part = knob!("fix") as f64 / 100.0;
                        let until = hard
                            .map(|hard| now + hard.saturating_duration_since(now).mul_f64(part));
                        let mut again = Search::new(
                            self.me,
                            false,
                            Limit {
                                soft: until,
                                hard: until,
                                max_evals: match until {
                                    Some(_) => u64::MAX,
                                    None => full.max_evals * knob!("fix") as u64 / 100,
                                },
                            },
                        );
                        again.prey.clone_from(&self.prey);
                        again.salt = self.salt;
                        let old = &plans[games[top].0];
                        let mut against = memory.to_vec();
                        let after = after_turn(&old.end);
                        let new = (found[0].iter())
                            .map(|(_, start)| self.reply(&after, start.commands.clone()));
                        for reply in old.own.iter().flatten().cloned().chain(new) {
                            if !against.iter().any(|r| r.commands == reply.commands) {
                                against.push(reply);
                            }
                        }
                        let mut mends = vec![old.clone()];
                        let mut place = (0, 0);
                        let mut best = owns[top];
                        let mut tried = 0;
                        while !again.spent() {
                            let plan = if tried == 0 && knob!("fix_beam") > 0 {
                                Some(again.beam(root, Vec::new(), None, &against))
                            } else {
                                again.mended(root, &mends, &against, &mut place)
                            };
                            let Some(plan) = plan else {
                                break;
                            };
                            tried += 1;
                            let score = again.rate(&plan.end, &against, best, None);
                            if score > best {
                                best = score;
                                mends.push(plan);
                            }
                        }
                        let mut kept = None;
                        if let (2.., Some(mut plan)) = (mends.len(), mends.pop()) {
                            let own = again.answers(&plan.end, &against);
                            plan.own = Some(own);
                            let score = again.final_score(&plan, &against);
                            if score > owns[top] {
                                kept = Some((plan, score));
                            }
                        }
                        if std::env::var("FIXES").is_ok() {
                            eprintln!(
                                "FIX {} {} {} {} {} {}",
                                state_turn(root),
                                was.unwrap_or(0),
                                owns[top],
                                best,
                                kept.as_ref().map_or(owns[top], |(_, score)| *score),
                                tried
                            );
                        }
                        if let Some((plan, score)) = kept {
                            let index = plans.len();
                            let state = after_turn(&plan.end);
                            plans.push(plan);
                            scores.push(Some(score));
                            let near =
                                (found[0].iter()).min_by_key(|(from, _)| apart(from, &state));
                            let mut start =
                                near.map(|(_, start)| start.clone()).unwrap_or_default();
                            if let Some(commands) = worst_known(plans, index) {
                                start.commands = commands;
                            }
                            let thought = search(&state, &mut start, 1.0 / 7.0);
                            found[0].push((state.clone(), start));
                            let (said, commands) = self
                                .crossed(&state, &thought.commands, &found[0], &[], &[])
                                .unwrap_or((thought.score.unwrap_or(0), thought.commands));
                            answers[least] = commands;
                            owns[least] = answered(plans, scores, index, &found[0]);
                            told[least] = vec![score];
                            leaves[least] = vec![state.clone()];
                            games[least] = (index, state, [-said, 0]);
                            if std::env::var("FIXES").is_ok() {
                                eprintln!("FIXED {} {:?}", owns[least], owns);
                            }
                        }
                    }
                }
                if knob!("again") > 0 {
                    let now = (games.iter().zip(&answers))
                        .map(|((_, state, _), answer)| (state.clone(), answer.clone()))
                        .collect();
                    *(if turn == 0 {
                        &mut befores
                    } else {
                        &mut middles
                    }) = now;
                }
                for (game, (_, state, _)) in games.iter_mut().enumerate() {
                    if !over[game] {
                        state.apply_and_end_turn(&answers[game]);
                        leaves[game].push(state.clone());
                    }
                }
            }
            // The opponent's answer again, now that ours are known.
            if knob!("again") > 0 {
                let known: Vec<_> = (0..count)
                    .filter(|&game| !over[game])
                    .map(|game| middles[game].clone())
                    .collect();
                for (game, (_, state, said)) in games.iter_mut().enumerate() {
                    if over[game] {
                        continue;
                    }
                    let (before, answer) = &befores[game];
                    if let Some((score, commands)) =
                        self.crossed(before, answer, &found[0], &[], &known)
                    {
                        if std::env::var("AGAINS").is_ok() {
                            eprintln!(
                                "AGAIN {} {} {} {}",
                                said[0],
                                -score,
                                said[1],
                                u8::from(commands != *answer)
                            );
                        }
                        said[0] = -score;
                        if knob!("again") == 2 && commands != *answer {
                            said[1] = said[0];
                        }
                        // The game goes on from the new answer.
                        if knob!("again") == 3 && commands != *answer {
                            let middle = then_reply(before, &commands);
                            if let (None, Some((score, ours))) = (
                                middle.outcome(),
                                self.crossed(&middle, &middles[game].1, &found[1], &[], &[]),
                            ) {
                                if std::env::var("AGAINS").is_ok() {
                                    eprintln!("OURS {} {}", said[1], score);
                                }
                                said[1] = score;
                                *state = then_reply(&middle, &ours);
                            }
                        }
                    }
                }
            }
            if round == 0 {
                earlier.clone_from(&found[1]);
                let [_, ours] = found;
                *next = ours;
            }
            for (told, (_, _, said)) in told.iter_mut().zip(&games) {
                told.extend(said);
            }
        }
        let starts = games.iter().map(|&(index, _, _)| index).collect::<Vec<_>>();
        let mut best = (f64::MIN, today);
        for (((index, _, said), own), lost) in games.into_iter().zip(owns).zip(lost) {
            if lost {
                continue;
            }
            let scores = [own, said[0], said[1]];
            let temp = knob!("play_temp") as f64;
            let [own, theirs, ours] = scores.map(|s| 1.0 / (1.0 + (-s as f64 / temp).exp()));
            let weight =
                [knob!("w_own"), knob!("w_theirs"), knob!("w_ours")].map(|w| w as f64 / 100.0);
            let mean = weight[1] * theirs + weight[2] * ours;
            let least = (weight[1] + weight[2]) * theirs.min(ours);
            let least_share = [0.0, 1.0, 0.5][knob!("play_min") as usize];
            let value = weight[0] * own + (1.0 - least_share) * mean + least_share * least;
            if value > best.0 {
                best = (value, index);
            }
        }
        choices::note(
            starts
                .into_iter()
                .zip(told)
                .zip(leaves)
                .map(|((index, scores), leaves)| choices::Choice {
                    leaves,
                    end: plans[index].end.clone(),
                    commands: plans[index].commands.len(),
                    apart: apart(&plans[index].end, &plans[today].end),
                    replies: plans[index].own.as_ref().map_or(0, Vec::len),
                    scores,
                    played: index == best.1,
                })
                .collect(),
        );
        Some(best.1)
    }
}

/// `micros` microseconds at CodinGame's time scale.
fn scaled(micros: f64) -> Duration {
    Duration::from_secs_f64(micros / 1e6 * cg_core::time::time_scale().min(100.0))
}

fn state_turn(state: &State) -> u32 {
    state.game_turn()
}

/// The win chance that a score stands for.
pub fn chance(score: i64) -> f64 {
    1.0 / (1.0 + (-score as f64 / 80.0).exp())
}

/// How many bits of their [`eval_words`] tell two positions apart.
fn apart(a: &State, b: &State) -> u32 {
    let pairs = eval_words(a, 0).into_iter().zip(eval_words(b, 0));
    pairs.map(|(a, b)| (a ^ b).count_ones()).sum()
}

/// The replies already found for a plan that ends in the same position as
/// `end` (E126): plans whose commands differ only in their order often do,
/// and the replies depend on the position alone.
fn known_answers(plans: &[Plan], end: &State) -> Option<Vec<Reply>> {
    plans
        .iter()
        .find(|p| p.own.is_some() && eval_words(&p.end, 0) == eval_words(end, 0))
        .and_then(|p| p.own.clone())
}

/// The plans that short games compare, [`PLAYED`] at most: the search's choice
/// `today`, then the others by score, best first, but for those that end in the
/// position of one before. A plan whose own replies were not searched is not
/// among them ([`SKIP_WEAK`]): its score is known against the memory alone.
fn compared(plans: &[Plan], scores: &[Option<i64>], today: usize, most: usize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..plans.len())
        .filter(|&index| index != today && scores[index].is_some() && plans[index].own.is_some())
        .collect();
    order.sort_by_key(|&index| std::cmp::Reverse(scores[index]));
    let mut ends: Vec<usize> = Vec::new();
    std::iter::once(today)
        .chain(order)
        .filter(|&index| {
            let least = knob!("play_apart").max(1) as u32;
            let new = ends
                .iter()
                .all(|&other| apart(&plans[index].end, &plans[other].end) >= least);
            if new {
                ends.push(index);
            }
            new
        })
        .take(most)
        .collect()
}

/// Adds the replies `found` that the memory does not hold, then keeps the
/// [`MEMORY_CAP`] most damaging. Whether the memory changed.
fn remember(found: &[Reply], memory: &mut Vec<Reply>) -> bool {
    let before: Vec<_> = memory.iter().map(|r| r.commands.clone()).collect();
    for reply in found {
        if memory
            .iter()
            .any(|r| r.commands == reply.commands && r.then == reply.then)
        {
            continue;
        }
        memory.push(reply.clone());
    }
    // Stable: the older reply stays first on a tie.
    memory.sort_by_key(|reply| reply.damage);
    memory.truncate(knob!("m_memory") as usize);
    memory.iter().map(|r| &r.commands).ne(&before)
}

/// The commands to play in `state` for the player to act, within `limit`,
/// from what the short games of our turn before found at the position nearest
/// to `state`; `next` then holds what this turn's found.
pub fn think_from(state: &State, limit: Limit, next: &mut Next) -> Thought {
    net::start();
    RATINGS.with(|ratings| ratings.borrow_mut().clear());
    SEARCHES.with(|searches| searches.set(0));
    let known = std::mem::take(next).into_iter();
    let near = known.min_by_key(|(from, _)| apart(from, state));
    let mut start = near.map(|(_, start)| start).unwrap_or_default();
    think_in(state, limit, &mut start, Some(next))
}

/// [`think_from`] from `start`; `next` is none in the searches of its short games
/// ([`Search::play_on`]), which play none themselves and mend no plan.
fn think_in(state: &State, limit: Limit, start: &mut Start, next: Option<&mut Next>) -> Thought {
    let before = INNER.with(|inner| inner.replace(next.is_none()));
    let thought = think_so(state, limit, start, next);
    INNER.with(|inner| inner.set(before));
    thought
}

thread_local! {
    /// Whether the search that runs is one within a turn's search.
    static INNER: Cell<bool> = const { Cell::new(false) };
}

/// `usual`, or `within` in a search within a turn's search.
fn inner(usual: i64, within: i64) -> i64 {
    if INNER.with(Cell::get) {
        within
    } else {
        usual
    }
}

fn think_so(state: &State, limit: Limit, start: &mut Start, next: Option<&mut Next>) -> Thought {
    let play = next.is_some();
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
    let mut limit = limit;
    let mut climbs_until = at(CLIMB_SHARE);
    if let (Some(soft), Some(hard), true) = (limit.soft, limit.hard, play) {
        let turn = (hard - soft).div_f64(1.0 - SOFT_SHARE);
        climbs_until =
            hard.checked_sub(turn.mul_f64(knob!("share") as f64 / 100.0) + scaled(PLAY_MARGIN_US));
        // 40% more time for the climbs too, or for the short games alone.
        let more = knob!("more");
        if more > 0 {
            limit.hard = Some(hard + turn.mul_f64(0.4));
        }
        if more == 1 {
            climbs_until = climbs_until.map(|until| until + turn.mul_f64(0.4));
        }
    }
    let limit_of_climbs = Limit {
        soft: climbs_until,
        ..limit
    };
    let mut search = Search::new(me, false, limit_of_climbs);
    search.prey = prey(state, me);
    search.salt = salt();
    let mut memory = std::mem::take(&mut start.memory);
    let mut plans: Vec<Plan> = Vec::new();
    let mut banned = Vec::new();
    // Set when no first action left improves the plan (E029).
    let mut exhausted = false;
    let mut forced: Vec<Action> = Vec::new();
    // E200: the best final score of the plans whose replies were searched.
    let mut incumbent: Option<i64> = None;
    // E220: the plan mended last and its next command to take out.
    let mut place = (0, 0);
    let began = Instant::now();
    let mut asked = !play || knob!("p_late") == 0;
    while thought.climbs < MAX_CLIMBS && (plans.is_empty() || !search.spent()) {
        if let Some(until) = climbs_until.filter(|_| !asked && !plans.is_empty()) {
            let whole = until.saturating_duration_since(began);
            if began.elapsed() * 100 >= whole * knob!("p_late") as u32 {
                asked = true;
                if search.probed(&mut plans, &mut memory, limit) {
                    exhausted = false;
                    banned.clear();
                    incumbent = search.best(&plans, &memory).map(|(top, _)| top);
                }
                continue;
            }
        }
        // E225: some climbs attack the best plan instead.
        let attack =
            play && thought.climbs % knob!("m_attack") as usize == knob!("m_attack") as usize - 1;
        let beam = play && thought.climbs == BEAM.0;
        let mend = if beam {
            Some(search.beam(state, Vec::new(), None, &memory))
        } else if play
            && !attack
            && thought.climbs >= knob!("m_mend") as usize
            && thought.climbs % knob!("m_mend") as usize == knob!("m_mend") as usize - 1
        {
            search.mended(state, &plans, &memory, &mut place)
        } else {
            None
        };
        let mending = mend.is_some();
        let plan = if attack {
            None
        } else if mending {
            mend
        } else if plans.is_empty() && !start.commands.is_empty() {
            let mut after = state.clone();
            let mut kept = std::mem::take(&mut start.commands);
            kept.retain(|&command| after.apply(command));
            Some(search.onward(&after, kept, &memory, &[]))
        } else if !exhausted {
            Some(search.climb(state, &memory, &banned, true))
        } else if let Some(action) = forced.pop() {
            let Some(plan) = search.forced(state, &action, &memory) else {
                continue;
            };
            Some(plan)
        } else if play {
            None
        } else {
            break;
        };
        thought.climbs += 1;
        let Some(mut plan) = plan else {
            // Without end once no first action is left (E224).
            let steps = if attack { ATTACK.1 } else { usize::MAX };
            let worse = play && !attack && search.probed(&mut plans, &mut memory, limit);
            if worse || search.deepen(&mut plans, &mut memory, steps) {
                // The climbs start over against the reply found.
                exhausted = false;
                banned.clear();
                incumbent = search.best(&plans, &memory).map(|(top, _)| top);
            } else if !attack {
                break;
            }
            continue;
        };
        // A climb that ends on a plan found before has nothing new to learn.
        let same = plans.iter().any(|p| p.commands == plan.commands);
        let first = plan.first;
        // Out of time, the plan is kept and no reply searched yet.
        let stop = search.spent();
        let mut more = false;
        // E200: a plan already below the best searched one by the margin
        // keeps its replies unsearched.
        let weak = incumbent.is_some_and(|top: i64| {
            let bound = top.saturating_sub(inner(knob!("m_weak"), knob!("s_weak")));
            !stop && !same && search.rate(&plan.end, &memory, bound, None) <= bound
        });
        if !stop && !same && !weak {
            let found = known_answers(&plans, &plan.end)
                .unwrap_or_else(|| search.answers(&plan.end, &memory));
            more = remember(&found, &mut memory);
            plan.own = Some(found);
            incumbent = incumbent.max(Some(search.final_score(&plan, &memory)));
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
        if plans[index].own.is_some() || late() {
            break;
        }
        let found = known_answers(&plans, &plans[index].end)
            .unwrap_or_else(|| search.answers(&plans[index].end, &memory));
        plans[index].own = Some(found);
        thought.checks += 1;
        scores[index] = Some(search.final_score(&plans[index], &memory));
        best = pick(&scores);
    }
    // E152: a near tie is broken by the mean of the plans' worst replies.
    if let Some((top, index)) = best {
        if !late() {
            if let Some(other) = search.near_tie(
                &plans,
                &scores,
                &memory,
                (top, index),
                (knob!("m_tie"), NEAR_TIE.1),
            ) {
                best = Some((scores[other].unwrap_or(i64::MIN), other));
            }
        }
    }
    let extra = knob!("p_extra").max(knob!("xmore")) as usize;
    if !play && extra > 0 {
        let mut order: Vec<usize> = (0..plans.len())
            .filter(|&at| scores[at].is_some() && Some(at) != best.map(|(_, at)| at))
            .collect();
        order.sort_by_key(|&at| std::cmp::Reverse(scores[at]));
        order.truncate(extra);
        start.others = order.iter().map(|&at| plans[at].commands.clone()).collect();
        start.others.retain(|commands| !commands.is_empty());
    }
    if let Some(next) = next {
        let today = best.map(|(_, index)| index);
        if let Some(index) = search.play_on(
            &mut plans,
            &mut scores,
            today,
            limit,
            next,
            (state, &memory),
        ) {
            best = Some((scores[index].unwrap_or(i64::MIN), index));
        }
    }
    #[cfg(feature = "analysis")]
    judge::observe(&search, state, &memory, best.map(|b| &plans[b.1]), play);
    #[cfg(feature = "analysis")]
    groups::observe(&search, state, &memory, best.map(|b| &plans[b.1]), play);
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
    start.commands.clone_from(&thought.commands);
    start.memory = memory;
    thought
}

pub mod choices;
pub mod knobs;

#[cfg(test)]
mod tests;
