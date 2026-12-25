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
pub const ALL: [(&str, &[i64]); 32] = [
    ("time", &[100, 140]),
    ("hand_early", &[80, 50, 120]),
    ("hand_late", &[40, 25, 60]),
    ("sure", &[20, 14, 28]),
    ("memory", &[20, 14, 9]),
    ("climbs", &[56, 40, 90]),
    ("mend", &[2, 3, 1000]),
    ("skip_weak", &[30, 12, 60]),
    ("reply_evals", &[300, 150, 600]),
    ("reply_climbs", &[2, 1, 3]),
    ("reply_cuts", &[3, 1, 6]),
    ("near_tie", &[7, 3, 13]),
    ("candidates", &[6, 4, 9]),
    ("more_leaves", &[6, 3, 12]),
    ("extend", &[3, 0, 6]),
    ("line", &[4, 2, 6]),
    ("line_until", &[2, 0, 4]),
    ("climb_share", &[75, 50, 95]),
    ("soft", &[70, 55, 85]),
    ("prey", &[25, 0, 50]),
    ("later_after", &[6, 3, 100]),
    ("min_think", &[1000, 600, 2000]),
    ("material", &[100, 50, 200]),
    ("pressure", &[100, 0, 200]),
    ("stuck", &[100, 0, 200]),
    ("strong", &[100, 0, 200]),
    ("threats", &[100, 50, 200]),
    ("wall", &[100, 0, 200]),
    ("goal", &[100, 0, 200]),
    ("l3_front", &[100, 0, 200]),
    ("root_cuts", &[8, 4, 14]),
    ("inner_cuts", &[4, 2, 7]),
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
        let budget = Duration::from_secs_f64(ms / 1000.0 * scale * knob!("time") as f64 / 100.0);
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
            let at = if defaults_only || rng.below(2) == 0 {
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

/// The ways to spend a turn that `shares` compares: a name and the settings
/// changed. The second changes nothing that matters, to show what chance does.
const WAYS: [(&str, &[(&str, i64)]); 6] = [
    ("today", &[]),
    ("placebo", &[("stuck", 102)]),
    ("plans", &[("climb_share", 95), ("skip_weak", 12)]),
    ("replies", &[("reply_climbs", 3), ("reply_cuts", 6)]),
    ("ahead", &[("climb_share", 50), ("more_leaves", 12)]),
    ("twice", &[("time", 200)]),
];

fn with(way: usize, again: bool) -> [i64; ALL.len()] {
    let mut knobs = defaults();
    let mut set = |name: &str, value: i64| {
        let at = ALL.iter().position(|(other, _)| *other == name);
        knobs[at.expect("setting")] = value;
    };
    for &(name, value) in WAYS[way].1 {
        set(name, value);
    }
    if again {
        set("wall", 102);
    }
    knobs
}

/// What `state`'s side answers with `knobs` in `ms` milliseconds.
fn ask(state: &State, knobs: [i64; ALL.len()], ms: f64) -> super::Thought {
    KNOBS.with(|cell| cell.set(knobs));
    let now = Instant::now();
    let scale = cg_core::time::time_scale();
    let budget = Duration::from_secs_f64(ms / 1000.0 * scale * knob!("time") as f64 / 100.0);
    let limit = Limit {
        soft: Some(now + budget.mul_f64(knob!("soft") as f64 / 100.0)),
        hard: Some(now + budget),
        max_evals: u64::MAX,
    };
    think(state, limit)
}

/// A game between two bots of today's settings; at half of its turns, every
/// way of [`WAYS`] twice, each plan judged by a search of the opponent's of
/// `judge` ms, one judge for each time.
fn compared(number: u64, seed: u64, judge: f64) -> String {
    let mut rng = Rng::new(seed.wrapping_shl(32) | number);
    let map = referee::map::generate(rng.next_u64(), referee::League::Bronze);
    let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
    let mut out = String::new();
    while state.outcome().is_none() {
        let me = state.to_act();
        let turn = state.game_turn();
        let first = ask(&state, with(0, false), if turn == 1 { 200.0 } else { 45.0 });
        let score = first.score.unwrap_or(0);
        if turn > 1 && score.abs() < 300 && rng.below(2) == 0 {
            let front = |side: usize| {
                (state.active(side) & state.active(1 - side).neighbours()).count()
            };
            let ([m0, m1], [rx, ry]) = net::margins_and_reaches(&state);
            let cut = |side: usize, reach: ice_and_fire_engine::Bits| {
                let active = state.active(side);
                crate::eval::exposed_cut(active, ice_and_fire_engine::HQ[side], reach & active)
            };
            out += &format!(
                "{number},{turn},{me},{score},{},{},{},{},{m0},{m1},{},{},{},{},{}",
                state.gold(me), state.gold(1 - me), front(me), front(1 - me),
                cut(me, ry), cut(1 - me, rx),
                first.climbs, first.plans, first.evals
            );
            for again in [false, true] {
                let mut seen: Vec<(Vec<Command>, f64)> = Vec::new();
                for way in 0..WAYS.len() {
                    let commands = ask(&state, with(way, again), 45.0).commands;
                    let at = seen.iter().position(|(other, _)| *other == commands);
                    let at = at.unwrap_or_else(|| {
                        let mut next = state.clone();
                        next.play_turn(&commands);
                        let value = match next.outcome() {
                            Some(Outcome::Win(winner)) => f64::from(u8::from(winner == me)),
                            Some(Outcome::Draw) => 0.5,
                            None => {
                                let theirs = ask(&next, with(0, again), judge).score.unwrap_or(0);
                                1.0 / (1.0 + (theirs as f64 / 80.0).exp())
                            }
                        };
                        seen.push((commands, value));
                        seen.len() - 1
                    });
                    out += &format!(",{at},{:.4}", seen[at].1);
                }
            }
            out.push('\n');
        }
        if score.abs() >= 450 {
            break;
        }
        state.play_turn(&first.commands);
    }
    out
}

/// `shares --out FILE --seed N --minutes M [--threads T] [--judge MS]`.
/// `choices` has the same options.
pub fn shares(args: &[String], mode: &str) -> Result<String, String> {
    let of = |name: &str, or: f64| -> Result<f64, String> {
        let Some(at) = args.iter().position(|arg| arg == name) else {
            return Ok(or);
        };
        let text = args.get(at + 1).ok_or(format!("{name} needs a value"))?;
        text.parse().map_err(|_| format!("bad {name}"))
    };
    let at = args.iter().position(|arg| arg == "--out").ok_or("shares needs --out FILE")?;
    let path = args.get(at + 1).ok_or("shares needs --out FILE")?;
    let (seed, minutes) = (of("--seed", 1.0)? as u64, of("--minutes", 1.0)?);
    let (threads, judge) = (of("--threads", 4.0)? as usize, of("--judge", 150.0)?);
    let end = Instant::now() + Duration::from_secs_f64(minutes * 60.0);
    let mut head = "game,turn,seat,score,gold,their_gold,front,their_front,margin,their_margin,cut,their_cut,climbs,plans,tries".to_string();
    for again in 0..2 {
        for (name, _) in WAYS {
            head += &format!(",{name}_plan{again},{name}_{again}");
        }
    }
    head.push('\n');
    if mode == "choices" {
        head = COLUMNS.to_string();
    }
    if mode == "judges" {
        head = "game,turn,seat,score".to_string();
        for time in ["quarter", "half", "once", "twice", "four"] {
            head += &format!(",{time}_plan");
            for judge in ["s150", "s600", "g6", "g12", "g200"] {
                head += &format!(",{time}_{judge}");
            }
        }
        head.push('\n');
    }
    let file = Mutex::new(std::fs::File::create(path).map_err(|err| format!("{path}: {err}"))?);
    file.lock().expect("lock").write_all(head.as_bytes()).expect("write");
    let games = AtomicU64::new(0);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            std::thread::Builder::new()
                .stack_size(16 << 20)
                .spawn_scoped(scope, || {
                    net::load();
                    while Instant::now() < end {
                        let number = games.fetch_add(1, Ordering::Relaxed);
                        let lines = match mode {
                            "choices" => chosen(number, seed, judge),
                            "judges" => judges(number, seed),
                            _ => compared(number, seed, judge),
                        };
                        file.lock().expect("lock").write_all(lines.as_bytes()).expect("write");
                    }
                })
                .expect("thread");
        }
    });
    Ok(format!("{} games\n", games.into_inner()))
}

