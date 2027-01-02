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

pub mod judge;
#[cfg(feature = "analysis")]
pub mod knobs;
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
/// ([`Search::play_on`]): this many plans at most. 3 before E227.
#[allow(dead_code)]
const PLAYED: usize = 5;
/// The share of the turn's time kept for these games.
#[allow(dead_code)]
const PLAY_SHARE: f64 = 0.32;
/// What the win chances ([`likely`]) weigh in a plan's value: that of the score its climbs
/// gave it, then those of the scores of the opponent's search and of ours.
const PLAY_WEIGHTS: [f64; 3] = [0.75, 0.7, 0.3];
/// E226: a plan whose win chance is this far below the best's once the opponent
/// has answered is played no further.
#[allow(dead_code)]
const PLAY_BEHIND: f64 = 0.06;
/// The least time, in microseconds at CodinGame's time scale, that each of
/// their searches must have for these games to be played.
const PLAY_LEAST_US: f64 = 500.0;
/// How many even shares of the time the opponent's first answer gets (E227).
#[allow(dead_code)]
const PLAY_FIRST: f64 = 1.5;
/// The time of each of the opponent's searches, for 1 of ours (E228).
#[allow(dead_code)]
const PLAY_THEIRS: f64 = 1.35;
/// The rounds of both sides' turns that these games may last, and the least
/// time for each search of a round after the first.
const PLAY_ROUNDS: usize = 2;
const PLAY_MORE_US: f64 = 1500.0;
/// How long before the turn's hard limit, in the same microseconds, these
/// games stop, so that a stall of CodinGame's machine near the end of a turn is
/// less likely to time it out (E122).
const PLAY_MARGIN_US: f64 = 4000.0;
/// E226: how many points the opponent's answers must take from the best plan for
/// it to be mended against them, and the share of the time left that this takes.
const MEND_HURT: i64 = 1;
const MEND_SHARE: f64 = 0.1;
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
/// so far ([`Search::mended`]), in the short games' searches too since E227.
pub(crate) const MEND_EVERY: usize = 2;
/// E200: a new plan whose score against the memory is no more than the best
/// final score of the plans whose replies were searched, less this margin in
/// points, has its own replies left unsearched, and its first action banned
/// as after a climb that learns nothing; the plan played still has its
/// replies searched (E027), the choice of the short games included.
/// 30 points before E225.
#[allow(dead_code)]
pub(crate) const SKIP_WEAK: i64 = 15;
/// E198: the cut finder's length and limit for the macro cuts of our own
/// search's root, whose actions are generated once a turn: v045 uses
/// `CUT_LENGTH` and `MACRO_CUTS` there too, E199 7 and 8, E225 7 and 14. In the CodinGame games, zasmu
/// made the cuts that only 6 or 7 trainings reach about twice as often as
/// we did.
pub const ROOT_CUTS: (usize, usize) = (7, 14);
/// Most plans scored by the opponent's climb in one reply search (E019).
#[allow(dead_code)]
const REPLY_EVALS: u64 = 300 * CAP_SCALE as u64;
/// E207: the opponent's climbs in a reply search, each from a first action
/// the ones before did not start with; 1 before E207, 2 in v046.
#[allow(dead_code)]
const REPLY_CLIMBS: usize = 2;
/// E208: the longest cut and how many cuts the opponent's climb is offered
/// at its first step; (`CUT_LENGTH`, `MACRO_CUTS`) before E211, which took
/// our root's (7, 8) since E198 (`ROOT_CUTS`), and 12 cuts since E228.
const REPLY_MACRO_CUTS: (usize, usize) = (CUT_LENGTH + 2, 3 * MACRO_CUTS);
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
    /// The [`key`] of its commands.
    hash: u64,
    damage: i64,
    /// The cells it enters or builds on, and those next to them.
    near: Bits,
}

/// Where a search starts, and what it leaves to the next: a plan, and the
/// opponent's replies.
#[derive(Clone, Default)]
pub struct Start {
    commands: Vec<Command>,
    memory: Vec<Reply>,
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

impl Plan {
    /// The reply found for it that hurts it most.
    fn worst(&self) -> Option<&Reply> {
        (self.own.iter().flatten()).min_by_key(|reply| reply.damage)
    }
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
    /// The order in which [`Search::rate`] tries the replies, kept for its room.
    order: RefCell<Vec<usize>>,
    /// Tells this search's entries of [`RATINGS`] from the others': a reply
    /// names units by numbers that another search may give to others.
    salt: u64,
    /// Scratch: the scores of the steps of the best climb against this memory.
    path: Vec<i64>,
    /// Scratch: what a plan's value before any reply weighs, %, in the climbs and in the
    /// choice among the plans.
    blend: (i64, i64),
    /// Scratch: how many commands each plan had taken out.
    mends: Vec<usize>,
    /// Scratch: the cuts offered after the first step.
    later: usize,
    /// Scratch: the actions barred from every step of a climb.
    barred: Vec<u64>,
    /// Scratch: whether the last climb was given up.
    dropped: bool,
    /// Scratch (study 4506): a plan at this score or less is out of the running.
    floor: Option<i64>,
    /// Scratch (study 4507): how far the weights of the gains vary, and their draw.
    noise: (i64, u64),
}

thread_local! {
    /// The scores of our plans after a reply, by the plan's end and the reply:
    /// 7 in 10 of those asked are known, and playing a reply again to find its
    /// score by the position took an eighth of the time (E222). With each,
    /// whether it is exact ([`net::score_between`]).
    static RATINGS: RefCell<net::Known> = RefCell::new(net::Known::new());
    /// The searches of this turn so far.
    static SEARCHES: Cell<u64> = const { Cell::new(0) };
    /// The machine's freezes, which every reading of the clock looks for.
    static WATCH: Cell<Watch> = const {
        Cell::new(Watch {
            last: None,
            hurry: None,
            freezes: 0,
            stop: false,
        })
    };
}

/// E228: two readings of the clock further apart than this are a freeze: the machine
/// ran another program, for 13 ms at the median on CodinGame and 26 one time in 20.
/// The search reads it many times a millisecond, and never works for 3 between two.
const FREEZE: Duration = Duration::from_millis(6);

/// What the clock said of the machine (E228).
#[derive(Clone, Copy)]
struct Watch {
    /// The last reading in this turn.
    last: Option<Instant>,
    /// From when on a freeze makes this turn answer at once: another program shares
    /// our core then, and takes it again within 6 ms one time in 7.
    hurry: Option<Instant>,
    /// The freezes in this game so far.
    freezes: u32,
    /// Whether this turn must answer at once.
    stop: bool,
}

/// The freezes that the turns so far saw. A turn starts at `start`, and answers at
/// once when a freeze ends after `hurry`.
pub fn watch(start: Instant, hurry: Option<Instant>) -> u32 {
    let freezes = WATCH.get().freezes;
    WATCH.set(Watch {
        last: Some(start),
        hurry,
        freezes,
        stop: false,
    });
    freezes
}

/// The time. The searches read it nowhere else, so that no freeze goes unseen.
pub(crate) fn clock() -> Instant {
    let now = Instant::now();
    let mut watch = WATCH.get();
    if watch.last.is_some_and(|last| now - last > FREEZE) {
        watch.freezes += 1;
        watch.stop |= watch.hurry.is_some_and(|hurry| now >= hurry);
    }
    watch.last = Some(now);
    WATCH.set(watch);
    now
}

/// The time from `now` to `end`: none when the turn must answer at once.
fn time_to(end: Instant, now: Instant) -> Duration {
    if WATCH.get().stop {
        return Duration::ZERO;
    }
    end.saturating_duration_since(now)
}

/// Whether `end` has come, or the turn must answer at once.
pub(crate) fn passed(end: Instant) -> bool {
    time_to(end, clock()).is_zero()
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

thread_local! {
    /// Scratch (study 4508): whether the short games play our own turn.
    static OURS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Scratch (study 4511): the best gain of each action in this turn's climbs of the
    /// replies, then in the short games' searches, by seat.
    static TOLD: RefCell<[[Gains; 2]; 2]> = RefCell::default();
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
            order: RefCell::default(),
            salt: 0,
            path: Vec::new(),
            blend: (0, 0),
            mends: Vec::new(),
            later: if opponent {
                MACRO_CUTS
            } else {
                crate::knob!("later") as usize
            },
            barred: Vec::new(),
            dropped: false,
            floor: None,
            noise: (0, 0),
        }
    }

    /// [`Search::spent`], for the loops over the tries: the clock is read once every
    /// 8 of them (E227).
    fn spent_soon(&self) -> bool {
        self.evals >= self.limit.max_evals || self.evals.is_multiple_of(8) && self.spent()
    }

    /// The last gain under which the last check of a climb leaves an action out.
    fn least(&self) -> i64 {
        match if self.opponent {
            crate::knob!("drop")
        } else {
            crate::knob!("less")
        } {
            0 => i64::MIN / 2,
            least => -least,
        }
    }

    /// Whether the climbs must stop.
    fn spent(&self) -> bool {
        self.evals >= self.limit.max_evals || self.limit.soft.is_some_and(passed)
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
        self.blended(self.blend.0, end, memory, bound, from)
    }

    fn rate(
        &self,
        end: &State,
        memory: &[Reply],
        bound: i64,
        from: Option<(&State, &[i64])>,
    ) -> i64 {
        self.blended(self.blend.1, end, memory, bound, from)
    }

