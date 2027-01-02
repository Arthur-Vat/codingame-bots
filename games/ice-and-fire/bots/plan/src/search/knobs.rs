//! Scratch (E223): settings drawn at random in the games of the mode `factors`.

use std::cell::Cell;
use std::io::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Mutex};
use std::time::{Duration, Instant};

use cg_core::rng::Rng;
use ice_and_fire_engine::{Command, League, Outcome, State};
use ice_and_fire_referee as referee;

use super::{think_from, Limit, Next};
use crate::knob;
use crate::net;

/// Every setting: its name, the bot's value, then the others tried.
pub const ALL: [(&str, &[i64]); 94] = [
    // The time of a turn, %.
    ("time", &[100]),
    // The settings of studies 4492 to 4495 that are not asked again.
    ("after", &[0]),
    ("own", &[75]),
    ("fix", &[100]),
    ("pick", &[1]),
    ("far", &[40]),
    ("front", &[0]),
    ("zone", &[0]),
    ("style", &[100]),
    ("race", &[0]),
    ("climb", &[100]),
    ("some", &[0]),
    ("choice", &[33]),
    ("kind", &[0]),
    ("inside", &[2]),
    ("bare", &[0]),
    ("tempo", &[0]),
    ("dread", &[0]),
    ("theirs", &[100]),
    ("attack", &[100]),
    ("bar", &[0]),
    // The climbs in 8 that go back to a middle step of the best plan, keep what comes
    // before it and climb on without it.
    ("fork", &[0]),
    // Whether the last first action banned, and the command that a fork leaves, are
    // barred from every step of the climb and not from its first alone.
    ("exile", &[0]),
    ("forbid", &[1]),
    // In the last choice: the weight, %, of the mean over the replies known, hundredths
    // of win chance for the plan that the search put first, and the networks' own
    // opinion stretched, %.
    ("mean", &[0]),
    ("first", &[0]),
    ("slope", &[100]),
    // The share of the value before any reply in the mends and in the beam: that of the
    // climbs (-1), or its own.
    ("repair", &[40, 50]),
    // The share of the turn for the short games, %.
    ("play", &[32]),
    // The most that a reply is thought to help a plan, in points: one that stays too low
    // even so is not tried against the replies. -1: all are.
    ("gate", &[40]),
    // The points behind the best plan from which a plan's replies are not searched.
    ("weak", &[15]),
    // Climbs that disregard the replies until nothing gains, then go on with them: none,
    // every other, all.
    ("stage", &[0]),
    // The share's rest that the gold left adds to it, %.
    ("fade", &[0]),
    // How far from the share every other climb is above, the rest below.
    ("vary", &[0]),
    // Whether each climb goes on with the share of the mends.
    ("polish", &[0]),
    // Whether climbs that disregard the replies start over when a reply is found.
    ("again", &[0]),
    // Mends: every other climb, two in three, one in three.
    ("often", &[0]),
    // How many of the best plans are mended, each once the better ones are.
    ("runners", &[1]),
    // Once the climbs are out of first actions: those that gain nothing are forced (0),
    // after the mends (1), or never (2).
    ("dull", &[0]),
    // The width of the beams.
    ("width", &[2]),
    // The cuts offered at the first step, and at the later ones.
    ("root", &[14]),
    ("later", &[4]),
    // The opponent's climbs against a plan.
    ("replies", &[2]),
    // One climb in so many attacks the best plan.
    ("every", &[8]),
    // Whether the third climb is a beam.
    ("beam", &[1]),
    // The formula's share in a second round of climbs before the forced ones, %: none at
    // 100.
    ("round", &[100]),
    // The climb from which plans are mended.
    ("late", &[2]),
    // Once the climbs are out of first actions, every other climb mends the best plan
    // without the replies (1), or goes on from a middle step of it (2).
    ("near", &[0]),
    // Whether the climbs without the replies are offered towers where the replies enter.
    ("block", &[1]),
    // The mends take out first the command that is missed least (1), or most (2), and not
    // the first of the plan.
    ("least", &[0]),
    // The mends of a new best plan go on from the place reached in the last.
    ("resume", &[0]),
    // No second climb of the opponent against a plan already out of the running.
    ("refute", &[0]),
    // In the short games' searches, how far behind a plan is left without its own replies.
    ("inner", &[15]),
    // How far the weights of the gains vary from one climb to the next, in percent.
    ("noise", &[0]),
    // Once no first action is left, one climb in four is such a climb, all actions allowed.
    ("endless", &[0]),
    // The opponent's share of the short games' time for ours, in percent.
    ("longer", &[135]),
    // The first search of a round for the others, in percent.
    ("opens", &[150]),
    // How far behind a plan leaves the short games, in hundredths of a win.
    ("behind", &[6]),
    // The share of a short games' search after which no climb begins, in percent.
    ("soft", &[60, 50]),
    // Whether the old tie break chooses among close plans.
    ("tie", &[0]),
    // 1: this side plays the older search, whose climbs count the replies. One side, in
    // half of the games.
    ("rival", &[0, 1]),
    // The formula of our climbs (1: none), and of everything (2: none).
    ("hand", &[0]),
    // How far above the worst reply one must be to be left out when the action is far from it.
    ("away", &[30]),
    // The credit for the enemy units removed, in percent of their cost.
    ("prey", &[25]),
    // Whether the moves inside our land and the like are tried last in a climb after turn 6.
    ("after6", &[1]),
    // The cuts of the opponent among its replies to a plan.
    ("cuts", &[2]),
    // How many points a reply must take from the best plan for it to be attacked no further.
    ("deeper", &[3]),
    // Whether our climbs leave out the actions that lost 40 points.
    ("less", &[0]),
    // The replies kept in the memory.
    ("cap", &[20]),
    // The steps of an attack on the best plan.
    ("steps", &[3]),
    // The opponent's whole search against the best plan, once out of ideas.
    ("probe", &[1]),
    // The points that the short games' answers must take from the best plan for it to be mended.
    ("hurt", &[1]),
    // Whether the opponent's climbs know what each action gained against earlier plans.
    ("told", &[0]),
    // The same for the whole searches of the short games.
    ("heard", &[0]),
    // The last check of a climb once through, taking what gains: ours (1), theirs (2), both (3).
    ("sweep", &[0]),
    // Whether a climb goes on after it.
    ("again2", &[0]),
    // The loss, in points, from which the opponent's last checks leave an action out.
    ("drop", &[40]),
    // From turn 7 on, no training on free land far from the opponent's: in its climbs (1), in
    // all (2), nor towers still farther (3).
    ("spare", &[0]),
    // How many points more than last time an action may gain, before a step is settled without
    // trying it again: in our climbs, in the opponent's.
    ("slack", &[0]),
    ("slack2", &[0]),
    // The partial plans kept at each step of a climb, whose ends are all plans.
    ("wide", &[0]),
    // The formula in the score up to turn 8, then after, in percent.
    ("handa", &[80]),
    ("handb", &[25]),
    // The large network's weight for the small one's, in percent.
    ("beside", &[200]),
    // The correction for what it is, in percent.
    ("corr", &[125]),
    // The share of the short games' time left that mending the best plan takes, in percent.
    ("mendshare", &[10]),
    // The best plan with two actions more that gain only together: without the replies (1),
    // with them (2).
    ("pairs", &[2, 0]),
    // Of the actions that lose least, how many are tried with another after them, and the
    // most they may lose.
    ("firsts", &[12, 6, 24]),
    ("loss", &[60, 30]),
    // Whether an attack ends with the worst reply given two actions more.
    ("duel", &[0, 1]),
    // Whether, once every command of the best plan was taken out, each is exchanged for two.
    ("swap", &[0, 1]),
    // Whether the second best plan is given two actions more too.
    ("next", &[0, 1]),
    // The plans that the short games compare.
    ("played", &[5]),
    // The most tries of each of the opponent's climbs against a plan.
    ("effort", &[300]),
];