/// What `state` is worth to the side not to act, in win chances, by its
/// opponent's search of `ms` milliseconds.
fn judged(next: &State, me: usize, again: bool, ms: f64) -> f64 {
    match next.outcome() {
        Some(Outcome::Win(winner)) => f64::from(u8::from(winner == me)),
        Some(Outcome::Draw) => 0.5,
        None => {
            let theirs = ask(next, with(0, again), ms).score.unwrap_or(0);
            1.0 / (1.0 + (theirs as f64 / 80.0).exp())
        }
    }
}

/// As [`compared`], but at half of the turns the plans that the search could
/// have played ([`super::Choice`]), a line each, judged twice.
fn chosen(number: u64, seed: u64, judge: f64) -> String {
    let mut rng = Rng::new(seed.wrapping_shl(32) | number);
    let map = referee::map::generate(rng.next_u64(), referee::League::Bronze);
    let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
    let mut out = String::new();
    while state.outcome().is_none() {
        let me = state.to_act();
        let turn = state.game_turn();
        let watched = turn > 1 && rng.below(2) == 0;
        super::WATCH.with(|watch| watch.set(watched));
        let first = ask(&state, with(0, false), if turn == 1 { 200.0 } else { 45.0 });
        super::WATCH.with(|watch| watch.set(false));
        let score = first.score.unwrap_or(0);
        let choices = super::CHOICES.with(|log| std::mem::take(&mut *log.borrow_mut()));
        if watched && score.abs() < 300 && choices.len() > 1 {
            for (rank, choice) in choices.iter().enumerate() {
                let mut next = state.clone();
                next.play_turn(&choice.commands);
                // Two judges: the means of three games of 12 half-turns each,
                // or two searches of `judge` ms.
                let values = [false, true].map(|again| {
                    if judge > 0.0 {
                        return judged(&next, me, again, judge);
                    }
                    let first = if again { 3 } else { 0 };
                    (first..first + 3).map(|i| played_out(&next, me, 12, 6.0, i)).sum::<f64>() / 3.0
                });
                let count = |wanted: fn(&Command) -> bool| {
                    choice.commands.iter().filter(|command| wanted(command)).count()
                };
                let at = |i: usize| {
                    let last = choice.values.last().copied().unwrap_or(choice.passed);
                    choice.values.get(i).copied().unwrap_or(last)
                };
                let mean = choice.values.iter().sum::<i64>() as f64 / choice.values.len().max(1) as f64;
                out += &format!(
                    "{number},{turn},{me},{rank},{},{},{},{},{},{},{},{},{mean:.1},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.4},{:.4}\n",
                    u8::from(choice.today), u8::from(choice.played), choice.age, choice.score,
                    at(0), at(1), at(2), at(4),
                    choice.values.len(), choice.passed, choice.credit, choice.own,
                    choice.deep.map_or(String::new(), |deep| deep.to_string()), choice.leaves,
                    choice.doubt, choice.beside,
                    count(|c| matches!(c, Command::Move { .. })),
                    count(|c| matches!(c, Command::Train { level: 1, .. })),
                    count(|c| matches!(c, Command::Train { level: 2.., .. })),
                    count(|c| matches!(c, Command::BuildTower { .. } | Command::BuildMine { .. })),
                    choice.end.gold(me), choice.end.income(me),
                    values[0], values[1]
                );
            }
        }
        if score.abs() >= 450 {
            break;
        }
        state.play_turn(&first.commands);
    }
    out
}