    /// Scratch: the worst reply's score, and for `part`% the value before any.
    fn blended(
        &self,
        part: i64,
        end: &State,
        memory: &[Reply],
        bound: i64,
        from: Option<(&State, &[i64])>,
    ) -> i64 {
        if part == 0 || memory.is_empty() || end.outcome().is_some() {
            return self.worst(end, memory, bound, from);
        }
        let turn = after_turn(end);
        if part == 100 {
            let mut values = self.values.borrow_mut();
            values.clear();
            values.resize(memory.len(), i64::MIN);
            let credit = self.credit(end);
            let bound = bound.saturating_sub(credit);
            let (value, _) = net::score_between(&turn, self.me, bound, i64::MAX);
            return value.saturating_add(credit);
        }
        // A plan already hopeless before any reply is not tried against them: no reply is
        // thought to help it by more than `gate` points.
        let gate = crate::knob!("gate");
        let near = bound.unsigned_abs() < WIN as u64 / 4;
        let (low, more) = if gate >= 0 && near {
            let more = gate * (100 - part) / 100;
            (bound - more, more)
        } else {
            (i64::MIN, 0)
        };
        let credit = self.credit(end);
        let (first, _) = net::score_between(&turn, self.me, low.saturating_sub(credit), i64::MAX);
        let first = first.saturating_add(credit);
        if first <= low {
            let mut values = self.values.borrow_mut();
            values.clear();
            values.resize(memory.len(), i64::MIN);
            return (first + more).min(bound);
        }
        if first.abs() >= WIN / 4 {
            return self.worst(end, memory, bound, from);
        }
        let least = if bound.unsigned_abs() >= WIN as u64 / 4 {
            bound
        } else {
            (bound * 100 - part * first).div_euclid(100 - part)
        };
        let worst = self.worst(end, memory, least, from);
        if worst.abs() >= WIN / 4 {
            return worst;
        }
        (worst * (100 - part) + first * part).div_euclid(100)
    }