const fn defaults() -> [i64; ALL.len()] {
    let mut values = [0; ALL.len()];
    let mut at = 0;
    while at < values.len() {
        values[at] = ALL[at].1[0];
        at += 1;
    }
    values
}

thread_local! {
    static KNOBS: Cell<[i64; ALL.len()]> = Cell::new({
        let mut values = defaults();
        for part in std::env::var("KNOBS").unwrap_or_default().split(',') {
            if let Some((name, value)) = part.split_once('=') {
                let at = ALL.iter().position(|(known, _)| *known == name).expect(name);
                values[at] = value.parse().expect(name);
            }
        }
        values
    });
}

const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut at = 0;
    while at < a.len() {
        if a[at] != b[at] {
            return false;
        }
        at += 1;
    }
    true
}

/// The place of the setting `name`.
pub const fn place(name: &str) -> usize {
    let mut at = 0;
    while at < ALL.len() {
        if same(ALL[at].0, name) {
            return at;
        }
        at += 1;
    }
    panic!("no such setting")
}

#[inline(always)]
pub fn get(at: usize) -> i64 {
    KNOBS.with(|knobs| {
        // Only the one asked for is read.
        let knobs: &Cell<[i64]> = knobs;
        knobs.as_slice_of_cells()[at].get()
    })
}