/// The columns of [`choices`].
const COLUMNS: &str = "game,turn,seat,rank,today,played,age,score,worst,second,third,fifth,mean,replies,passed,credit,own,deep,leaves,doubt,beside,moves,ones,strong,builds,gold,income,judge0,judge1\n";

/// Plays `state` out with searches of `ms` milliseconds, `turns` half-turns at
/// most, both sides alike; then `me`'s win chance by the last search, or the
/// result. `salt` makes each game its own: the settings differ by a hair.
fn played_out(state: &State, me: usize, turns: u32, ms: f64, salt: u64) -> f64 {
    let mut state = state.clone();
    let mut knobs = defaults();
    let wall = ALL.iter().position(|(name, _)| *name == "wall").expect("wall");
    let stuck = ALL.iter().position(|(name, _)| *name == "stuck").expect("stuck");
    knobs[wall] = 90 + 3 * (salt % 7) as i64;
    knobs[stuck] = 90 + 5 * (salt / 7 % 5) as i64;
    for _ in 0..turns {
        if state.outcome().is_some() {
            break;
        }
        let thought = ask(&state, knobs, ms);
        let score = thought.score.unwrap_or(0);
        if score.abs() >= 450 {
            return f64::from(u8::from((score > 0) == (state.to_act() == me)));
        }
        state.play_turn(&thought.commands);
    }
    match state.outcome() {
        Some(Outcome::Win(winner)) => f64::from(u8::from(winner == me)),
        Some(Outcome::Draw) => 0.5,
        None => {
            let score = ask(&state, knobs, ms).score.unwrap_or(0) as f64;
            let score = if state.to_act() == me { score } else { -score };
            1.0 / (1.0 + (-score / 80.0).exp())
        }
    }
}

