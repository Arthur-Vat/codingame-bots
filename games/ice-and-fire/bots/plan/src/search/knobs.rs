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
pub const ALL: [(&str, &[i64]); 79] = [
    ("played", &[3]),
    ("time", &[100]),
    ("near", &[4]),
    ("unsure", &[26]),
    ("play_min", &[0]),
    ("play_temp", &[80]),
    ("play_apart", &[0]),
    ("stuck_from", &[7]),
    ("p_share", &[5]),
    ("p_first", &[0]),
    ("p_late", &[0]),
    ("order", &[0]),
    ("wider", &[30]),
    ("long", &[0]),
    ("long_off", &[0]),
    ("p_extra", &[0]),
    ("step", &[0]),
    ("c4", &[67]),
    ("c6", &[67]),
    ("c8", &[40]),
    ("c10", &[40]),
    ("c12", &[40]),
    ("c16", &[60]),
    ("c99", &[60]),
    ("h4", &[80]),
    ("h6", &[80]),
    ("h8", &[80]),
    ("h10", &[25]),
    ("h12", &[25]),
    ("h16", &[25]),
    ("h99", &[25]),
    ("w6", &[200]),
    ("p6", &[25]),
    ("w12", &[200]),
    ("p12", &[25]),
    ("w99", &[200]),
    ("p99", &[25]),
    ("q6", &[67]),
    ("q12", &[45]),
    ("q99", &[60]),
    ("q_hand", &[0]),
    ("stage", &[0]),
    ("more", &[0]),
    ("inner", &[60]),
    ("rounds", &[2]),
    ("clip", &[0]),
    ("cross", &[2]),
    ("share", &[32]),
    ("s_far", &[30]),
    ("s_climbs", &[2]),
    ("s_rcuts", &[2]),
    ("s_macro", &[8]),
    ("s_root", &[14]),
    ("s_weak", &[15]),
    ("xside", &[0]),
    ("pass", &[1]),
    ("keep", &[0]),
    ("swap", &[0]),
    ("down", &[0]),
    ("fix", &[10]),
    ("fix_least", &[1]),
    ("fix_beam", &[0]),
    ("w_own", &[75]),
    ("w_theirs", &[70]),
    ("w_ours", &[30]),
    ("split", &[50]),
    ("race", &[0]),
    ("ours", &[3]),
    ("again", &[3]),
    ("xmore", &[0]),
    ("xown", &[0]),
    ("m_far", &[30, 20, 45]),
    ("m_weak", &[15, 8, 25]),
    ("m_attack", &[8, 5, 16]),
    ("m_mend", &[2, 3]),
    ("m_width", &[2, 3]),
    ("m_hopeless", &[40, 20]),
    ("m_tie", &[12, 6, 20]),
    ("m_memory", &[20, 14]),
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

/// The setting of these names that holds at `turn`: up to 4, 6, 8, 10, 12, 16
/// and after; or, of three, up to 6, 12 and after.
#[macro_export]
macro_rules! by_turn {
    ($turn:expr, $a:literal, $b:literal, $c:literal) => {
        match $turn {
            0..=6 => $crate::knob!($a),
            7..=12 => $crate::knob!($b),
            _ => $crate::knob!($c),
        }
    };
    ($turn:expr, $a:literal, $b:literal, $c:literal, $d:literal, $e:literal, $f:literal, $g:literal) => {
        match $turn {
            0..=4 => $crate::knob!($a),
            5..=6 => $crate::knob!($b),
            7..=8 => $crate::knob!($c),
            9..=10 => $crate::knob!($d),
            11..=12 => $crate::knob!($e),
            13..=16 => $crate::knob!($f),
            _ => $crate::knob!($g),
        }
    };
}

/// The setting `name` of this thread.
#[macro_export]
macro_rules! knob {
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
    let mut next = Next::new();
    while let Ok(state) = turns.recv() {
        let now = Instant::now();
        let ms = if state.game_turn() == 1 { 800.0 } else { 45.0 };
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