/// The setting `name` of this thread.
#[macro_export]
macro_rules! knob {
    ($name:literal) => {
        $crate::search::knobs::get(const { $crate::search::knobs::place($name) })
    };
}

/// The older search: its climbs count the replies, and start over when one is found.
const RIVAL: [(&str, i64); 12] = [
    ("pairs", 0),
    ("bare", 50),
    ("corr", 100),
    ("inside", 0),
    ("rival", 1),
    ("climb", 0),
    ("repair", 0),
    ("choice", 0),
    ("gate", -1),
    ("again", 1),
    ("block", 1),
    ("tie", 1),
];

/// The phases of a game, each with settings of its own: up to turn 6, 12, and after.
const PHASES: usize = 1;

/// What a side answers: its commands, its score and its time.
type Answer = (Vec<Command>, Option<i64>, f64);

/// Plays the turns it is sent, with these settings.
fn side(
    knobs: [[i64; ALL.len()]; PHASES],
    turns: &mpsc::Receiver<State>,
    answers: &mpsc::Sender<Answer>,
) {
    KNOBS.with(|cell| cell.set(knobs[0]));
    net::load();
    let scale = cg_core::time::time_scale();
    let mut next = Next::new();
    while let Ok(state) = turns.recv() {
        let phase = 0;
        KNOBS.with(|cell| cell.set(knobs[phase]));
        let now = Instant::now();
        let ms = if state.game_turn() == 1 { 800.0 } else { 56.0 };
        let share = knob!("time");
        let budget = Duration::from_secs_f64(ms / 1000.0 * scale * share as f64 / 100.0);
        let limit = Limit {
            soft: Some(now + budget.mul_f64(crate::search::SOFT_SHARE)),
            hard: Some(now + budget),
            max_evals: u64::MAX,
        };
        let thought = think_from(&state, limit, &mut next);
        let time = now.elapsed().as_secs_f64();
        if answers
            .send((thought.commands, thought.score, time))
            .is_err()
        {
            return;
        }
    }
}

/// Whether the setting `name` is drawn: all are, or those that `ONLY` names.
fn only(name: &str) -> bool {
    std::env::var("ONLY").map_or(true, |only| only.split(',').any(|known| known == name))
}