/// Which judge sees that more time finds better plans? At half of the turns
/// the plans of a quarter, half, once, twice and four times the time, each
/// valued by every judge. The opponent's searches of 150 and 600 ms, games of 6 and of 12
/// half-turns, and whole games.
pub fn judges(number: u64, seed: u64) -> String {
    let mut rng = Rng::new(seed.wrapping_shl(32) | number);
    let map = referee::map::generate(rng.next_u64(), referee::League::Bronze);
    let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
    let mut out = String::new();
    while state.outcome().is_none() {
        let turn = state.game_turn();
        let me = state.to_act();
        let first = ask(&state, with(0, false), if turn == 1 { 200.0 } else { 45.0 });
        let score = first.score.unwrap_or(0);
        if turn > 4 && score.abs() < 300 && rng.below(2) == 0 {
            let mut plans: Vec<Vec<Command>> = [11.0, 22.0].map(|ms| ask(&state, with(0, false), ms).commands).into();
            plans.push(first.commands.clone());
            plans.extend([90.0, 180.0].map(|ms| ask(&state, with(0, false), ms).commands));
            let mut seen: Vec<(Vec<Command>, String)> = Vec::new();
            out += &format!("{number},{turn},{me},{score}");
            for plan in plans {
                let at = seen.iter().position(|(other, _)| *other == plan);
                let at = at.unwrap_or_else(|| {
                    let mut next = state.clone();
                    next.play_turn(&plan);
                    let mean = |games: u64, turns: u32, ms: f64| {
                        (0..games).map(|i| played_out(&next, me, turns, ms, i)).sum::<f64>() / games as f64
                    };
                    let values = [
                        judged(&next, me, false, 150.0),
                        judged(&next, me, false, 600.0),
                        mean(8, 6, 6.0),
                        mean(6, 12, 6.0),
                        mean(6, 200, 6.0),
                    ];
                    let text = values.map(|value| format!("{value:.4}")).join(",");
                    seen.push((plan, text));
                    seen.len() - 1
                });
                out += &format!(",{at},{}", seen[at].1);
            }
            out.push('\n');
        }
        if score.abs() >= 450 {
            break;
        }
        state.play_turn(&first.commands);
    }
    out
}

