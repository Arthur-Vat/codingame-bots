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
pub const ALL: [(&str, &[i64]); 17] = [
    // The time of a turn, %.
    ("time", &[100, 112]),
    // How far a guess is trusted from the learned gap, % of E225's margin: in the
    // turn's search, in the short games.
    ("m_gap", &[40, 25, 60, 80]),
    ("s_gap", &[40, 15, 25, 60]),
    // The same in the searches of the opponent's replies, % of the above.
    ("o_gap", &[100, 60, 150]),
    // How fast the gap is learned, %, and whether it is kept from turn to turn.
    ("rate", &[50, 25]),
    ("keep", &[0, 1]),
    // The short games' share of the turn, points of %, more when the replies hurt the
    // best plan more than usual (less otherwise); when a side is well ahead; when
    // there is much to do.
    ("t_hurt", &[0, 7, -7]),
    ("t_score", &[0, 7, -7]),
    ("t_size", &[0, 7, -7]),
    // The climbs end once the best plan has not risen for so much of their time, %;
    // they go on for 8% of the turn when it rose near their end.
    ("stall", &[0, 30, 45]),
    ("extend", &[0, 1]),
    // One climb of the opponent's, for 2, against a plan so far below the best.
    ("r_down", &[0, 1, 6]),
    // The plans compared: none so far below the best; up to 8 when so close to it.
    ("c_cut", &[0, 15, 40]),
    ("c_wide", &[0, 4, 10]),
    // What a search of the opponent's gets in the short games, % of one of ours; more
    // when the replies hurt more than usual, or less.
    ("g_side", &[100, 135, 74]),
    ("g_hurt", &[0, 1, -1]),
    // What a threat on the HQ of the side to act takes from it, points: 0 for half a win.
    ("threat", &[0, 1, 30, 60, 100]),
];

/// The middle values of what the replies take from the best plan, of a score
/// whatever its sign, and of the actions of a turn.
pub const MIDDLES: [f64; 3] = [85.0, 100.0, 41.0];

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

/// The first setting in the turn's own search, the second in the short games.
#[macro_export]
macro_rules! two {
    ($turn:literal, $short:literal) => {
        if $crate::search::knobs::INNER.get() {
            $crate::knob!($short)
        } else {
            $crate::knob!($turn)
        }
    };
}

thread_local! {
    /// Whether the short games are being played.
    pub static INNER: Cell<bool> = const { Cell::new(false) };
    /// Whether the replies hurt this turn's best plan more than usual.
    pub static HURT: Cell<bool> = const { Cell::new(false) };
    /// Whether the replies to a plan are being searched.
    pub static OPPONENT: Cell<bool> = const { Cell::new(false) };
}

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
    let knobs = [0, 1].map(|side: usize| {
        [(); PHASES].map(|()| {
            let mut knobs = defaults();
            for (value, (name, tried)) in knobs.iter_mut().zip(ALL) {
                // The bot's own value half the time.
                let at = if tried.len() == 1 || defaults_only || !only(name) || rng.below(2) == 0 {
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