/// Plays a game; its line: the number, red's result, the last turn, both
/// sides' microseconds a turn, both sides' levels, a letter each.
fn game(number: u64, seed: u64, defaults_only: bool) -> String {
    let mut rng = Rng::new(seed.wrapping_shl(32) | number);
    let map = referee::map::generate(rng.next_u64(), referee::League::Bronze);
    let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
    let mut levels = [String::new(), String::new()];
    // The side that plays the older search, if any.
    let rival = Some(rng.below(4) as usize).filter(|&side| side < 2 && !defaults_only);
    let knobs = [0, 1].map(|side: usize| {
        [(); PHASES].map(|()| {
            let mut knobs = defaults();
            if rival == Some(side) {
                for (name, value) in RIVAL {
                    let at = ALL
                        .iter()
                        .position(|(known, _)| *known == name)
                        .expect(name);
                    knobs[at] = value;
                }
                levels[side] = (ALL.iter())
                    .map(|(name, _)| if *name == "rival" { 'b' } else { 'a' })
                    .collect();
                return knobs;
            }
            for (value, (name, tried)) in knobs.iter_mut().zip(ALL) {
                // The bot's own value half the time.
                let at = if tried.len() == 1
                    || name == "rival"
                    || defaults_only
                    || !only(name)
                    || rng.below(2) == 0
                {
                    0
                } else {
                    1 + rng.below(tried.len() as u64 - 1) as usize
                };
                *value = tried[at];
                levels[side].push((b'a' + at as u8) as char);
            }
            knobs
        })
    });
    let mut times = [(0.0, 0u32); 2];
    let winner = std::thread::scope(|scope| {
        let sides = knobs.map(|knobs| {
            let (turns, their_turns) = mpsc::channel();
            let (their_answers, answers) = mpsc::channel();
            std::thread::Builder::new()
                .stack_size(16 << 20)
                .spawn_scoped(scope, move || side(knobs, &their_turns, &their_answers))
                .expect("thread");
            (turns, answers)
        });
        let mut sure = 0i32;
        loop {
            match state.outcome() {
                Some(Outcome::Win(winner)) => break Some(winner),
                Some(Outcome::Draw) => break None,
                None => {}
            }
            let me = state.to_act();
            sides[me].0.send(state.clone()).expect("side");
            let (commands, score, time) = sides[me].1.recv().expect("side");
            if state.game_turn() > 1 {
                times[me].0 += time;
                times[me].1 += 1;
            }
            // Over once three searches in a row are worth 450 points to one side.
            if let Some(score) = score {
                let red = if me == 0 { score } else { -score };
                sure = if red >= 450 {
                    sure.max(0) + 1
                } else if red <= -450 {
                    sure.min(0) - 1
                } else {
                    0
                };
                if sure.abs() >= 3 {
                    break Some(usize::from(sure < 0));
                }
            }
            state.play_turn(&commands);
        }
    });
    let red = winner.map_or(0, |winner| if winner == 0 { 1 } else { -1 });
    let [ours, theirs] = times.map(|(time, turns)| (1e6 * time / f64::from(turns.max(1))) as u64);
    let turn = state.game_turn();
    format!(
        "{number},{red},{turn},{ours},{theirs},{},{}\n",
        levels[0], levels[1]
    )
}

/// `factors --out FILE --seed N --minutes M [--threads T] [--plain 1]`.
pub fn run(args: &[String]) -> Result<String, String> {
    let of = |name: &str| {
        let at = args.iter().position(|arg| arg == name)?;
        args.get(at + 1).cloned()
    };
    let number = |name: &str| {
        of(name)
            .map(|text| text.parse::<f64>().map_err(|_| format!("bad {name}")))
            .transpose()
    };
    let path = of("--out").ok_or("factors needs --out FILE")?;
    let seed = number("--seed")?.ok_or("factors needs --seed N")? as u64;
    let minutes = number("--minutes")?.ok_or("factors needs --minutes M")?;
    let threads = number("--threads")?.unwrap_or(4.0) as usize;
    let plain = of("--plain").is_some();
    let end = Instant::now() + Duration::from_secs_f64(minutes * 60.0);
    let file = Mutex::new(std::fs::File::create(&path).map_err(|err| format!("{path}: {err}"))?);
    let games = AtomicU64::new(0);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while Instant::now() < end {
                    let line = game(games.fetch_add(1, Ordering::Relaxed), seed, plain);
                    file.lock()
                        .expect("lock")
                        .write_all(line.as_bytes())
                        .expect("write");
                }
            });
        }
    });
    Ok(format!("{} games\n", games.into_inner()))
}
