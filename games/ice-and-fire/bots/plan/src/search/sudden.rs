//! Scratch: games lost all at once. `sudden --minutes M --seed N [--threads T] [--games 1]`
use super::{think_from, Limit, Next};
use crate::net;
use cg_core::rng::Rng;
use ice_and_fire_engine::{Command, League, Outcome, State};
use ice_and_fire_referee as referee;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

fn think(state: &State, ms: f64, next: &mut Next) -> (Vec<Command>, i64) {
    let now = Instant::now();
    let ms = if state.game_turn() == 1 { ms * 4.0 } else { ms };
    let budget = Duration::from_secs_f64(ms / 1000.0);
    let limit = Limit {
        soft: Some(now + budget.mul_f64(crate::search::SOFT_SHARE)),
        hard: Some(now + budget),
        max_evals: u64::MAX,
    };
    let thought = think_from(state, limit, next);
    (thought.commands, thought.score.unwrap_or(0))
}

fn board(state: &State) -> String {
    let mut text = String::new();
    for y in 0..12 {
        for x in 0..12 {
            let c = y * 12 + x;
            let side = (0..2).find(|&s| state.owned(s).test(c));
            let unit = state.unit_level(c);
            let active = side.is_some_and(|s| state.active(s).test(c));
            let mark = if !state.map().valid.test(c) {
                "##".into()
            } else if let Some(l) = unit {
                format!("{}{l}", ["A", "B"][side.unwrap()])
            } else if state.towers().test(c) {
                format!("{}T", ["A", "B"][side.unwrap()])
            } else if state.mines().test(c) {
                format!("{}M", ["A", "B"][side.unwrap()])
            } else {
                match side {
                    None => " .".into(),
                    Some(s) => format!(" {}", if active { ["a", "b"][s] } else { ["x", "y"][s] }),
                }
            };
            text += &mark;
            text += " ";
        }
        text += "\n";
    }
    text
}

/// The points of `side` once both bots have played on from `state`.
fn points(state: &State, side: usize, ms: f64) -> f64 {
    let mut state = state.clone();
    let mut nexts = [Next::new(), Next::new()];
    let mut sure = 0i32;
    loop {
        match state.outcome() {
            Some(Outcome::Win(winner)) => return f64::from(u8::from(winner == side)),
            Some(Outcome::Draw) => return 0.5,
            None => {}
        }
        let me = state.to_act();
        let (commands, score) = think(&state, ms, &mut nexts[me]);
        let ours = if me == side { score } else { -score };
        sure = if ours >= 450 {
            sure.max(0) + 1
        } else if ours <= -450 {
            sure.min(0) - 1
        } else {
            0
        };
        if sure.abs() >= 3 {
            return f64::from(u8::from(sure > 0));
        }
        state.play_turn(&commands);
    }
}