thread_local! {
    /// Scratch (E224): the plan is chosen by games played on from each: how
    /// many, the tries of a turn in them, their half-turns, the plans. From the
    /// environment, `ROLL=GAMES,TRIES,TURNS,PLANS`.
    pub static ROLL: Cell<Option<(u64, u64, u32, usize)>> = Cell::new(std::env::var("ROLL").ok().and_then(|text| {
        let mut parts = text.split(',').map(|part| part.parse::<u64>().ok());
        Some((parts.next()??, parts.next()??, parts.next()?? as u32, parts.next()?? as usize))
    }));
}

/// The commands of the plan of `choices` whose games end best for the side to act.
pub fn rolled(
    state: &State,
    choices: Vec<super::Choice>,
    (games, tries, turns, plans): (u64, u64, u32, usize),
) -> Option<Vec<Command>> {
    if choices.len() < 2 || choices.iter().any(|choice| choice.score.abs() >= 450) {
        return None;
    }
    let me = state.to_act();
    let mut best: Option<(f64, usize)> = None;
    // The plan the search chose first: it wins the ties.
    let mut order: Vec<usize> = (0..choices.len()).collect();
    order.sort_by_key(|&i| !choices[i].played);
    order.truncate(plans);
    let mut seen: Vec<(State, f64)> = Vec::new();
    for i in order {
        let mut next = state.clone();
        next.play_turn(&choices[i].commands);
        let known = seen.iter().find(|(other, _)| super::eval_words(other, 0) == super::eval_words(&next, 0));
        let value = known.map_or_else(
            || (0..games).map(|game| tried_out(&next, me, turns, tries, game)).sum::<f64>(),
            |(_, value)| *value,
        );
        seen.push((next, value));
        if best.is_none_or(|(top, _)| value > top + 1e-9) {
            best = Some((value, i));
        }
    }
    KNOBS.with(|cell| cell.set(defaults()));
    // As the search plays them: each accepted in order.
    let mut scratch = state.clone();
    let commands = &choices[best?.1].commands;
    Some(commands.iter().copied().filter(|&command| scratch.apply(command)).collect())
}

/// [`played_out`] with `tries` a turn in place of a time.
fn tried_out(state: &State, me: usize, turns: u32, tries: u64, salt: u64) -> f64 {
    let mut state = state.clone();
    let mut knobs = defaults();
    let at = |wanted: &str| ALL.iter().position(|(name, _)| *name == wanted).expect("setting");
    knobs[at("wall")] = 80 + 7 * (salt % 7) as i64;
    knobs[at("stuck")] = 80 + 11 * (salt / 7 % 5) as i64;
    KNOBS.with(|cell| cell.set(knobs));
    let limit = Limit { soft: None, hard: None, max_evals: tries };
    let mut last = 0.0;
    for turn in 0..=turns {
        match state.outcome() {
            Some(Outcome::Win(winner)) => return f64::from(u8::from(winner == me)),
            Some(Outcome::Draw) => return 0.5,
            None => {}
        }
        let thought = think(&state, limit);
        let score = thought.score.unwrap_or(0);
        let ours = if state.to_act() == me { score } else { -score };
        if score.abs() >= 450 {
            return f64::from(u8::from(ours > 0));
        }
        last = 1.0 / (1.0 + (-ours as f64 / 80.0).exp());
        if turn < turns {
            state.play_turn(&thought.commands);
        }
    }
    last
}
