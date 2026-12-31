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
pub const ALL: [(&str, &[i64]); 83] = [
    // A search of the short games starts from the best there of the answers known.
    ("from", &[1]),
    // So does a turn, of our plans in the last turn's short games.
    ("root", &[0]),
    // The second best is climbed on too.
    ("second", &[0]),
    // The replies that these plans were made against are all known to it.
    ("union", &[0]),
    // In the short games' searches: one climb in so many mends the best plan, and which
    // climb is a beam, from 1.
    ("s_mend", &[2, 3, 1]),
    ("s_beam", &[0]),
    // The gains of the actions kept from one search of the short games to the next: ours;
    // those of the replies to our plans, within a search, then from one to the next too.
    ("warm", &[0]),
    ("theirs", &[0]),
    ("time", &[100]),
    ("played", &[5, 3, 8]),
    // The most plans compared when the time left gives each of their searches 2.2 ms.
    ("early", &[0]),
    // The most plans played on once the opponent has answered.
    ("keep", &[99]),
    ("rounds", &[2, 1, 3]),
    ("share", &[32, 22, 45]),
    // How far the small network is trusted, % of `UNSURE`: in the short games, elsewhere.
    ("s_sure", &[100, 65, 150]),
    ("m_sure", &[100, 65, 150]),
    // The correction within the short games, and what it counts everywhere, % of `CORRECTS`.
    ("s_near", &[1]),
    ("corrects", &[100]),
    // The formula after turn 8 without the killable movers, the stuck units, or both and the walls.
    // 4: these three left out in every turn.
    ("parts", &[4]),
    // Replies remembered within the short games.
    ("s_memory", &[20]),
    // What the first search of a side gets of a round's time, % of an even share: the
    // opponent's, ours.
    ("first", &[150, 100, 220]),
    ("first_ours", &[100, 60, 160]),
    // How far below the best a plan is played no further, points of win chance.
    ("race", &[6, 3, 12]),
    // The networks and the correction.
    ("wide", &[0]),
    ("small", &[0]),
    ("near", &[0]),
    // What the large network counts, %.
    ("beside", &[200, 120, 320]),
    // The formula, %, up to turn 8 and after; the credit for removed units.
    ("hand_a", &[80]),
    ("hand_b", &[25]),
    ("prey", &[25, 8, 45]),
    // E227, seed 4457: the search's own constants again, of the turn's search (`m_`) and of
    // those of the short games (`s_`).
    ("m_skip", &[15, 7, 30]),
    ("s_skip", &[15, 7, 40]),
    ("m_rcuts", &[2, 1, 4]),
    ("s_rcuts", &[2, 1, 4]),
    ("m_rclimbs", &[2, 1, 3]),
    ("s_rclimbs", &[2, 1, 3]),
    ("m_rmacro", &[8]),
    ("s_rmacro", &[8]),
    ("m_root", &[14, 8, 20]),
    ("s_root", &[14]),
    ("m_macro", &[4]),
    ("s_macro", &[4]),
    ("m_far", &[30, 15, 60]),
    ("s_far", &[30, 15, 60]),
    ("m_width", &[2, 3]),
    ("s_width", &[2]),
    ("m_tie", &[12, 4, 24]),
    ("s_tie", &[12]),
    ("hope_t", &[-40]),
    ("hope_o", &[-4611686018427387904]),
    ("later", &[6]),
    ("deeper", &[3, 1, 7]),
    ("attack", &[8, 5, 14]),
    ("steps", &[3]),
    ("beam_at", &[2]),
    ("m_mend", &[2, 3, 1]),
    ("climbs", &[75, 60, 88]),
    ("mend_share", &[10, 4, 20]),
    // E227, seed 4459: each term of the formula, % of what it counts, up to turn 8 and after.
    ("e_gold", &[100]),
    ("e_income", &[100]),
    ("e_cells", &[100]),
    ("e_units", &[100]),
    ("e_press", &[100]),
    ("e_strong", &[100]),
    ("e_threat", &[100]),
    ("e_goal", &[100]),
    ("l_gold", &[100]),
    ("l_income", &[100]),
    ("l_cells", &[100]),
    ("l_units", &[100]),
    ("l_press", &[100]),
    ("l_strong", &[100]),
    ("l_threat", &[100]),
    ("l_goal", &[100]),
    ("l_three", &[100]),
    // More climbs of the opponent's against a plan that is the best so far.
    ("m_third", &[0]),
    ("s_third", &[0]),
    // The mends of an attack made by beams.
    ("raid", &[0]),
    // E227, seed 4461: the short games' own networks and correction, 0 the turn's.
    ("i_wide", &[0]),
    ("i_small", &[0]),
    ("i_near", &[0]),
    // The formula's terms as fitted, or without those of no use.
    ("early_form", &[0]),
    ("late_form", &[0]),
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
}

/// The phases of a game, each with settings of its own: up to turn 6, 12, and after.
const PHASES: usize = 3;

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
        let phase = match state.game_turn() {
            0..=6 => 0,
            7..=12 => 1,
            _ => 2,
        };
        KNOBS.with(|cell| cell.set(knobs[phase]));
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
        [(); PHASES].map(|()| {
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