    fn worst(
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
            let bound = bound.saturating_sub(credit);
            let (value, _) = net::score_between(&after_turn(end), self.me, bound, i64::MAX);
            return value.saturating_add(credit);
        }
        let bound = bound.saturating_sub(credit);
        let mut worst = i64::MAX;
        let mut turn = None;
        let plan = self.salt ^ net::mark_of(end, self.me) ^ net::styled(net::STYLE.get());
        let mut values = self.values.borrow_mut();
        values.clear();
        values.resize(memory.len(), i64::MIN);
        let first = self.killer.get().min(memory.len() - 1);
        let mut order = self.order.borrow_mut();
        order.clear();
        order.extend(0..memory.len());
        order[..=first].rotate_right(1);
        let mut changed = None;
        for at in 0..order.len() {
            if let (1, Some((_, known))) = (at, from) {
                order[1..].sort_by_key(|&index| known[index]);
            }
            let index = order[at];
            let reply = &memory[index];
            if let (Some((cur, known)), true) = (from, at > 0) {
                if known[index] > worst.saturating_add(crate::knob!("away")) {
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
                let turn = turn.get_or_insert_with(|| after_turn(end));
                let after = then_reply(turn, &reply.commands);
                let score = net::score_between(&after, self.me, bound, worst);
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
        removed_cost(&self.prey, end, self.me) * crate::knob!("prey") / 100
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
        // Scratch (study 4507): each action's gain counts by a weight drawn for the climb,
        // in percent, and the best weighted gain is taken.
        let (noise, draw) = self.noise;
        let weight = |k: u64| {
            let mixed = (k ^ draw).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 32;
            100 - noise + (mixed % (2 * noise as u64 + 1)) as i64
        };
        let mut best_gain = 0;
        // Scratch (study 4513): how many points more than last time an action may gain.
        let slack = if self.opponent {
            crate::knob!("slack2")
        } else {
            crate::knob!("slack")
        };
        for &(old, index) in order {
            if done[index] {
                continue;
            }
            if lazy
                && old != i64::MAX
                && (old.saturating_add(slack)).saturating_mul(100 + noise) <= best_gain
            {
                return (best, true);
            }
            if !lazy && old < self.least() {
                break;
            }
            if self.spent_soon() {
                return (best, false);
            }
            done[index] = true;
            let commands = actions[index].commands();
            let mut next = cur.clone();
            if !apply_all(&mut next, commands) {
                gains.insert(key(commands), i64::MIN / 4);
                continue;
            }
            let weight = weight(key(commands));
            let bound = cur_score + best_gain.div_euclid(weight);
            let score = self.score(&next, memory, bound, Some((cur, known)));
            gains.insert(key(commands), score - cur_score);
            let gain = (score - cur_score).saturating_mul(weight);
            if score > bound && gain > best_gain {
                best_gain = gain;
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
        let race = if cached && !self.opponent && net::STYLE.get() == 100 {
            crate::knob!("race")
        } else {
            0
        };
        let mut path = Vec::new();
        self.dropped = false;
        // Scratch (study 4500): the more gold is left, the less the replies count.
        let share = self.blend.0;
        let fade = if cached && !self.opponent && share > 0 && share < 100 {
            crate::knob!("fade")
        } else {
            0
        };
        let purse = root.gold(self.me).max(1);
        let mut swept = false;
        'steps: while cur.outcome().is_none() && !self.spent() {
            if fade > 0 {
                let more = (100 - share) * fade * cur.gold(self.me) / (100 * purse);
                self.blend.0 = (share + more).clamp(0, 100);
                cur_score = self.score(&cur, memory, i64::MIN, None);
                known = self.values.borrow().clone();
            }
            if commands.is_empty() && cached {
                match &self.root_actions {
                    Some(root_actions) => actions.clone_from(root_actions),
                    None => {
                        let macro_cuts = if self.opponent {
                            REPLY_MACRO_CUTS
                        } else {
                            (ROOT_CUTS.0, crate::knob!("root") as usize)
                        };
                        generate(&cur, &mut actions, macro_cuts);
                        self.root_actions = Some(actions.clone());
                    }
                }
            } else {
                generate(&cur, &mut actions, (MACRO_LENGTH, self.later));
            }
            let spare = crate::knob!("spare");
            if spare > 1 || spare == 1 && self.opponent {
                drop_spare(&cur, &mut actions, spare == 3);
            }
            let replies = memory.iter().map(|reply| reply.commands.as_slice());
            if self.blend.1 == 0 || crate::knob!("block") == 1 {
                blockers(&cur, replies, &mut actions);
            }
            if commands.is_empty() && cur.game_turn() > LATER_AFTER {
                for action in &actions {
                    let k = key(action.commands());
                    if crate::knob!("after6") == 1
                        && later(&cur, action.commands(), self.opponent)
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
            if !self.barred.is_empty() {
                for (action, done) in actions.iter().zip(&mut done) {
                    let barred = |command: &Command| self.barred.contains(&key(&[*command]));
                    *done = self.barred.contains(&key(action.commands()))
                        || action.commands().iter().any(barred);
                }
            }
            if commands.is_empty() {
                for (index, action) in actions.iter().enumerate() {
                    done[index] |= banned.contains(&key(action.commands()));
                }
            }
            // A lazy pass, then a full one if the lazy one skipped actions
            // and found no gain.
            let mut best = None;
            for lazy in [true, false] {
                // Scratch (study 4511): the last check goes once through the actions and takes
                // each that gains at once.
                let sweep = crate::knob!("sweep");
                if !lazy && (sweep == 3 || sweep == 1 + i64::from(self.opponent) || swept) {
                    if swept {
                        break;
                    }
                    swept = true;
                    let before = commands.len();
                    for &(old, index) in &order {
                        if done[index] {
                            continue;
                        }
                        if old < self.least() || self.spent_soon() || cur.outcome().is_some() {
                            break;
                        }
                        done[index] = true;
                        let action = actions[index].commands();
                        let mut next = cur.clone();
                        if !apply_all(&mut next, action) {
                            gains.insert(key(action), i64::MIN / 4);
                            continue;
                        }
                        let score = self.score(&next, memory, cur_score, Some((&cur, &known)));
                        gains.insert(key(action), score - cur_score);
                        if score > cur_score {
                            if commands.is_empty() {
                                first = Some(key(action));
                            }
                            commands.extend_from_slice(action);
                            cur = next;
                            cur_score = score;
                            known = self.values.borrow().clone();
                        }
                    }
                    if commands.len() > before && crate::knob!("again2") == 1 {
                        continue 'steps;
                    }
                    break;
                }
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
            if race > 0 {
                let best = self.path.get(path.len()).copied();
                path.push(cur_score);
                if best.is_some_and(|best| cur_score < best - race) {
                    self.dropped = true;
                    break;
                }
            }
        }
        self.blend.0 = share;
        if race > 0 && !self.dropped && path.last() > self.path.last() {
            self.path = path;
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
        let width = crate::knob!("width").max(1) as usize;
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
                    _ => generate(&node.end, &mut actions, (MACRO_LENGTH, self.later)),
                }
                let replies = memory.iter().map(|reply| reply.commands.as_slice());
                blockers(&node.end, replies, &mut actions);
                let spare = crate::knob!("spare");
                if spare > 1 {
                    drop_spare(&node.end, &mut actions, spare == 3);
                }
                if node.commands.is_empty() || crate::knob!("bar") == 1 {
                    actions.retain(|action| Some(key(action.commands())) != gone);
                }
                // The best gain in the climbs first, so that the scores to beat
                // are high early.
                let gain = |action: &Action| self.hints.get(&key(action.commands())).copied();
                actions.sort_by_key(|action| std::cmp::Reverse(gain(action).unwrap_or(0)));
                for action in &actions {
                    if self.spent_soon() {
                        break;
                    }
                    let mut end = node.end.clone();
                    if !apply_all(&mut end, action.commands()) {
                        continue;
                    }
                    // The same actions in another order.
                    let mark = net::mark_of(&end, self.me);
                    if next.iter().any(|other| other.mark == mark) {
                        continue;
                    }
                    let least = next.get(width - 1).map_or(best.score, |last| last.score);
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
                    next.truncate(width);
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

    /// Scratch (study 4515): a climb that keeps the `width` best partial plans at each step,
    /// the same actions in another order counted once; every end is a plan, the best first.
    fn swath(&mut self, root: &State, memory: &[Reply], banned: &[u64], width: usize) -> Vec<Plan> {
        struct Way {
            mark: u64,
            commands: Vec<Command>,
            end: State,
            score: i64,
            first: Option<u64>,
            gains: Gains,
        }
        let score = self.score(root, &[], i64::MIN, None);
        let mut level = vec![Way {
            mark: 0,
            commands: Vec::new(),
            end: root.clone(),
            score,
            first: None,
            gains: Gains::default(),
        }];
        let mut ends: Vec<Way> = Vec::new();
        let mut actions = Vec::new();
        let mut all = Gains::default();
        while !level.is_empty() {
            let mut next: Vec<Way> = Vec::new();
            for mut way in std::mem::take(&mut level) {
                let begun = way.commands.is_empty();
                if way.end.outcome().is_some() || self.spent() {
                    ends.push(way);
                    continue;
                }
                match &self.root_actions {
                    Some(root_actions) if begun => actions.clone_from(root_actions),
                    _ => {
                        let macro_cuts = if begun {
                            (ROOT_CUTS.0, crate::knob!("root") as usize)
                        } else {
                            (MACRO_LENGTH, self.later)
                        };
                        generate(&way.end, &mut actions, macro_cuts);
                        if begun {
                            self.root_actions = Some(actions.clone());
                        }
                    }
                }
                let replies = memory.iter().map(|reply| reply.commands.as_slice());
                blockers(&way.end, replies, &mut actions);
                if begun && way.end.game_turn() > LATER_AFTER {
                    for action in &actions {
                        let k = key(action.commands());
                        if later(&way.end, action.commands(), false) && !self.hints.contains_key(&k)
                        {
                            way.gains.insert(k, 0);
                        }
                    }
                }
                let mut order: Vec<(i64, usize)> = (actions.iter().enumerate())
                    .filter(|(_, action)| !begun || !banned.contains(&key(action.commands())))
                    .map(|(index, action)| {
                        let k = key(action.commands());
                        let old = way.gains.get(&k).or(self.hints.get(&k)).copied();
                        (old.unwrap_or(i64::MAX), index)
                    })
                    .collect();
                order.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
                let mut gained = false;
                let mut rest = false;
                for (old, index) in order {
                    // The last check of a way: all of what is left, for the best.
                    let least = if gained || !rest {
                        next.get(width - 1).map_or(way.score, |way| way.score)
                    } else {
                        way.score
                    };
                    let least = least.max(way.score);
                    if old != i64::MAX && old <= least - way.score {
                        // Others go on better, or this one has nothing left that gained.
                        if gained || old > 0 {
                            gained = true;
                            break;
                        }
                        rest = true;
                    }
                    if self.spent_soon() {
                        break;
                    }
                    let commands = actions[index].commands();
                    let mut end = way.end.clone();
                    if !apply_all(&mut end, commands) {
                        way.gains.insert(key(commands), i64::MIN / 4);
                        continue;
                    }
                    let score = self.score(&end, &[], way.score, None);
                    way.gains.insert(key(commands), score - way.score);
                    if score <= way.score {
                        continue;
                    }
                    gained = true;
                    let mark = net::mark_of(&end, self.me);
                    if score <= least && next.len() >= width
                        || next.iter().any(|other| other.mark == mark)
                    {
                        continue;
                    }
                    let mut whole = way.commands.clone();
                    whole.extend_from_slice(commands);
                    let at = next.partition_point(|other| other.score >= score);
                    let made = Way {
                        mark,
                        commands: whole,
                        end,
                        score,
                        first: way.first.or(Some(key(commands))),
                        gains: Gains::default(),
                    };
                    next.insert(at, made);
                    next.truncate(width);
                }
                for (&k, &gain) in &way.gains {
                    let known = all.entry(k).or_insert(gain);
                    *known = (*known).max(gain);
                }
                for other in &mut next {
                    if other.gains.is_empty() && other.commands.starts_with(&way.commands) {
                        other.gains.clone_from(&way.gains);
                    }
                }
                if !gained {
                    ends.push(way);
                }
            }
            level = next;
        }
        for (k, gain) in all {
            let hint = self.hints.entry(k).or_insert(gain);
            *hint = (*hint).max(gain);
        }
        ends.sort_by_key(|way| std::cmp::Reverse(way.score));
        ends.into_iter()
            .map(|way| Plan {
                commands: way.commands,
                end: way.end,
                first: way.first,
                own: None,
                tried: (0, 0),
                probed: false,
            })
            .collect()
    }

    /// The limit of a climb of the opponent's.
    fn reply_limit(&self) -> Limit {
        Limit {
            max_evals: crate::knob!("effort") as u64,
            ..self.limit
        }
    }

    /// The replies of the opponent to a plan, on `next`, the state after
    /// our turn ends ([`after_turn`]): its lethal chain, its best cuts
    /// and its own plans ([`REPLY_CLIMBS`] climbs, E207), the first of which
    /// goes on from the reply `known` (E224).
    fn replies(&self, next: &State, known: Option<&[Command]>, end: &State) -> Vec<Vec<Command>> {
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
            crate::knob!("cuts") as usize,
        ) {
            out.push(cut.commands);
        }
        // The opponent's own plan (E019): a climb from its seat, with moves,
        // trainings and cuts, scored by the evaluation from its side.
        let mut theirs = Search::new(opponent, true, self.reply_limit());
        let told = crate::knob!("told") == 1;
        if told {
            theirs.hints = TOLD.with(|told| std::mem::take(&mut told.borrow_mut()[0][opponent]));
        }
        let mut after = next.clone();
        let mut kept = known.unwrap_or_default().to_vec();
        kept.retain(|&command| after.apply(command));
        // E207: more climbs of the opponent's, each barred from the first
        // actions of the ones before, for replies of other kinds.
        let mut banned = Vec::new();
        for climb in 0..crate::knob!("replies") as usize {
            theirs.evals = 0;
            // Scratch (study 4506): a plan that what is found already puts out of the
            // running needs no second climb.
            if let Some(floor) = self.floor.filter(|_| climb > 0) {
                let found: Vec<Reply> = (out.iter())
                    .filter(|commands| !commands.is_empty())
                    .map(|commands| self.reply(next, commands.clone()))
                    .collect();
                if self.rate(end, &found, floor, None) <= floor {
                    break;
                }
            }
            if climb == 0 && !kept.is_empty() && after.outcome().is_none() {
                let kept = std::mem::take(&mut kept);
                out.push(theirs.onward(&after, kept, &[], &[]).commands);
            } else {
                let style = net::STYLE.get();
                if climb == 1 {
                    net::STYLE.set(crate::knob!("theirs"));
                }
                let plan = theirs.climb(next, &[], &banned, true);
                net::STYLE.set(style);
                out.push(plan.commands);
                // A climb that found nothing would bar nothing new.
                let Some(first) = plan.first else { break };
                banned.push(first);
            }
        }
        if told {
            TOLD.with(|told| told.borrow_mut()[0][opponent] = theirs.hints);
        }
        out.retain(|commands| !commands.is_empty());
        out
    }

    /// The replies to the plan that ends in `end`, each with its damage,
    /// searched from the worst of `memory` for this plan.
    fn answers(&self, end: &State, memory: &[Reply]) -> Vec<Reply> {
        let turn = after_turn(end);
        let known = self.worst_of(end, memory);
        self.replies(&turn, known.map(|reply| reply.commands.as_slice()), end)
            .into_iter()
            .map(|commands| self.reply(&turn, commands))
            .collect()
    }

    /// The one of `replies` that hurts the plan ending in `end` most: most of them
    /// were rated for it already (E227).
    fn worst_of<'a>(&self, end: &State, replies: &'a [Reply]) -> Option<&'a Reply> {
        self.rate(end, replies, i64::MIN, None);
        let values = self.values.borrow();
        let by_value = replies.iter().zip(values.iter());
        by_value
            .min_by_key(|(_, value)| **value)
            .map(|(reply, _)| reply)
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
                let all: Vec<Reply> = memory.iter().chain(&own).cloned().collect();
                let worst = self.worst_of(&plan.end, &all);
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
                    let told = crate::knob!("told") == 1;
                    let seat = turn.to_act();
                    if told {
                        theirs.hints =
                            TOLD.with(|told| std::mem::take(&mut told.borrow_mut()[0][seat]));
                    }
                    let style = net::STYLE.get();
                    net::STYLE.set(crate::knob!("attack"));
                    let found =
                        theirs.onward(&after, std::mem::take(&mut kept), &[], &[key(&[gone])]);
                    if told {
                        TOLD.with(|told| told.borrow_mut()[0][seat] = theirs.hints);
                    }
                    net::STYLE.set(style);
                    if !found.commands.is_empty() {
                        own.push(self.reply(&turn, found.commands));
                        remember(&own[own.len() - 1..], memory);
                    }
                }
                if gone.is_none() && crate::knob!("duel") == 1 && plan.tried.1 == commands.len() + 1
                {
                    // Scratch (study 4520): the worst reply with two actions more.
                    let mut theirs = Search::new(turn.to_act(), true, self.reply_limit());
                    theirs.limit.max_evals = 2 * theirs.limit.max_evals;
                    let reply = Plan {
                        commands: kept,
                        end: after,
                        first: None,
                        own: None,
                        tried: (0, 0),
                        probed: false,
                    };
                    if let Some(found) = theirs.paired(&[reply], &[], &mut Vec::new()) {
                        own.push(self.reply(&turn, found.commands));
                        remember(&own[own.len() - 1..], memory);
                    }
                } else if gone.is_none() {
                    plan.own = Some(own);
                    return false;
                }
            }
            plan.own = Some(own);
            let now = self.final_score(plan, memory);
            if now < score - crate::knob!("deeper") {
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
        let now = clock();
        let share = match (full.soft, full.hard) {
            (Some(soft), Some(hard)) => Some((hard - soft).div_f64(1.0 - SOFT_SHARE).mul_f64(0.05)),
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
        if let Some(reply) = plan.worst() {
            start.commands.clone_from(&reply.commands);
        }
        OURS.set(false);
        let found = think_in(&turn, limit, &mut start, None).commands;
        if found.is_empty() {
            return false;
        }
        let mut own = plan.own.take().unwrap_or_default();
        own.push(self.reply(&turn, found));
        remember(&own[own.len() - 1..], memory);
        plan.own = Some(own);
        self.final_score(plan, memory) < score - crate::knob!("deeper")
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
        place: &mut Place,
    ) -> Option<Plan> {
        let mut best: Option<(i64, usize)> = None;
        for (index, plan) in plans.iter().enumerate() {
            let score = self.rate(&plan.end, memory, best.map_or(i64::MIN, |b| b.0), None);
            if best.is_none_or(|(top, _)| score > top) {
                best = Some((score, index));
            }
        }
        let mut index = best?.1;
        let at;
        let runners = if self.opponent || self.blend.0 == 0 {
            1
        } else {
            crate::knob!("runners")
        };
        if runners > 1 {
            // Scratch (study 4502): the best plan that has a command left to take out,
            // among the first few.
            let mut order: Vec<(i64, usize)> = (plans.iter().enumerate())
                .map(|(index, plan)| (-self.rate(&plan.end, memory, i64::MIN, None), index))
                .collect();
            order.sort_unstable();
            self.mends.resize(plans.len(), 0);
            let left = (order.iter().take(runners as usize))
                .find(|&&(_, index)| self.mends[index] < plans[index].commands.len());
            index = left?.1;
            at = self.mends[index];
            self.mends[index] += 1;
        } else {
            let mine = !self.opponent && self.blend.1 > 0;
            if place.plan != index + 1 {
                place.plan = index + 1;
                place.since = 0;
                place.order.clear();
                let length = plans[index].commands.len();
                if mine && crate::knob!("resume") == 1 && length > 0 {
                    // Scratch (study 4506): goes on from the place reached.
                    place.at %= length;
                } else {
                    place.at = 0;
                }
                if mine && crate::knob!("least") > 0 {
                    // Scratch (study 4506): the command that is missed least first
                    // (1), or last (2).
                    let old = &plans[index].commands;
                    let mut order: Vec<(i64, usize)> = (0..length)
                        .map(|at| {
                            let (after, _) = without_one(root, old, at);
                            (-self.score(&after, memory, i64::MIN, None), at)
                        })
                        .collect();
                    order.sort_unstable();
                    place.order = order.into_iter().map(|(_, at)| at).collect();
                    if crate::knob!("least") == 2 {
                        place.order.reverse();
                    }
                }
            }
            let length = plans[index].commands.len();
            if place.since >= length {
                return None;
            }
            let turn = place.at % length;
            at = place.order.get(turn).copied().unwrap_or(turn);
            place.at += 1;
            place.since += 1;
        }
        let old = &plans[index].commands;
        let &gone = old.get(at)?;
        let (after, commands) = without_one(root, old, at);
        if after.outcome().is_some() {
            return None;
        }
        if crate::knob!("width") == 0 {
            return Some(self.onward(&after, commands, memory, &[key(&[gone])]));
        }
        Some(self.beam(&after, commands, Some(key(&[gone])), memory))
    }

    /// Scratch: the best of `plans` against `memory`, and its score.
    fn leading(&self, plans: &[Plan], memory: &[Reply]) -> Option<(i64, usize)> {
        let mut best: Option<(i64, usize)> = None;
        for (index, plan) in plans.iter().enumerate() {
            let score = self.rate(&plan.end, memory, best.map_or(i64::MIN, |b| b.0), None);
            if best.is_none_or(|(top, _)| score > top) {
                best = Some((score, index));
            }
        }
        best
    }

    /// Scratch: the best plan with a root action put before it, what no longer fits
    /// leaving it: the best of the next `front` such plans, climbed on, or `None` when
    /// all are far below it. Actions that push nothing out are left to the climbs.
    fn fronted(
        &mut self,
        root: &State,
        plans: &[Plan],
        memory: &[Reply],
        place: &mut (usize, usize),
    ) -> Option<Plan> {
        let (top, index) = self.leading(plans, memory)?;
        if place.0 != index + 1 {
            *place = (index + 1, 0);
        }
        let old = &plans[index].commands;
        let mut actions = self.root_actions.clone()?;
        let gain = |action: &Action| self.hints.get(&key(action.commands())).copied();
        actions.sort_by_key(|action| std::cmp::Reverse(gain(action).unwrap_or(0)));
        let mut best: Option<(State, Vec<Command>)> = None;
        let mut bound = top - 15;
        let mut tried = 0;
        for action in actions.iter().skip(place.1) {
            if tried >= crate::knob!("front") || self.spent_soon() {
                break;
            }
            place.1 += 1;
            if action
                .commands()
                .iter()
                .all(|command| old.contains(command))
            {
                continue;
            }
            let mut after = root.clone();
            if !apply_all(&mut after, action.commands()) || after.outcome().is_some() {
                continue;
            }
            let mut commands = action.commands().to_vec();
            let before = commands.len();
            for &command in old {
                if !commands[..before].contains(&command) && after.apply(command) {
                    commands.push(command);
                }
            }
            let kept = (old.iter()).filter(|command| commands.contains(command));
            if kept.count() == old.len() {
                continue;
            }
            tried += 1;
            let score = self.score(&after, memory, bound, None);
            if score > bound {
                bound = score;
                best = Some((after, commands));
            }
        }
        let (after, commands) = best?;
        Some(self.onward(&after, commands, memory, &[]))
    }

    /// Scratch: the best plan up to its next step, and a climb from there without the
    /// command that comes next. `None` once every step was.
    fn forked(
        &mut self,
        root: &State,
        plans: &[Plan],
        memory: &[Reply],
        place: &mut (usize, usize),
    ) -> Option<Plan> {
        let (_, index) = self.leading(plans, memory)?;
        if place.0 != index + 1 {
            *place = (index + 1, 1);
        }
        let old = &plans[index].commands;
        let &gone = old.get(place.1)?;
        let mut after = root.clone();
        let kept = old[..place.1].to_vec();
        place.1 += 1;
        if !apply_all(&mut after, &kept) || after.outcome().is_some() {
            return None;
        }
        if crate::knob!("forbid") == 1 {
            self.barred.push(key(&[gone]));
        }
        let plan = self.onward(&after, kept, memory, &[key(&[gone])]);
        self.barred.clear();
        Some(plan)
    }

    /// Scratch: the best plan without the part that `zone` says, and a beam from there.
    /// `None` when it was done already, or when it takes out nothing.
    fn rebuilt(
        &mut self,
        root: &State,
        plans: &[Plan],
        memory: &[Reply],
        done: &mut Vec<(usize, u64)>,
    ) -> Option<Plan> {
        let (_, index) = self.leading(plans, memory)?;
        let plan = &plans[index];
        let all: Vec<Reply> = memory
            .iter()
            .chain(plan.own.iter().flatten())
            .cloned()
            .collect();
        let worst = self.worst_of(&plan.end, &all)?;
        let zone = crate::knob!("zone");
        let id = (index, if zone == 1 { worst.hash } else { 0 });
        if done.contains(&id) {
            return None;
        }
        done.push(id);
        let out = |command: &Command| match (zone, *command) {
            (_, Command::Wait) => false,
            (1, Command::Move { x, y, .. })
            | (1, Command::Train { x, y, .. })
            | (1, Command::BuildMine { x, y } | Command::BuildTower { x, y }) => {
                worst.near.test(usize::from(y) * SIZE + usize::from(x))
            }
            (2, Command::Move { .. }) => false,
            (3, command) => matches!(command, Command::Move { .. }),
            _ => true,
        };
        let gone = *plan.commands.iter().find(|command| out(command))?;
        let mut after = root.clone();
        let mut commands = Vec::new();
        for command in plan.commands.iter().filter(|command| !out(command)) {
            if after.apply(*command) {
                commands.push(*command);
            }
        }
        if after.outcome().is_some() {
            return None;
        }
        Some(self.beam(&after, commands, Some(key(&[gone])), memory))
    }

    /// Scratch (study 4518): the best plan with two actions more that gain only together,
    /// climbed on. Once for each best plan, then (study 4520) for the second best.
    fn paired(&mut self, plans: &[Plan], memory: &[Reply], seen: &mut Vec<u64>) -> Option<Plan> {
        let best = self.best(plans, memory)?.1;
        let mut plan = &plans[best];
        let mut mark = net::mark_of(&plan.end, self.me);
        if seen.contains(&mark) && !self.opponent && crate::knob!("next") == 1 {
            let mut top = i64::MIN;
            for (index, other) in plans.iter().enumerate() {
                let other_mark = net::mark_of(&other.end, self.me);
                if index != best && other.own.is_some() && other_mark != mark {
                    let score = self.final_score(other, memory);
                    if score > top {
                        top = score;
                        plan = other;
                    }
                }
            }
            mark = net::mark_of(&plan.end, self.me);
        }
        if seen.contains(&mark) || plan.end.outcome().is_some() {
            return None;
        }
        seen.push(mark);
        let (after, added) = self.double(&plan.end, memory, None, 0)?;
        let commands = [plan.commands.as_slice(), &added].concat();
        Some(self.onward(&after, commands, memory, &[]))
    }

    /// Scratch (study 4520): the best plan with one command taken out, never the one put back
    /// first, and two actions in its place.
    fn exchanged(
        &mut self,
        root: &State,
        plans: &[Plan],
        memory: &[Reply],
        place: &mut (usize, usize),
    ) -> Option<Plan> {
        let index = self.best(plans, memory)?.1;
        if place.0 != index + 1 {
            *place = (index + 1, 0);
        }
        let plan = &plans[index];
        let &gone = plan.commands.get(place.1)?;
        let (after, kept) = without_one(root, &plan.commands, place.1);
        place.1 += 1;
        if after.outcome().is_some() {
            return None;
        }
        let top = self.score(&plan.end, memory, i64::MIN, None);
        let (after, added) = self.double(&after, memory, Some(top), key(&[gone]))?;
        let commands = [kept.as_slice(), &added].concat();
        Some(self.onward(&after, commands, memory, &[]))
    }

    /// Scratch: two actions from `from` that make more than `top` together, or than `from`
    /// itself: each of the first ones that lose least, not that whose key is `gone`, then
    /// those near what it changed or that it makes possible.
    fn double(
        &mut self,
        from: &State,
        memory: &[Reply],
        top: Option<i64>,
        gone: u64,
    ) -> Option<(State, Vec<Command>)> {
        let here = self.score(from, memory, i64::MIN, None);
        let known = self.values.borrow().clone();
        let base = top.unwrap_or(here);
        let replies = || memory.iter().map(|reply| reply.commands.as_slice());
        let mut actions = Vec::new();
        generate(from, &mut actions, (MACRO_LENGTH, self.later));
        blockers(from, replies(), &mut actions);
        let mut alone: Vec<(i64, usize)> = Vec::new();
        let least = here - crate::knob!("loss");
        for (index, action) in actions.iter().enumerate() {
            if self.spent_soon() {
                return None;
            }
            let mut next = from.clone();
            if key(action.commands()) != gone && apply_all(&mut next, action.commands()) {
                let score = self.score(&next, memory, least, Some((from, &known)));
                if score > least {
                    alone.push((score, index));
                }
            }
        }
        alone.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        let old: Vec<u64> = actions.iter().map(|a| key(a.commands())).collect();
        let mut best: Option<(i64, State, Vec<Command>)> = None;
        let mut more = Vec::new();
        for &(score, index) in alone.iter().take(crate::knob!("firsts") as usize) {
            let first = actions[index].commands();
            let mut after = from.clone();
            if !apply_all(&mut after, first) || after.outcome().is_some() {
                continue;
            }
            if score > best.as_ref().map_or(base, |best| best.0) {
                best = Some((score, after.clone(), first.to_vec()));
            }
            let zone = self.changed(from, &after);
            let zone = zone | zone.neighbours();
            let zone = zone | zone.neighbours();
            generate(&after, &mut more, (MACRO_LENGTH, self.later));
            blockers(&after, replies(), &mut more);
            for action in &more {
                let commands = action.commands();
                let near = commands.iter().any(|command| match *command {
                    Command::Move { x, y, .. }
                    | Command::Train { x, y, .. }
                    | Command::BuildMine { x, y }
                    | Command::BuildTower { x, y } => {
                        zone.test(usize::from(y) * SIZE + usize::from(x))
                    }
                    #[allow(unreachable_patterns)]
                    _ => false,
                });
                if !near && old.contains(&key(commands)) {
                    continue;
                }
                if self.spent_soon() {
                    break;
                }
                let mut next = after.clone();
                if !apply_all(&mut next, commands) {
                    continue;
                }
                let least = best.as_ref().map_or(base, |best| best.0);
                let score = self.score(&next, memory, least, None);
                if score > least {
                    best = Some((score, next, [first, commands].concat()));
                }
            }
        }
        #[cfg(feature = "analysis")]
        if std::env::var_os("PAIRS_SAY").is_some() {
            let (gain, long) = (best.as_ref()).map_or((0, 0), |best| (best.0 - base, best.2.len()));
            let kind = if self.opponent {
                2
            } else {
                i32::from(top.is_some())
            };
            eprintln!(
                "pairs {kind} {} {} {gain} {long}",
                from.game_turn(),
                self.evals
            );
        }
        let (_, after, added) = best?;
        Some((after, added))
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
    // The best plan's own mean is asked only when another is close.
    let mut chosen = None;
    for (other, score) in scores.iter().enumerate() {
        let close = score.is_some_and(|score| score >= top.saturating_sub(near));
        if other == index || !close || !searched[other] {
            continue;
        }
        let best = chosen.get_or_insert_with(|| (mean(index), index));
        let value = mean(other);
        if value > best.0 {
            *best = (value, other);
        }
    }
    chosen.map(|(_, at)| at).filter(|&at| at != index)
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

    /// E226: the best in `state`, the place of a short game, of `answer`, what its
    /// own search found, and of what those of the same turn `found` in the others,
    /// each scored against every reply that one of them knows, and `next`, the turns
    /// played after it. With the replies of its own search alone, a plan looks
    /// better than another when its search only missed the answer that the other's
    /// found.
    fn crossed(
        &self,
        state: &State,
        answer: Vec<Command>,
        found: &[(State, Start)],
        next: &[Turn],
    ) -> (i64, Vec<Command>) {
        let me = state.to_act();
        let mut search = Search::new(me, false, self.limit);
        search.prey = prey(state, me);
        search.salt = salt();
        let mut memory = Vec::new();
        for (_, start) in found {
            remember(&start.memory, &mut memory);
        }
        for (_, turn, commands) in next {
            let reply = search.reply(turn, commands.clone());
            if memory.iter().all(|known| known.commands != reply.commands) {
                memory.push(reply);
            }
        }
        let mut best = (i64::MIN, Vec::new());
        let others = found.iter().map(|(_, start)| start.commands.clone());
        for mut commands in std::iter::once(answer).chain(others) {
            clock();
            let mut end = state.clone();
            commands.retain(|&command| end.apply(command));
            let score = search.rate(&end, &memory, best.0, None);
            if score > best.0 {
                best = (score, commands);
            }
        }
        best
    }

    /// E226: `old`, whose worst reply makes `score` of it once those `found` by the
    /// opponent's searches are known, mended against them, `memory` and its own
    /// ([`Search::mended`]): a plan with a better worst reply, its own searched
    /// too, and that score.
    fn repaired(
        &self,
        (root, memory): (&State, &[Reply]),
        (old, score): (&Plan, i64),
        found: &[(State, Start)],
        limit: Limit,
    ) -> Option<(Plan, i64)> {
        let mut search = Search::new(self.me, false, limit);
        search.prey.clone_from(&self.prey);
        search.salt = self.salt;
        search.blend = self.blend;
        let after = after_turn(&old.end);
        let new = (found.iter()).map(|(_, start)| self.reply(&after, start.commands.clone()));
        let mut memory = memory.to_vec();
        for reply in old.own.iter().flatten().cloned().chain(new) {
            if memory.iter().all(|known| known.commands != reply.commands) {
                memory.push(reply);
            }
        }
        let (mut best, mut place) = (score, Place::default());
        let mut plans = vec![old.clone()];
        while !search.spent() {
            let Some(plan) = search.mended(root, &plans, &memory, &mut place) else {
                break;
            };
            let score = search.rate(&plan.end, &memory, best, None);
            if score > best {
                best = score;
                plans.push(plan);
            }
        }
        let mut plan = plans.pop().filter(|_| best > score)?;
        plan.own = Some(search.answers(&plan.end, &memory));
        best = search.final_score(&plan, &memory);
        (best > score).then_some((plan, best))
    }

    /// Makes a search of the short games from `state` begin with the best plan there
    /// of all that those before it found, its own kept start among them (E227): the
    /// positions of a round are close, and a plan good in one often is in another.
    fn best_known(state: &State, limit: Limit, start: &mut Start, found: &[(State, Start)]) {
        let me = state.to_act();
        let mut search = Search::new(me, false, limit);
        search.prey = prey(state, me);
        search.salt = salt();
        let mut top = i64::MIN;
        let others = found.iter().map(|(_, start)| start.commands.clone());
        for mut commands in std::iter::once(std::mem::take(&mut start.commands)).chain(others) {
            let mut end = state.clone();
            commands.retain(|&command| end.apply(command));
            let score = search.rate(&end, &start.memory, top, None);
            if score > top {
                (top, start.commands) = (score, commands);
            }
        }
    }

    /// E224: the plan to play among `plans`, `today` being the search's choice:
    /// from each of the best ([`compared`]), the opponent plays the turn that a
    /// search finds for it, then a search of ours says what that is worth. Each
    /// answer found is tried in the other games too ([`Search::crossed`]), and the
    /// opponent's once more against ours. The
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
        from: (&State, &[Reply]),
    ) -> Option<usize> {
        let today = today?;
        if scores[today].is_none_or(|score| score >= WIN / 4) {
            return None;
        }
        let mut candidates = compared(plans, scores, today);
        let picks = [0, 1, 1, 2][crate::knob!("pick") as usize];
        if picks > 0 && candidates.len() == crate::knob!("played") as usize {
            // The last places go to the plans that the networks alone prefer.
            let mut by: Vec<(i64, usize)> = (0..plans.len())
                .filter(|&index| scores[index].is_some() && plans[index].own.is_some())
                .filter(|&index| {
                    scores[today].unwrap_or(0) - scores[index].unwrap_or(0) <= crate::knob!("far")
                })
                .map(|index| (net::bare(&after_turn(&plans[index].end), self.me), index))
                .collect();
            by.sort_by_key(|&(score, _)| std::cmp::Reverse(score));
            if crate::knob!("pick") == 1 {
                by.truncate(1);
                by.retain(|(_, index)| !candidates.contains(index));
            }
            let kept = candidates.len() - picks;
            let mut ends: Vec<_> = (candidates[..kept].iter())
                .map(|&index| eval_words(&plans[index].end, 0))
                .collect();
            let mut more: Vec<usize> = Vec::new();
            for index in by
                .into_iter()
                .map(|(_, index)| index)
                .chain(candidates[kept..].to_vec())
            {
                let end = eval_words(&plans[index].end, 0);
                if more.len() < picks && !ends.contains(&end) {
                    ends.push(end);
                    more.push(index);
                }
            }
            candidates.truncate(kept);
            candidates.extend(more);
        }
        let margin = scaled(PLAY_MARGIN_US);
        let hard = full
            .hard
            .map(|hard| hard.checked_sub(margin).unwrap_or(hard));
        // The searches left in this round, which share the time left: the opponent's
        // get `PLAY_THEIRS` times ours.
        let mut left = 2 * candidates.len() as u32;
        let short =
            |hard: Instant, least: f64, left: u32| time_to(hard, clock()) < scaled(least) * left;
        if candidates.len() < 2 || hard.is_some_and(|hard| short(hard, PLAY_LEAST_US, left)) {
            return None;
        }
        // Each game: its plan, where it is, and what is said of the plan for us:
        // its own score, then those of the opponent's last search and of ours.
        let mut games: Vec<(usize, State, [i64; 3])> = candidates
            .into_iter()
            .map(|index| {
                let own = scores[index].unwrap_or(0);
                (index, after_turn(&plans[index].end), [own, 0, 0])
            })
            .collect();
        // The answer of a search from `state`, which starts from `known`, for one
        // part in `parts` of the time left.
        let search =
            |state: &State, known: Option<&Reply>, found: &mut Vec<(State, Start)>, parts: f64| {
                let now = clock();
                let share = hard.map(|hard| time_to(hard, now).div_f64(parts));
                let limit = Limit {
                    soft: share
                        .map(|share| now + share.mul_f64(crate::knob!("soft") as f64 / 100.0)),
                    hard: share.map(|share| now + share),
                    max_evals: match share {
                        Some(_) => u64::MAX,
                        None => (full.max_evals * PLAY_TRIES_PCT / 100).max(1),
                    },
                };
                let near = found.iter().min_by_key(|(from, _)| apart(from, state));
                let mut start: Start = near.map(|(_, start)| start.clone()).unwrap_or_default();
                if let Some(reply) = known {
                    start.commands.clone_from(&reply.commands);
                }
                if !found.is_empty() {
                    Search::best_known(state, limit, &mut start, found);
                }
                let answer = think_in(state, limit, &mut start, None).commands;
                found.push((state.clone(), start));
                answer
            };
        // A plan's score once the answers found are known.
        let answered = |plan: &Plan, score: i64, found: &[(State, Start)]| {
            let after = after_turn(&plan.end);
            let replies: Vec<Reply> = (found.iter())
                .map(|(_, start)| self.reply(&after, start.commands.clone()))
                .collect();
            score.min(self.rate(&plan.end, &replies, i64::MIN, None))
        };
        for round in 0..PLAY_ROUNDS {
            left = 2 * games.len() as u32;
            // Time left over, as in the first turns, plays the games on.
            if round > 0 && hard.is_none_or(|hard| short(hard, PLAY_MORE_US, left)) {
                break;
            }
            // Where the opponent's searches and ours of this round started, and
            // what they found: the next ones start from there.
            let mut found: [Vec<(State, Start)>; 2] = Default::default();
            // The turns played.
            let mut turns: [Vec<Turn>; 2] = Default::default();
            for (turn, found) in found.iter_mut().enumerate() {
                OURS.set(turn == 1);
                if turn == 1 {
                    // A plan that the opponent's answers put far behind is out.
                    let worth = |said: &[i64; 3]| {
                        let [own, theirs, _] = PLAY_WEIGHTS;
                        (own * likely(said[0]) + theirs * likely(said[1])) / (own + theirs)
                    };
                    let top = (games.iter()).fold(0.0, |top, game| worth(&game.2).max(top));
                    games.retain(|(_, _, said)| {
                        worth(said) >= top - crate::knob!("behind") as f64 / 100.0
                    });
                }
                // The games that are not over, whose searches share the time left.
                let mut on: Vec<_> = games
                    .iter_mut()
                    .filter_map(|(index, state, said)| {
                        let over = match state.outcome() {
                            Some(Outcome::Win(winner)) => {
                                Some(if winner == self.me { WIN } else { -WIN })
                            }
                            Some(Outcome::Draw) => Some(0),
                            None => said[1..].iter().copied().find(|s| s.abs() >= WIN / 4),
                        };
                        if let Some(score) = over {
                            said[1..].fill(score);
                            return None;
                        }
                        Some((*index, state, said))
                    })
                    .collect();
                left = ((2 - turn) * on.len()) as u32;
                let mut answers = Vec::new();
                for (index, state, _) in &on {
                    // The opponent's starts from the worst reply found for the plan.
                    let known = plans[*index].worst().filter(|_| turn == 0 && round == 0);
                    // The first answer, from which the others start, takes longer.
                    let first = turn == 0 && answers.is_empty() && left > 2;
                    let ours = if turn == 0 { on.len() as f64 } else { 0.0 };
                    let parts =
                        f64::from(left) - ours + ours * 100.0 / crate::knob!("longer") as f64;
                    let parts = parts
                        / if first {
                            crate::knob!("opens") as f64 / 100.0
                        } else {
                            1.0
                        };
                    answers.push(search(state, known, found, parts));
                    left -= 1;
                }
                // The worst reply known to each plan is tried in the other games too.
                for (index, state, _) in on.iter().filter(|_| turn == 0 && round == 0) {
                    if let Some(reply) = plans[*index].worst() {
                        let mut start = Start::default();
                        start.commands.clone_from(&reply.commands);
                        found.push(((**state).clone(), start));
                    }
                }
                for ((index, state, said), answer) in on.iter_mut().zip(answers) {
                    let (score, commands) = self.crossed(state, answer, found, &[]);
                    said[1 + turn] = if turn == 0 { -score } else { score };
                    if turn == 0 && round == 0 {
                        said[0] = answered(&plans[*index], said[0], found);
                    }
                    turns[turn].push((*index, state.clone(), commands.clone()));
                    state.apply_and_end_turn(&commands);
                }
                if turn == 1 || round > 0 {
                    continue;
                }
                // The best plan mended, when the answers hurt it, in the place of
                // the worst.
                let by_score = |game: &usize| games[*game].2[0];
                let least = (0..games.len()).min_by_key(by_score)?;
                let (top, _, said) = *(games.iter().rev()).max_by_key(|(_, _, said)| said[0])?;
                let before = games.iter().filter_map(|game| scores[game.0]).max()?;
                if before - said[0] < crate::knob!("hurt") {
                    continue;
                }
                let now = clock();
                let until = hard.map(|hard| {
                    now + time_to(hard, now).mul_f64(crate::knob!("mendshare") as f64 / 100.0)
                });
                let limit = Limit {
                    soft: until,
                    hard: until,
                    max_evals: until.map_or(full.max_evals / 10, |_| u64::MAX),
                };
                let old = (&plans[top], said[0]);
                if let Some((plan, score)) = self.repaired(from, old, found, limit) {
                    let state = after_turn(&plan.end);
                    let answer = search(&state, plan.worst(), found, 7.0);
                    let (theirs, commands) = self.crossed(&state, answer, found, &[]);
                    let own = answered(&plan, score, found);
                    let after = then_reply(&state, &commands);
                    turns[0].retain(|turn| turn.0 != games[least].0);
                    turns[0].push((plans.len(), state, commands));
                    games[least] = (plans.len(), after, [own, -theirs, 0]);
                    plans.push(plan);
                    scores.push(Some(score));
                }
            }
            // The opponent answers again, now that our answers are known: in every
            // game, or in none once half of the margin is gone, so that the plans
            // are compared alike.
            let late = hard.map(|hard| hard + margin / 2);
            let [theirs, ours] = &turns;
            let mut again = Vec::new();
            for (index, _, said) in &games {
                if late.is_some_and(passed) {
                    again.clear();
                    break;
                }
                let of = |turns: &[Turn]| turns.iter().position(|turn| turn.0 == *index);
                again.push(if let (Some(at), Some(_)) = (of(theirs), of(ours)) {
                    let (_, before, answer) = &theirs[at];
                    -self.crossed(before, answer.clone(), &found[0], ours).0
                } else {
                    said[1]
                });
            }
            for ((_, _, said), again) in games.iter_mut().zip(again) {
                said[1] = again;
            }
            if round == 0 {
                let [_, ours] = found;
                *next = ours;
            }
        }
        let mut best = (f64::MIN, today);
        let (bare, after) = (crate::knob!("bare"), crate::knob!("after"));
        net::BOOST.set(crate::knob!("fix"));
        for (index, _, said) in games {
            let weights = [
                crate::knob!("own") as f64 / 100.0,
                PLAY_WEIGHTS[1],
                PLAY_WEIGHTS[2],
            ];
            let mut value = (said.into_iter().zip(weights))
                .map(|(score, weight)| weight * likely(score))
                .sum::<f64>();
            let plan = &plans[index];
            if bare > 0 {
                let own = net::bare(&after_turn(&plan.end), self.me);
                value += bare as f64 / 100.0 * likely(own * crate::knob!("slope") / 100);
            }
            if index == today {
                value += crate::knob!("first") as f64 / 100.0;
            }
            if after > 0 {
                let end = match plan.worst() {
                    Some(reply) => after_reply(&plan.end, &reply.commands),
                    None => after_turn(&plan.end),
                };
                value += after as f64 / 100.0 * likely(net::bare(&end, self.me));
            }
            let turn = after_turn(&plan.end);
            let over = turn.outcome().is_some();
            if crate::knob!("tempo") > 0 && !over {
                let passed = net::bare(&then_reply(&turn, &[]), self.me);
                value += crate::knob!("tempo") as f64 / 100.0 * likely(passed);
            }
            if crate::knob!("dread") > 0 && !over {
                let own = plan.own.iter().flatten();
                let worst = (from.1.iter().chain(own))
                    .map(|reply| net::bare(&then_reply(&turn, &reply.commands), self.me))
                    .min();
                if let Some(worst) = worst {
                    value += crate::knob!("dread") as f64 / 100.0 * likely(worst);
                }
            }
            if crate::knob!("mean") > 0 && !over {
                let own = plan.own.iter().flatten();
                let all: Vec<f64> = (from.1.iter().chain(own))
                    .map(|reply| likely(net::score(&then_reply(&turn, &reply.commands), self.me)))
                    .collect();
                if !all.is_empty() {
                    let mean = all.iter().sum::<f64>() / all.len() as f64;
                    value += crate::knob!("mean") as f64 / 100.0 * mean;
                }
            }
            if value > best.0 {
                best = (value, index);
            }
        }
        net::BOOST.set(100);
        Some(best.1)
    }
}

/// `micros` microseconds at CodinGame's time scale.
fn scaled(micros: f64) -> Duration {
    Duration::from_secs_f64(micros / 1e6 * cg_core::time::time_scale().min(100.0))
}

/// The win chance that a score of the short games ([`Search::play_on`]) stands
/// for. They come from searches, so they are closer to certain than a network's
/// (`chance` of the library).
fn likely(score: i64) -> f64 {
    1.0 / (1.0 + (-score as f64 / 50.0).exp())
}

/// How many bits of their [`eval_words`] tell two positions apart.
fn apart(a: &State, b: &State) -> u32 {
    let pairs = eval_words(a, 0).into_iter().zip(eval_words(b, 0));
    pairs.map(|(a, b)| (a ^ b).count_ones()).sum()
}

/// The replies already found for a plan that ends in the same position as
/// `end` (E126): plans whose commands differ only in their order often do,
/// and the replies depend on the position alone.
/// Scratch: the plan being mended, and where in it.
#[derive(Default)]
struct Place {
    /// The plan's place, plus one.
    plan: usize,
    at: usize,
    /// How many commands were taken out since it became the best.
    since: usize,
    order: Vec<usize>,
}

/// What the commands `old` lead to without the one at `at`, and those that remain.
fn without_one(root: &State, old: &[Command], at: usize) -> (State, Vec<Command>) {
    let mut after = root.clone();
    let mut commands = Vec::new();
    for (i, &command) in old.iter().enumerate() {
        // A command that needed the one taken out goes with it.
        if i != at && after.apply(command) {
            commands.push(command);
        }
    }
    (after, commands)
}

fn known_answers(plans: &[Plan], end: &State) -> Option<Vec<Reply>> {
    plans
        .iter()
        .find(|p| p.own.is_some() && eval_words(&p.end, 0) == eval_words(end, 0))
        .and_then(|p| p.own.clone())
}

/// A turn of a short game: the game's plan, where it was, what was played.
type Turn = (usize, State, Vec<Command>);

/// The plans that short games compare, [`PLAYED`] at most: the search's choice
/// `today`, then the others by score, best first, but for those that end in the
/// position of one before. A plan whose own replies were not searched is not
/// among them ([`SKIP_WEAK`]): its score is known against the memory alone.
fn compared(plans: &[Plan], scores: &[Option<i64>], today: usize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..plans.len())
        .filter(|&index| index != today && scores[index].is_some() && plans[index].own.is_some())
        .collect();
    order.sort_by_key(|&index| std::cmp::Reverse(scores[index]));
    let mut ends = Vec::new();
    std::iter::once(today)
        .chain(order)
        .filter(|&index| {
            let end = eval_words(&plans[index].end, 0);
            let new = !ends.contains(&end);
            ends.push(end);
            new
        })
        .take(crate::knob!("played") as usize)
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
    memory.truncate(crate::knob!("cap") as usize);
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
/// ([`Search::play_on`]), which play none themselves.
fn think_in(state: &State, limit: Limit, start: &mut Start, next: Option<&mut Next>) -> Thought {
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
    let mut climbs_until = at(CLIMB_SHARE);
    if let (Some(soft), Some(hard), true) = (limit.soft, limit.hard, play) {
        let turn = (hard - soft).div_f64(1.0 - SOFT_SHARE);
        climbs_until = hard.checked_sub(
            turn.mul_f64(crate::knob!("play") as f64 / 100.0) + scaled(PLAY_MARGIN_US),
        );
    }
    let limit_of_climbs = Limit {
        soft: climbs_until,
        ..limit
    };
    let mut search = Search::new(me, false, limit_of_climbs);
    search.prey = prey(state, me);
    search.salt = salt();
    // Scratch (study 4511): what each action gained in the earlier searches of this turn.
    if play {
        TOLD.with(|told| *told.borrow_mut() = Default::default());
    } else if crate::knob!("heard") == 1 {
        search.hints = TOLD.with(|told| std::mem::take(&mut told.borrow_mut()[1][me]));
    }
    // Scratch (study 4503): in the short games' searches too, climbs without the replies
    // (2: the mends and the choice by the replies alone; 1: as in the turn's own search).
    let inside = match crate::knob!("inside") {
        _ if play => 0,
        // Our own searches only, not the opponent's.
        3 if OURS.get() => 2,
        3 => 0,
        inside => inside,
    };
    if play || inside == 1 {
        search.blend = (crate::knob!("climb"), crate::knob!("choice"));
    } else if inside == 2 {
        search.blend = (100, 0);
    }
    let blend = search.blend.0;
    let mut memory = std::mem::take(&mut start.memory);
    let mut plans: Vec<Plan> = Vec::new();
    let mut banned = Vec::new();
    // Set when no first action left improves the plan (E029).
    let mut exhausted = false;
    let mut second = false;
    let mut forced: Vec<Action> = Vec::new();
    // E200: the best final score of the plans whose replies were searched.
    let mut incumbent: Option<i64> = None;
    // E220: the plan mended last and its next command to take out.
    let mut place = Place::default();
    let mut around = (0, 0);
    let mut beside = Place::default();
    // Scratch: the plan that actions were put before last, and how many were.
    let mut fronts = (0, 0);
    // Scratch (study 4518): the plans whose pairs of actions were tried.
    let mut pairs: Vec<u64> = Vec::new();
    // Scratch (study 4520): the plan whose commands were exchanged last, and the next one.
    let mut swaps = (0, 0);
    // Scratch: the plan forked last, and its next step.
    let mut forks = (0, 0);
    // Scratch: the plans rebuilt, and the reply they were rebuilt against.
    let mut rebuilt: Vec<(usize, u64)> = Vec::new();
    // Scratch (study 4500): climbs that disregard the replies find the same plan again
    // whatever replies are found, so that their first actions stay banned.
    let blind = (play || inside > 0) && blend == 100 && crate::knob!("again") == 0;
    // Scratch (study 4515): the other ends of the last climb.
    let mut held: Vec<Plan> = Vec::new();
    while thought.climbs < MAX_CLIMBS && (plans.is_empty() || !search.spent()) {
        if crate::knob!("some") == 1 {
            search.blend.0 = if thought.climbs % 4 < 2 { 0 } else { blend };
        }
        // E225: some climbs attack the best plan instead.
        let attacks = crate::knob!("every") as usize;
        let attack = play && thought.climbs % attacks == attacks - 1;
        // Scratch (study 4510): our climbs without the formula.
        let plain = if play && crate::knob!("hand") == 1 {
            0
        } else {
            100
        };
        let endless = play
            && exhausted
            && forced.is_empty()
            && crate::knob!("endless") == 1
            && thought.climbs % 4 == 0;
        let beam = play && thought.climbs == BEAM.0 && crate::knob!("beam") == 1;
        if (play || inside > 0) && crate::knob!("repair") >= 0 {
            search.blend.0 = if inside == 2 {
                0
            } else {
                crate::knob!("repair")
            };
        }
        // Scratch (study 4502): once the climbs are out of first actions.
        let free = play && exhausted && crate::knob!("dull") > 0;
        let mend = if beam {
            Some(search.beam(state, Vec::new(), None, &memory))
        } else if !attack
            && !endless
            && thought.climbs
                >= if play {
                    crate::knob!("late") as usize
                } else {
                    MEND_EVERY
                }
            && (match if play { crate::knob!("often") } else { 0 } {
                1 => thought.climbs % 3 != 1,
                2 => thought.climbs % 3 == 2,
                _ => thought.climbs % MEND_EVERY == MEND_EVERY - 1,
            } || blind && exhausted && forced.is_empty()
                || free)
        {
            let other = if play && thought.climbs % 8 == 5 && crate::knob!("zone") > 0 {
                search.rebuilt(state, &plans, &memory, &mut rebuilt)
            } else {
                None
            };
            let other = other.or_else(|| search.mended(state, &plans, &memory, &mut place));
            let other = if other.is_none() && play && crate::knob!("swap") == 1 {
                search.exchanged(state, &plans, &memory, &mut swaps)
            } else {
                other
            };
            if other.is_none() && free && crate::knob!("front") > 0 {
                search.fronted(state, &plans, &memory, &mut fronts)
            } else {
                other
            }
        } else if play && thought.climbs % 4 == 2 && crate::knob!("pairs") > 0 {
            if crate::knob!("pairs") == 1 {
                search.blend.0 = 100;
            }
            search.paired(&plans, &memory, &mut pairs)
        } else if play && thought.climbs % 8 == 6 && crate::knob!("front") > 0 {
            search.fronted(state, &plans, &memory, &mut fronts)
        } else if play
            && thought.climbs > BEAM.0
            && (thought.climbs % 8 == 6 && crate::knob!("fork") > 0
                || thought.climbs % 8 == 2 && crate::knob!("fork") > 1)
        {
            search.forked(state, &plans, &memory, &mut forks)
        } else {
            None
        };
        let mending = mend.is_some();
        search.blend.0 = blend;
        if play && thought.climbs > 2 {
            let noise = crate::knob!("noise").max(if endless { 50 } else { 0 });
            search.noise = (noise, salt());
        }
        let plan = if attack {
            None
        } else if mending {
            mend
        } else if plans.is_empty() && !start.commands.is_empty() {
            let mut after = state.clone();
            let mut kept = std::mem::take(&mut start.commands);
            kept.retain(|&command| after.apply(command));
            Some(search.onward(&after, kept, &memory, &[]))
        } else if let Some(plan) = held.pop() {
            Some(plan)
        } else if endless {
            Some(search.climb(state, &memory, &[], true))
        } else if !exhausted && play && crate::knob!("wide") > 0 {
            held = search.swath(state, &memory, &banned, crate::knob!("wide") as usize);
            held.truncate(crate::knob!("wide") as usize);
            held.reverse();
            held.pop()
        } else if !exhausted {
            let styled = play && thought.climbs % 4 == 0 && thought.climbs > 0;
            net::STYLE.set(if second {
                crate::knob!("round")
            } else if styled {
                crate::knob!("style")
            } else {
                plain
            });
            match if play { crate::knob!("exile") } else { 0 } {
                1 => search.barred.extend(banned.last()),
                2 => search.barred.extend(&banned),
                _ => {}
            }
            // Scratch (study 4500): the share differs from one climb to the next.
            let vary = if play { crate::knob!("vary") } else { 0 };
            if vary > 0 {
                let other = if thought.climbs % 4 == 0 { vary } else { -vary };
                search.blend.0 = (blend + other).clamp(0, 100);
            }
            let share = search.blend.0;
            let stage = if play { crate::knob!("stage") } else { 0 };
            let staged = stage == 2 || stage == 1 && thought.climbs % 4 == 0;
            // No regard for the replies until nothing gains, then the climb goes on with it.
            let mut plan = None;
            if staged {
                search.blend.0 = 100;
                let begun = search.climb(state, &memory, &banned, true);
                search.blend.0 = share;
                if begun.first.is_some() {
                    let first = begun.first;
                    let mut whole = search.onward(&begun.end, begun.commands, &memory, &[]);
                    whole.first = first;
                    plan = Some(whole);
                }
            }
            let mut plan = plan.unwrap_or_else(|| search.climb(state, &memory, &banned, true));
            // The climb goes on with the share of the last choice.
            if play && crate::knob!("polish") == 1 && plan.first.is_some() {
                search.blend.0 = crate::knob!("repair").max(0);
                let first = plan.first;
                plan = search.onward(&plan.end, plan.commands, &memory, &[]);
                plan.first = first;
            }
            search.blend.0 = blend;
            search.barred.clear();
            net::STYLE.set(100);
            Some(plan)
        } else if let Some(plan) = if play && thought.climbs % 4 == 0 {
            // Scratch (study 4506): near the best plan, by climbs without the replies.
            search.blend.0 = 100;
            let plan = match crate::knob!("near") {
                1 => search.mended(state, &plans, &memory, &mut beside),
                2 => search.forked(state, &plans, &memory, &mut around),
                _ => None,
            };
            search.blend.0 = blend;
            plan
        } else {
            None
        } {
            Some(plan)
        } else if let Some(action) = if play && crate::knob!("dull") == 2 {
            None
        } else {
            forced.pop()
        } {
            net::STYLE.set(plain);
            let plan = search.forced(state, &action, &memory);
            net::STYLE.set(100);
            let Some(plan) = plan else {
                continue;
            };
            Some(plan)
        } else if play {
            None
        } else {
            break;
        };
        search.noise = (0, 0);
        thought.climbs += 1;
        let Some(mut plan) = plan else {
            // Without end once no first action is left (E224).
            let steps = if attack {
                crate::knob!("steps") as usize
            } else {
                usize::MAX
            };
            let worse = play
                && !attack
                && crate::knob!("probe") == 1
                && search.probed(&mut plans, &mut memory, limit);
            if worse || search.deepen(&mut plans, &mut memory, steps) {
                // The climbs start over against the reply found.
                search.path.clear();
                if !blind {
                    exhausted = false;
                    banned.clear();
                }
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
        let given_up = std::mem::take(&mut search.dropped);
        let weak = given_up
            || incumbent.is_some_and(|top: i64| {
                let bound = top.saturating_sub(if play {
                    crate::knob!("weak")
                } else {
                    crate::knob!("inner")
                });
                !stop && !same && search.rate(&plan.end, &memory, bound, None) <= bound
            });
        if !stop && !same && !weak {
            search.floor = incumbent
                .filter(|_| play && crate::knob!("refute") == 1)
                .map(|top| top.saturating_sub(crate::knob!("weak")));
            let found = known_answers(&plans, &plan.end)
                .unwrap_or_else(|| search.answers(&plan.end, &memory));
            search.floor = None;
            more = remember(&found, &mut memory);
            if more {
                search.path.clear();
            }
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
        if (!more || blind) && !exhausted && !mending {
            match first {
                Some(first) => banned.push(first),
                // Scratch (study 4505): the climbs once more, with another share of the
                // formula, before the forced ones.
                None if play && !second && crate::knob!("round") != 100 => {
                    second = true;
                    banned.clear();
                }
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
    let late = || limit.hard.is_some_and(passed);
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
        search.floor = None;
        let found = known_answers(&plans, &plans[index].end)
            .unwrap_or_else(|| search.answers(&plans[index].end, &memory));
        plans[index].own = Some(found);
        thought.checks += 1;
        scores[index] = Some(search.final_score(&plans[index], &memory));
        best = pick(&scores);
    }
    // E152: a near tie is broken by the mean of the plans' worst replies.
    if let Some((top, index)) = best {
        if !late() && crate::knob!("tie") == 1 {
            if let Some(other) = search.near_tie(&plans, &scores, &memory, (top, index), NEAR_TIE) {
                best = Some((scores[other].unwrap_or(i64::MIN), other));
            }
        }
    }
    if let Some(next) = next {
        let today = best.map(|(_, index)| index);
        let chosen = search.play_on(
            &mut plans,
            &mut scores,
            today,
            limit,
            next,
            (state, &memory),
        );
        if let Some(index) = chosen {
            best = Some((scores[index].unwrap_or(i64::MIN), index));
        }
    }
    #[cfg(feature = "analysis")]
    judge::observe(&search, state, &memory, best.map(|b| &plans[b.1]), play);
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
    if !play && crate::knob!("heard") == 1 {
        TOLD.with(|told| told.borrow_mut()[1][me] = std::mem::take(&mut search.hints));
    }
    thought
}

#[cfg(test)]
mod tests;

/// Scratch (study 4513): takes out of `actions`, from turn 7 on, the level-1 trainings on
/// free land two steps or more from the opponent's active land, and with `towers` the towers
/// three steps or more from it: a fifth and a twentieth of the tries, seldom chosen.
fn drop_spare(state: &State, actions: &mut Vec<Action>, towers: bool) {
    if state.game_turn() <= LATER_AFTER {
        return;
    }
    let me = state.to_act();
    let theirs = state.active(1 - me);
    let near = theirs | theirs.neighbours();
    let next = near | near.neighbours();
    let owned = state.owned(0) | state.owned(1);
    let cell = |x: u8, y: u8| usize::from(y) * SIZE + usize::from(x);
    actions.retain(|action| match *action.commands() {
        [Command::Train { level: 1, x, y }] => near.test(cell(x, y)) || owned.test(cell(x, y)),
        [Command::BuildTower { x, y }] => !towers || next.test(cell(x, y)),
        _ => true,
    });
}
