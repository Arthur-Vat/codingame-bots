//! Scratch (E223): settings drawn at random in the games of the mode `factors`.

use std::cell::Cell;
use std::io::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Mutex};
use std::time::{Duration, Instant};

use cg_core::rng::Rng;
use ice_and_fire_engine::{Command, League, Outcome, State};
use ice_and_fire_referee as referee;

use super::{net, think, Limit};
use crate::knob;

/// Every setting: its name, the bot's value, then the others tried.
pub const ALL: [(&str, &[i64]); 56] = [
    ("time", &[100]),
    ("time_1", &[100, 10]),
    ("time_2", &[100, 400]),
    ("time_7", &[100, 140]),
    ("time_15", &[100, 140]),
    ("on_time", &[25]),
    ("on_plans", &[3]),
    ("on_games", &[1]),
    ("on_turns", &[1]),
    ("on_prior", &[75]),
    ("on_mean", &[30]),
    ("on_first", &[100]),
    ("on_memory", &[0]),
    ("on_drop", &[1000]),
    ("on_stay", &[0]),
    ("on_only", &[0]),
    ("in_soft", &[60]),
    ("in_reply_evals", &[300]),
    ("in_reply_climbs", &[2]),
    ("in_reply_cuts", &[3]),
    ("in_memory", &[20]),
    ("in_skip_weak", &[30]),
    ("in_mend", &[2]),
    ("in_root_cuts", &[8]),
    ("in_sure", &[20]),
    ("skip_weak", &[30]),
    ("reply_evals", &[300]),
    ("reply_climbs", &[2]),
    ("mend", &[2]),
    ("memory", &[20]),
    ("root_cuts", &[8]),
    ("hand_late", &[40]),
    ("sure", &[20]),
    ("hand_early", &[80]),
    ("climbs", &[56]),
    ("reply_cuts", &[3]),
    ("near_tie", &[7]),
    ("candidates", &[6]),
    ("more_leaves", &[6]),
    ("extend", &[3]),
    ("line", &[4]),
    ("line_until", &[2]),
    ("climb_share", &[75]),
    ("soft", &[70]),
    ("prey", &[25]),
    ("later_after", &[6]),
    ("min_think", &[1000]),
    ("material", &[100]),
    ("pressure", &[100]),
    ("stuck", &[100]),
    ("strong", &[100]),
    ("threats", &[100]),
    ("wall", &[100]),
    ("goal", &[100]),
    ("l3_front", &[100]),
    ("inner_cuts", &[4]),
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
    static KNOBS: Cell<[i64; ALL.len()]> = const { Cell::new(defaults()) };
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
    ($name:literal, $inner:literal) => {
        if $crate::search::INNER.with(std::cell::Cell::get) {
            $crate::knob!($inner)
        } else {
            $crate::knob!($name)
        }
    };
    ($name:literal) => {
        $crate::search::knobs::get(const { $crate::search::knobs::place($name) })
    };
}

/// What a side answers: its commands, its score and its time.
type Answer = (Vec<Command>, Option<i64>, f64);

/// Plays the turns it is sent, with these settings.
fn side(knobs: [i64; ALL.len()], turns: &mpsc::Receiver<State>, answers: &mpsc::Sender<Answer>) {
    KNOBS.with(|cell| cell.set(knobs));
    net::load();
    let scale = cg_core::time::time_scale();
    while let Ok(state) = turns.recv() {
        let now = Instant::now();
        let ms = if state.game_turn() == 1 { 800.0 } else { 45.0 };
        let share = match state.game_turn() {
            1 => knob!("time_1"),
            2..=6 => knob!("time_2"),
            7..=14 => knob!("time_7"),
            _ => knob!("time_15"),
        };
        let budget = Duration::from_secs_f64(ms / 1000.0 * scale * share as f64 / 100.0);
        let limit = Limit {
            soft: Some(now + budget.mul_f64(knob!("soft") as f64 / 100.0)),
            hard: Some(now + budget),
            max_evals: u64::MAX,
        };
        let thought = think(&state, limit);
        let time = now.elapsed().as_secs_f64();
        if answers
            .send((thought.commands, thought.score, time))
            .is_err()
        {
            return;
        }
    }
}

/// Plays a game; its line: the number, red's result, the last turn, both
/// sides' microseconds a turn, both sides' levels, a letter each.
fn game(number: u64, seed: u64, defaults_only: bool) -> String {
    let mut rng = Rng::new(seed.wrapping_shl(32) | number);
    let map = referee::map::generate(rng.next_u64(), referee::League::Bronze);
    let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
    let mut levels = [String::new(), String::new()];
    let knobs = [0, 1].map(|side: usize| {
        let mut knobs = defaults();
        for (value, (_, tried)) in knobs.iter_mut().zip(ALL) {
            // The bot's own value half the time.
            let at = if tried.len() == 1 || defaults_only || rng.below(2) == 0 {
                0
            } else {
                1 + rng.below(tried.len() as u64 - 1) as usize
            };
            *value = tried[at];
            levels[side].push((b'a' + at as u8) as char);
        }
        knobs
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