pub fn run(args: &[String]) -> String {
    let of = |name: &str, or: f64| {
        let at = args.iter().position(|arg| arg == name);
        at.map_or(or, |at| args[at + 1].parse::<f64>().unwrap())
    };
    let (minutes, seed, threads, ms) = (
        of("--minutes", 1.0),
        of("--seed", 1.0) as u64,
        of("--threads", 4.0) as usize,
        of("--ms", 40.0),
    );
    let mates = of("--mates", 0.0);
    let again = of("--again", 8.0) as usize;
    let end = Instant::now() + Duration::from_secs_f64(minutes * 60.0);
    let number = AtomicU64::new(0);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            std::thread::Builder::new().stack_size(16 << 20).spawn_scoped(scope, || {
                net::load();
                while Instant::now() < end {
                    let number = number.fetch_add(1, Ordering::Relaxed);
                    let mut rng = Rng::new(seed.wrapping_shl(32) | number);
                    let map = referee::map::generate(rng.next_u64(), referee::League::Bronze);
                    let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
                    let mut nexts = [Next::new(), Next::new()];
                    let mut said: [Vec<(State, Vec<Command>, i64)>; 2] = Default::default();
                    let mut sure = 0i32;
                    let winner = loop {
                        match state.outcome() {
                            Some(Outcome::Win(winner)) => break Some(winner),
                            Some(Outcome::Draw) => break None,
                            None => {}
                        }
                        let me = state.to_act();
                        let (commands, score) = think(&state, ms, &mut nexts[me]);
                        if mates > 0.0 && state.game_turn() >= 7 && score.abs() < 400_000 {
                            let (longer, said) = think(&state, mates * ms, &mut Next::new());
                            let (_, short) = think(&state, ms, &mut Next::new());
                            println!("mate {number} turn {} said {score} fresh {short} long {said}", state.game_turn());
                            if said > 400_000 && again > 0 {
                                let mut won = [0.0; 2];
                                for (won, commands) in won.iter_mut().zip([&commands, &longer]) {
                                    let mut next = state.clone();
                                    next.play_turn(commands);
                                    *won = (0..again).map(|_| points(&next, me, ms)).sum::<f64>() / again as f64;
                                }
                                println!("position {number} me {me} turn {} gold {} {} income {} {}\n{}played {:?}\nlonger {:?}", state.game_turn(), state.gold(me), state.gold(1 - me), state.income(me), state.income(1 - me), board(&state), commands, longer);
                                println!("missed {number} turn {} said {score}: played {:.3} longer {:.3}", state.game_turn(), won[0], won[1]);
                            }
                        }
                        let before = said[me].last().map_or(0, |(_, _, score)| *score);
                        if mates < 0.0 && score < -400_000 && before > -400_000 {
                            let mut line = format!("doomed {number} turn {} before {before}:", state.game_turn());
                            for (name, more) in [("fresh", 1.0), ("x4", 4.0), ("x16", 16.0)] {
                                let (longer, said) = think(&state, more * ms, &mut Next::new());
                                let mut won = -1.0;
                                if said > -400_000 {
                                    let mut next = state.clone();
                                    next.play_turn(&longer);
                                    won = (0..again).map(|_| points(&next, me, ms)).sum::<f64>() / again as f64;
                                }
                                line += &format!(" {name} {said} {won:.2}");
                            }
                            println!("{line}");
                        }
                        said[me].push((state.clone(), commands.clone(), score));
                        let red = if me == 0 { score } else { -score };
                        sure = if red >= 450 { sure.max(0) + 1 } else if red <= -450 { sure.min(0) - 1 } else { 0 };
                        if sure.abs() >= 3 {
                            break Some(usize::from(sure < 0));
                        }
                        state.play_turn(&commands);
                    };
                    let Some(winner) = winner else { continue };
                    if mates == -2.0 {
                        for (side, said) in said.iter().enumerate() {
                            for (state, _, score) in said {
                                if state.game_turn() < 5 { continue; }
                                let (points, takes, threat, margin) = net::parts(state);
                                let me = state.to_act();
                                println!("T {number} {} {side} {} {points} {} {} {margin} {score} {} {} {} {}", state.game_turn(), u8::from(side == winner), u8::from(takes), u8::from(threat), state.gold(me), state.income(me), state.gold(1 - me), state.income(1 - me));
                            }
                        }
                        continue;
                    }
                    let lost = 1 - winner;
                    // The last turn that the loser did not think lost.
                    let own = &said[lost];
                    let last = own.iter().rposition(|(_, _, score)| *score > -150);
                    let Some(last) = last else { println!("{number} none"); continue };
                    let (from, played, score) = &own[last];
                    let then = own.get(last + 1).map_or(-1_000_000, |(_, _, score)| *score);
                    let turns = own.len() - last;
                    println!("{number} lost {lost} turn {} score {score} then {then} turns_left {turns}", from.game_turn());
                    if then > -400_000 || again == 0 || mates != 0.0 {
                        continue;
                    }
                    let mut line = format!("sudden {number} turn {} score {score}:", from.game_turn());
                    let mut judge = |name: &str, commands: &[Command], said: i64| {
                        let mut next = from.clone();
                        next.play_turn(commands);
                        let won: f64 = (0..again).map(|_| points(&next, lost, ms)).sum::<f64>() / again as f64;
                        line += &format!(" {name} {won:.3} ({said})");
                    };
                    judge("played", played, *score);
                    for (name, ms) in [("same", ms), ("x4", 4.0 * ms), ("x16", 16.0 * ms)] {
                        let (commands, said) = think(from, ms, &mut Next::new());
                        judge(name, &commands, said);
                    }
                    println!("{line}");
                }
            }).expect("thread");
        }
    });
    String::new()
}
