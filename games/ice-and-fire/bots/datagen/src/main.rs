//! Plays the plan bot against itself in-process, fast and with exploration,
//! and writes one fixed-size record a position (the start of a turn, seen
//! from the side to act, its HQ on cell 0).
//!
//! Usage: datagen OUT SEED SECONDS THREADS [TRIES_LO TRIES_HI]
//!
//! Record, little-endian, 308 bytes: 15 planes of 18 bytes (valid, spots,
//! own me, active me, own them, active them, units me, units them, level 1,
//! 2, 3, towers, mines, the cells each side can take next turn, me first),
//! then, as i16, gold me, them, income me, them, the margin of each side's
//! chain to the other's HQ (me, them), the quarters of points each side can
//! lose to one cut (me, them); game turn (u8), seat (u8), the evaluation
//! without its two threats on the HQs (i32), the search's score (i32), the
//! game's number (u32), its result for the side to act (i8: 1, 0, -1),
//! whether the turn played was an exploration (u8), plies left (u16), flags
//! (1 can win now, 2 is threatened, 4 has a score, 8 a leaf of the search,
//! not a position of the game) and, for a leaf, its place, 1 to 3, in the
//! group of three leaves of one search (0: not in a group), padding.
#![allow(dead_code, unexpected_cfgs, clippy::all)]

mod actions;
mod cuts;
mod eval;
mod mines;
mod net;
mod search;
mod strategy;
mod types;

use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ice_and_fire_engine::{Bits, Command, League, Outcome, State, HQ};
use ice_and_fire_opening::econ::Params;
use ice_and_fire_opening::planned::{Planned, Planner, TiePick};
use ice_and_fire_opening::solo::{self, Objective, Order};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, lo: i64, hi: i64) -> i64 {
        lo + (self.next() % (hi - lo + 1) as u64) as i64
    }
}

fn opening(rng: &mut Rng, vary: bool) -> Planned {
    let mut pick = |usual: i64, lo: i64, hi: i64| if vary { rng.range(lo, hi) } else { usual };
    let objective = Objective {
        cells: pick(2, 1, 4),
        income: pick(0, 0, 2),
        gold: pick(1, 0, 2),
        cut: pick(1, 0, 2),
        joints: pick(2, 1, 3),
        tips: pick(2, 1, 3),
        reach: pick(4, 2, 5),
        voronoi: pick(1, 0, 2),
        chokes: 0,
        assign: false,
        order: Order::Frontier { cap: pick(6, 4, 9) as _ },
    };
    let crowd = pick(1, 0, 3);
    let horizon = pick(16, 14, 19);
    let planner = Planner::Solo { turns: 8, width: 8, objective, replan_from: 0 };
    let sets = solo::SETS
        .iter()
        .map(|&params| Params { safe_spot: u8::MAX, crowd, horizon, after_contact: 0, ..params })
        .collect();
    Planned::new(planner, sets, Params::V003).with_tie_pick(TiePick::Blue)
}

fn put_bits(out: &mut Vec<u8>, bits: Bits, turned: bool) {
    let mut bytes = [0u8; 18];
    for cell in bits.iter() {
        let c = if turned { 143 - cell } else { cell };
        bytes[c / 8] |= 1 << (c % 8);
    }
    out.extend_from_slice(&bytes);
}

fn record(state: &State, game: u32, explored: bool, score: Option<i64>, side: bool) -> Vec<u8> {
    let me = state.to_act();
    let t = me == 1;
    let mut out = Vec::with_capacity(308);
    let found = |seat: usize| {
        let movers = eval::movers_from(state, seat, eval::MARGIN_MOVER_LEVEL);
        ice_and_fire_tactics::eval::margin_and_reach(state, seat, movers)
    };
    let both = [found(me), found(1 - me)];
    let cut = |side: usize, reach: Bits| {
        eval::exposed_cut(state.active(side), HQ[side], reach & state.active(side), eval::CutUnits::of(state, side))
    };
    for bits in [
        state.map().valid,
        state.map().spots,
        state.owned(me),
        state.active(me),
        state.owned(1 - me),
        state.active(1 - me),
        state.units(me),
        state.units(1 - me),
        state.units_of_level(1),
        state.units_of_level(2),
        state.units_of_level(3),
        state.towers(),
        state.mines(),
        both[0].1,
        both[1].1,
    ] {
        put_bits(&mut out, bits, t);
    }
    for v in [
        state.gold(me),
        state.gold(1 - me),
        state.income(me),
        state.income(1 - me),
        both[0].0,
        both[1].0,
        cut(me, both[1].1),
        cut(1 - me, both[0].1),
    ] {
        out.extend_from_slice(&(v.clamp(-30000, 30000) as i16).to_le_bytes());
    }
    out.push(state.game_turn() as u8);
    out.push(me as u8);
    let win = ice_and_fire_tactics::eval::can_take_hq_now(state, me);
    let mut next = state.clone();
    next.end_turn();
    let threat = next.outcome().is_none()
        && ice_and_fire_tactics::chain::cost_to_within(&next, 1 - me, true, HQ[me], next.gold(1 - me))
            != ice_and_fire_tactics::chain::UNREACHABLE;
    let mut e = eval::eval(state, me);
    if win {
        e -= 1000;
    } else if threat {
        e += ice_and_fire_tactics::eval::WIN / 2;
    }
    out.extend_from_slice(&(e.clamp(-2_000_000, 2_000_000) as i32).to_le_bytes());
    out.extend_from_slice(&(score.unwrap_or(0).clamp(-2_000_000, 2_000_000) as i32).to_le_bytes());
    out.extend_from_slice(&game.to_le_bytes()); // 296
    out.push(0); // 300: result
    out.push(u8::from(explored));
    out.extend_from_slice(&[0, 0]); // 302: plies left
    out.push(u8::from(win) | u8::from(threat) << 1 | u8::from(score.is_some()) << 2 | u8::from(side) << 3); // 304
    out.resize(308, 0);
    if std::env::var("CG_CHECK").is_ok() {
        let logit = net::get().map_or(0.0, |n| n.logit(state, [both[0].0, both[1].0], [both[0].1, both[1].1]));
        out[292..296].copy_from_slice(&logit.to_le_bytes());
    }
    // CG_FAR: the far planes on the side, to compare with train.py's.
    static FAR: std::sync::OnceLock<Option<Mutex<std::fs::File>>> = std::sync::OnceLock::new();
    let far = FAR.get_or_init(|| std::env::var("CG_FAR").ok().map(|p| Mutex::new(std::fs::File::create(p).expect("CG_FAR"))));
    if let Some(file) = far {
        let mut planes = Vec::new();
        for bits in net::far(state) {
            put_bits(&mut planes, bits, t);
        }
        let mut both = out[..270].to_vec();
        both.extend(planes);
        file.lock().expect("lock").write_all(&both).expect("write");
    }
    out
}

/// bench NET TRIES GAMES: the time of the search on the positions of a few
/// games of the hand-made evaluation, with NET.
fn bench(args: &[String]) {
    let net = net::open(&args[0]);
    let tries: u64 = args[1].parse().expect("tries");
    let games: u64 = args[2].parse().expect("games");
    let mut bank = Vec::new();
    for game in 0..games {
        let map = ice_and_fire_referee::map::generate(9000 + game, ice_and_fire_referee::League::Bronze);
        let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
        let mut rng = Rng(game);
        let mut openings = [opening(&mut rng, false), opening(&mut rng, false)];
        while state.outcome().is_none() {
            let me = state.to_act();
            let turn = state.game_turn();
            let limit = search::Limit { soft: None, hard: None, deep: None, max_evals: 150 };
            if turn >= 6 {
                bank.push(state.clone());
            }
            net::set(None);
            for command in search::think(&state, limit, &mut openings[me]).commands {
                state.apply(command);
            }
            state.end_turn();
        }
    }
    let mut over = [opening(&mut Rng(0), false), opening(&mut Rng(0), false)];
    let mut best = f64::MAX;
    let mut calls = 0;
    let mut score = 0i64;
    for _ in 0..3 {
        net::set(net);
        net::CALLS.with(|c| c.set(0));
        net::FRESH.with(|c| c.set(0));
        score = 0;
        let now = Instant::now();
        for state in &bank {
            let limit = search::Limit { soft: None, hard: None, deep: None, max_evals: tries };
            let t = search::think(state, limit, &mut over[state.to_act()]);
            score = score.wrapping_mul(31).wrapping_add(t.score.unwrap_or(0));
        }
        best = best.min(now.elapsed().as_secs_f64());
        calls = net::CALLS.with(|c| c.get());
    }
    let n = bank.len() as f64;
    println!("{}: {} positions, {:.3} ms each, {:.2} us a try, {:.2} scored leaves a try, {:.3} us a leaf in all, check {score:x}, {} fresh of {calls}, {} bits",
        args[0].rsplit('/').next().unwrap_or(""), bank.len(), 1000.0 * best / n, 1e6 * best / n / tries as f64, calls as f64 / n / tries as f64, 1e6 * best / calls as f64, net::FRESH.with(|c| c.get()), net::BITS.with(|c| c.get()));
        println!("largest sum {}", net::TOP.with(|t| t.get()));
}

/// duel NETA NETB PAIRS SEED THREADS TRIESA TRIESB: plays NETA against NETB
/// (files, or - for the hand-made evaluation) at fixed tries a turn, each map
/// twice with the seats swapped.
fn duel(args: &[String]) {
    // NET, or NET:EARLY:LAST for another net up to the game turn LAST.
    let nets: [(Option<&'static net::Net>, Option<&'static net::Net>, u32); 2] = std::array::from_fn(|i| {
        let mut t = args[i].split(':');
        let all = net::open(t.next().expect("net"));
        let early = t.next().map_or(all, net::open);
        (all, early, t.next().map_or(0, |x| x.parse().expect("turn")))
    });
    let pairs: u64 = args[2].parse().expect("pairs");
    let seed: u64 = args[3].parse().expect("seed");
    let threads: usize = args[4].parse().expect("threads");
    let tries: [u64; 2] = [args[5].parse().expect("tries"), args[6].parse().expect("tries")];
    // Each side's knobs, as INDEX=VALUE,...
    let knobs: [[i64; search::KNOBS_IN_ALL]; 2] = std::array::from_fn(|i| {
        let mut knobs = search::DEFAULTS;
        for part in args.get(7 + i).map_or("", |s| s.as_str()).split(',').filter(|p| p.contains('=')) {
            let (k, v) = part.split_once('=').expect("INDEX=VALUE");
            knobs[k.parse::<usize>().expect("index")] = v.parse().expect("value");
        }
        knobs
    });
    let next = Arc::new(AtomicU64::new(0));
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let next = next.clone();
            std::thread::Builder::new()
                .stack_size(64 << 20)
                .spawn(move || {
                    let mut pairs_of = [0u64; 5];
                    let mut time = [0f64; 2];
                    let mut turns = [0u64; 2];
                    loop {
                        let pair = next.fetch_add(1, Ordering::Relaxed);
                        if pair >= pairs {
                            return (pairs_of, time, turns);
                        }
                        let mut rng = Rng(seed.wrapping_mul(0x1_0000_0001).wrapping_add(pair << 20));
                        let map_seed = rng.next();
                        let map = ice_and_fire_referee::map::generate(map_seed, ice_and_fire_referee::League::Bronze);
                        let mut points = 0;
                        for swap in 0..2usize {
                            let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
                            let mut openings = [opening(&mut rng, false), opening(&mut rng, false)];
                            while state.outcome().is_none() {
                                let me = state.to_act();
                                let player = me ^ swap;
                                let turn = state.game_turn();
                                let (all, early, last) = nets[player];
                                net::set(if turn as u32 <= last { early } else { all });
                                search::set_knobs(knobs[player]);
                                let now = Instant::now();
                                let deadline = (i64::from(turn) < knobs[player][16]).then(|| now + Duration::from_secs_f64(if turn == 1 { 0.008 } else { 0.0015 }));
                                let limit = search::Limit { soft: deadline, hard: deadline, deep: None, max_evals: tries[player] };
                                let thought = search::think(&state, limit, &mut openings[me]);
                                if turn >= 6 {
                                    time[player] += now.elapsed().as_secs_f64();
                                    turns[player] += 1;
                                }
                                for command in thought.commands {
                                    state.apply(command);
                                }
                                state.end_turn();
                            }
                            points += match state.outcome() {
                                Some(Outcome::Win(w)) => if w ^ swap == 0 { 2 } else { 0 },
                                _ => 1,
                            };
                        }
                        pairs_of[points] += 1;
                    }
                })
                .expect("thread")
        })
        .collect();
    let mut n = [0f64; 5];
    let mut time = [0f64; 2];
    let mut turns = [0u64; 2];
    for h in handles {
        let (p, t, u) = h.join().expect("join");
        for i in 0..5 {
            n[i] += p[i] as f64;
        }
        for i in 0..2 {
            time[i] += t[i];
            turns[i] += u[i];
        }
    }
    let total: f64 = n.iter().sum();
    let mean = n.iter().enumerate().map(|(i, c)| i as f64 / 4.0 * c).sum::<f64>() / total;
    let var = n.iter().enumerate().map(|(i, c)| (i as f64 / 4.0 - mean).powi(2) * c).sum::<f64>() / total;
    let half = 1.96 * (var / total).sqrt();
    let elo = |p: f64| -400.0 * (1.0 / p.clamp(1e-6, 1.0 - 1e-6) - 1.0).log10();
    println!(
        "{}{} vs {}: {:+.1} [{:+.1}, {:+.1}] over {} pairs {:?}, ms a turn {:.2} {:.2}",
        args.get(7).map_or(String::new(), |a| format!("[{a}] ")), args[0].rsplit('/').next().unwrap_or(""), args[1].rsplit('/').next().unwrap_or(""),
        elo(mean), elo(mean - half), elo(mean + half), total, n,
        1000.0 * time[0] / turns[0] as f64, 1000.0 * time[1] / turns[1] as f64
    );
}

fn parse(part: &str) -> Option<Command> {
    let words: Vec<&str> = part.split_whitespace().collect();
    let num = |i: usize| words.get(i).and_then(|w| w.parse::<u32>().ok());
    let small = |i: usize| num(i).and_then(|n| u8::try_from(n).ok());
    match words.first().copied()? {
        "MOVE" => Some(Command::Move { id: num(1)?, x: small(2)?, y: small(3)? }),
        "TRAIN" => Some(Command::Train { level: small(1)?, x: small(2)?, y: small(3)? }),
        "BUILD" => {
            let (x, y) = (small(2)?, small(3)?);
            match words.get(1).copied()? {
                "MINE" => Some(Command::BuildMine { x, y }),
                "TOWER" => Some(Command::BuildTower { x, y }),
                _ => None,
            }
        }
        _ => None,
    }
}

/// The games of FILE, a line each: name, seed, and the answers of every ply, separated by `|`.
fn games(file: &str) -> Vec<(String, Vec<State>, Vec<Vec<Command>>)> {
    let text = std::fs::read_to_string(file).expect("games");
    text.lines()
        .map(|line| {
            let mut parts = line.split('|');
            let name = parts.next().expect("name").to_string();
            let seed: i64 = parts.next().expect("seed").parse().expect("seed");
            let map = ice_and_fire_referee::map::generate(seed as u64, ice_and_fire_referee::League::Bronze);
            let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
            let (mut states, mut plays) = (Vec::new(), Vec::new());
            for answer in parts {
                if state.outcome().is_some() {
                    break;
                }
                states.push(state.clone());
                let commands: Vec<Command> = answer.split(';').filter_map(|c| parse(c.trim())).collect();
                for &command in &commands {
                    state.apply(command);
                }
                plays.push(commands);
                state.end_turn();
            }
            states.push(state);
            (name, states, plays)
        })
        .collect()
}

/// Red's share of points when NET plays both sides from `state`.
fn playout(state: &State, tries: f64, rng: &mut Rng) -> f64 {
    let mut state = state.clone();
    let mut openings = [opening(rng, false), opening(rng, false)];
    while state.outcome().is_none() {
        let me = state.to_act();
        let n = (tries * (0.7 + 0.6 * rng.unit())) as u64;
        let limit = search::Limit { soft: None, hard: None, deep: None, max_evals: n };
        let thought = search::think(&state, limit, &mut openings[me]);
        for command in thought.commands {
            state.apply(command);
        }
        state.end_turn();
    }
    match state.outcome() {
        Some(Outcome::Win(0)) => 1.0,
        Some(Outcome::Win(_)) => 0.0,
        _ => 0.5,
    }
}

/// rollout NET FILE N TRIES THREADS FROM TO: red's share of points in N games
/// of NET against itself from every ply of the games of FILE, game turns FROM to TO.
fn rollout(args: &[String]) {
    let net = net::open(&args[0]);
    let games = Arc::new(games(&args[1]));
    let count: usize = args[2].parse().expect("n");
    let tries: f64 = args[3].parse().expect("tries");
    let threads: usize = args[4].parse().expect("threads");
    let (from, to): (u32, u32) = (args[5].parse().expect("from"), args[6].parse().expect("to"));
    let mut jobs = Vec::new();
    for (g, (_, states, _)) in games.iter().enumerate() {
        for (p, state) in states.iter().enumerate() {
            if state.outcome().is_none() && (from..=to).contains(&(state.game_turn() as u32)) {
                jobs.push((g, p));
            }
        }
    }
    let jobs = Arc::new(jobs);
    let next = Arc::new(AtomicU64::new(0));
    println!("game,ply,turn,seat,red");
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let (jobs, games, next) = (jobs.clone(), games.clone(), next.clone());
            std::thread::Builder::new()
                .stack_size(64 << 20)
                .spawn(move || {
                    net::set(net);
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed) as usize;
                        let Some(&(g, p)) = jobs.get(i) else { return };
                        let state = &games[g].1[p];
                        let mut rng = Rng(i as u64 * 7919 + 1);
                        let sum: f64 = (0..count).map(|_| playout(state, tries, &mut rng)).sum();
                        println!("{},{},{},{},{:.4}", games[g].0, p, state.game_turn(), state.to_act(), sum / count as f64);
                    }
                })
                .expect("thread")
        })
        .collect();
    for h in handles {
        h.join().expect("join");
    }
}

/// early OUT SEED SECONDS THREADS NET TRIES: the positions of turns 6 to 12 of
/// games that start from a leaf the search compared at a turn drawn from 6 to
/// 9 (one of those drawn evenly), then NET against itself: each record's
/// result is its own. A game is over once two turns in a row are worth 450
/// points or more to the same side.
fn early(args: &[String]) {
    let out = Arc::new(Mutex::new(std::io::BufWriter::new(std::fs::File::create(&args[0]).expect("out"))));
    let seed: u64 = args[1].parse().expect("seed");
    let end = Instant::now() + Duration::from_secs_f64(args[2].parse().expect("seconds"));
    let threads: usize = args[3].parse().expect("threads");
    let net = net::open(&args[4]);
    let tries: f64 = args[5].parse().expect("tries");
    let next = Arc::new(AtomicU64::new(0));
    // CG_LATE: starts of turns 6 to that one, and the rows of 12 turns more.
    let near: Option<(u64, i64, f64)> = std::env::var("CG_NEAR").ok().map(|a| {
        let w: Vec<u64> = a.split(':').map(|x| x.parse().expect("CG_NEAR")).collect();
        (w[0], w[1] as i64, w[2] as f64 / 100.0)
    });
    // CG_HANDOVER: the turn from which the search plays, 4 by default.
    let handover: u32 = std::env::var("CG_HANDOVER").map_or(4, |a| a.parse().expect("CG_HANDOVER"));
    let late: Option<u64> = std::env::var("CG_LATE").ok().map(|a| a.parse().expect("CG_LATE"));
    // CG_KNOBS: K=V,...: the search's settings of both sides.
    let set: Vec<(usize, i64)> = std::env::var("CG_KNOBS").map_or(Vec::new(), |a| {
        a.split(',').map(|p| p.split_once('=').expect("K=V")).map(|(k, v)| (k.parse().expect("K"), v.parse().expect("V"))).collect()
    });
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let (out, next, set) = (out.clone(), next.clone(), set.clone());
            std::thread::Builder::new()
                .stack_size(64 << 20)
                .spawn(move || {
                    net::set(net);
                    let mut stats = [0u64; 4];
                    while Instant::now() < end {
                        let game = next.fetch_add(1, Ordering::Relaxed);
                        let mut rng = Rng(seed.wrapping_mul(0x1_0000_0001).wrapping_add(game << 20));
                        let map = ice_and_fire_referee::map::generate(rng.next(), ice_and_fire_referee::League::Bronze);
                        let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
                        let vary = [rng.unit() < 0.5, rng.unit() < 0.5];
                        let mut openings = [opening(&mut rng, vary[0]), opening(&mut rng, vary[1])];
                        // One opening gives several starts, from the same line of play. With
                        // CG_LATE the starts begin at turn 1, half of them up to turn 6, and the
                        // search plays from there.
                        let branch = match late {
                            Some(last) => {
                                let early = rng.unit() < 0.5;
                                let at = rng.next();
                                (if early { 1 + at % 6 } else { 7 + at % (last - 6) }) as u32
                            }
                            None => 6 + (rng.next() % 4) as u32,
                        };
                        // Three games in ten keep the planned openings up to turn 3, for other lines of play.
                        let hand = branch.min(if rng.unit() < 0.3 { 4 } else { handover });
                        let mut knobs = search::DEFAULTS;
                        knobs[16] = i64::from(hand);
                        for &(k, v) in &set {
                            knobs[k] = v;
                        }
                        search::set_knobs(knobs);
                        let think = |state: &State, rng: &mut Rng, openings: &mut [Planned; 2]| {
                            let turn = state.game_turn();
                            let now = Instant::now();
                            let deadline = ((turn as u32) < hand).then(|| now + Duration::from_secs_f64(if turn == 1 { 0.008 } else { 0.0015 }));
                            let max_evals = (tries * (0.6 + 0.8 * rng.unit())) as u64;
                            search::think(state, search::Limit { soft: deadline, hard: deadline, deep: None, max_evals }, &mut openings[state.to_act()])
                        };
                        let first = (rng.next() % 2) as usize;
                        while state.outcome().is_none() && !(state.game_turn() as u32 >= branch && state.to_act() == first) {
                            for command in think(&state, &mut rng, &mut openings).commands {
                                state.apply(command);
                            }
                            state.end_turn();
                        }
                        if state.outcome().is_some() {
                            continue;
                        }
                        // CG_NEAR=TRIES:HAND:PERCENT: in that share of the games the starts are the
                        // worst leaves of plans whose score is close to the best, of a search of
                        // that many tries (with that share of the hand-made evaluation), not any leaves.
                        let close = near.filter(|n| rng.unit() < n.2);
                        let starts: Vec<State> = if let Some((n, share, _)) = close {
                            net::sample(rng.next());
                            search::set_knobs({ let mut k = knobs; k[20] = share; k });
                            search::think(&state, search::Limit { soft: None, hard: None, deep: None, max_evals: n }, &mut openings[state.to_act()]);
                            search::set_knobs(knobs);
                            net::sampled().into_iter().take(3).flatten().filter(|l| l.outcome().is_none()).collect()
                        } else {
                            net::evenly(rng.next());
                            think(&state, &mut rng, &mut openings);
                            net::drawn().into_iter().flatten().filter(|l| l.outcome().is_none()).collect()
                        };
                        let mut text = Vec::new();
                        for (which, start) in starts.into_iter().enumerate() {
                            let mut state = start;
                            let mut rows: Vec<(usize, Vec<u8>)> = Vec::new();
                            let mut sure = 0i32;
                            let winner = loop {
                                match state.outcome() {
                                    Some(Outcome::Win(w)) => break Some(w),
                                    Some(_) => break None,
                                    None => {}
                                }
                                let me = state.to_act();
                                let thought = think(&state, &mut rng, &mut openings);
                                if state.game_turn() as u32 <= late.map_or(12, |_| branch + 12) {
                                    rows.push((me, record(&state, (game * 4 + which as u64) as u32, false, thought.score, false)));
                                }
                                if let Some(score) = thought.score {
                                    let red = if me == 0 { score } else { -score };
                                    sure = if red >= 450 { sure.max(0) + 1 } else if red <= -450 { sure.min(0) - 1 } else { 0 };
                                    if sure.abs() >= 2 && std::env::var("CG_FULL").is_err() {
                                        break Some(usize::from(sure < 0));
                                    }
                                }
                                for command in thought.commands {
                                    state.apply(command);
                                }
                                state.end_turn();
                            };
                            stats[0] += 1;
                            stats[1] += rows.len() as u64;
                            stats[2] += u64::from(winner == Some(0));
                            for (seat, mut row) in rows {
                                row[300] = winner.map_or(0i8, |w| if w == seat { 1 } else { -1 }) as u8;
                                text.extend_from_slice(&row);
                            }
                        }
                        out.lock().expect("lock").write_all(&text).expect("write");
                    }
                    stats
                })
                .expect("thread")
        })
        .collect();
    let mut total = [0u64; 4];
    for h in handles {
        let s = h.join().expect("join");
        for i in 0..4 {
            total[i] += s[i];
        }
    }
    out.lock().expect("lock").flush().expect("flush");
    println!("early games {} positions {} red wins {}", total[0], total[1], total[2]);
}

/// factors OUT SEED SECONDS THREADS TRIES SPEC: games in which each side draws
/// a level of every factor of the file SPEC (a line each: a name, what it sets,
/// its levels). It sets a knob by its number, or `net` (a file next to SPEC),
/// `tries` (% of TRIES), `crowd` or `cap` (the opening's). A line a game:
/// number, red's result, last turn, both sides' time a turn from turn 6 (µs),
/// both sides' levels, a letter each. A game is over once three turns in a row
/// are worth 450 points or more to the same side.
///
/// With TRIES 0 the turns have CodinGame's time, scaled by [`time_scale`].
fn factors(args: &[String]) {
    let out = Arc::new(Mutex::new(std::io::BufWriter::new(std::fs::File::create(&args[0]).expect("out"))));
    let seed: u64 = args[1].parse().expect("seed");
    let end = Instant::now() + Duration::from_secs_f64(args[2].parse().expect("seconds"));
    let threads: usize = args[3].parse().expect("threads");
    let base: f64 = args[4].parse().expect("tries");
    let spec = std::fs::read_to_string(&args[5]).expect("spec");
    let dir = std::path::Path::new(&args[5]).parent().expect("dir").to_path_buf();
    #[derive(Clone)]
    enum Sets {
        Net(Vec<&'static net::Net>),
        Tries(Vec<f64>),
        Crowd(Vec<i64>),
        Cap(Vec<i64>),
        Knob(usize, Vec<i64>),
    }
    let list: Vec<Sets> = spec
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            let numbers = || words[2..].iter().map(|w| w.parse::<i64>().expect("level")).collect::<Vec<i64>>();
            match words[1] {
                "net" => Sets::Net(words[2..].iter().map(|w| net::open(dir.join(w).to_str().expect("path")).expect("net")).collect()),
                "tries" => Sets::Tries(numbers().into_iter().map(|n| n as f64 / 100.0).collect()),
                "crowd" => Sets::Crowd(numbers()),
                "cap" => Sets::Cap(numbers()),
                k => Sets::Knob(k.parse().expect("knob"), numbers()),
            }
        })
        .collect();
    let list = Arc::new(list);
    let timed = base == 0.0;
    let scale = if timed { time_scale(threads, net::open(dir.join("k4.net").to_str().expect("path")).expect("net")) } else { 1.0 };
    if timed {
        std::env::set_var("CG_TIME_SCALE", format!("{scale:.4}"));
    }
    println!("time scale {scale:.3}");
    let next = Arc::new(AtomicU64::new(0));
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let (out, next, list) = (out.clone(), next.clone(), list.clone());
            std::thread::Builder::new()
                .stack_size(64 << 20)
                .spawn(move || {
                    let mut stats = [0u64; 2];
                    while Instant::now() < end {
                        let game = next.fetch_add(1, Ordering::Relaxed);
                        let mut rng = Rng(seed.wrapping_mul(0x1_0000_0001).wrapping_add(game << 20));
                        let map = ice_and_fire_referee::map::generate(rng.next(), ice_and_fire_referee::League::Bronze);
                        let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
                        let mut levels = [String::new(), String::new()];
                        let mut knobs = [search::DEFAULTS; 2];
                        let mut nets: [Option<&'static net::Net>; 2] = [None; 2];
                        let mut tries = [base; 2];
                        let mut open = [(1i64, 6i64); 2];
                        for side in 0..2 {
                            for sets in list.iter() {
                                let n = match sets {
                                    Sets::Net(v) => v.len(),
                                    Sets::Tries(v) => v.len(),
                                    Sets::Crowd(v) | Sets::Cap(v) | Sets::Knob(_, v) => v.len(),
                                };
                                let at = (rng.next() % n as u64) as usize;
                                levels[side].push((b'a' + at as u8) as char);
                                match sets {
                                    Sets::Net(v) => nets[side] = Some(v[at]),
                                    Sets::Tries(v) => tries[side] = base * v[at],
                                    Sets::Crowd(v) => open[side].0 = v[at],
                                    Sets::Cap(v) => open[side].1 = v[at],
                                    Sets::Knob(k, v) => knobs[side][*k] = v[at],
                                }
                            }
                        }
                        let mut openings: [Planned; 2] = std::array::from_fn(|side| opening_of(open[side].0, open[side].1));
                        let mut time = [0f64; 2];
                        let mut turns = [0u32; 2];
                        let mut sure = 0i32;
                        let winner = loop {
                            match state.outcome() {
                                Some(Outcome::Win(w)) => break Some(w),
                                Some(_) => break None,
                                None => {}
                            }
                            let me = state.to_act();
                            let turn = state.game_turn();
                            net::set(nets[me]);
                            search::set_knobs(knobs[me]);
                            let now = Instant::now();
                            let deadline = (i64::from(turn) < knobs[me][16]).then(|| now + Duration::from_secs_f64(if turn == 1 { 0.008 } else { 0.0015 }));
                            let limit = if timed && deadline.is_none() {
                                // The bot's own limits: 45 ms, 800 on the first turn, the soft one at 70%.
                                let budget = Duration::from_secs_f64(if turn == 1 { 0.8 } else { 0.045 } * scale * knobs[me][66] as f64 / 100.0);
                                search::Limit { soft: Some(now + budget.mul_f64(0.7)), hard: Some(now + budget), deep: None, max_evals: u64::MAX }
                            } else {
                                search::Limit { soft: deadline, hard: deadline, deep: None, max_evals: if timed { u64::MAX } else { tries[me] as u64 } }
                            };
                            let thought = search::think(&state, limit, &mut openings[me]);
                            if turn >= 6 {
                                time[me] += now.elapsed().as_secs_f64();
                                turns[me] += 1;
                            }
                            if let Some(score) = thought.score {
                                let score = score / knobs[me][35];
                                let red = if me == 0 { score } else { -score };
                                sure = if red >= 450 { sure.max(0) + 1 } else if red <= -450 { sure.min(0) - 1 } else { 0 };
                                if sure.abs() >= 3 {
                                    break Some(usize::from(sure < 0));
                                }
                            }
                            for command in thought.commands {
                                state.apply(command);
                            }
                            state.end_turn();
                        };
                        stats[0] += 1;
                        stats[1] += u64::from(winner == Some(0));
                        let us = |s: usize| (1e6 * time[s] / f64::from(turns[s].max(1))) as u64;
                        let red = winner.map_or(0, |w| if w == 0 { 1 } else { -1 });
                        writeln!(out.lock().expect("lock"), "{game},{red},{},{},{},{},{}", state.game_turn(), us(0), us(1), levels[0], levels[1]).expect("write");
                    }
                    println!("deep steps by turns played out {:?}", search::LINES.with(|l| l.get()));
                    stats
                })
                .expect("thread")
        })
        .collect();
    let mut total = [0u64; 2];
    for h in handles {
        let s = h.join().expect("join");
        total[0] += s[0];
        total[1] += s[1];
    }
    out.lock().expect("lock").flush().expect("flush");
    println!("factor games {} red wins {}", total[0], total[1]);
}

/// How many times slower than CodinGame this machine is, `threads` games at a time: the time of a
/// fixed work, against [`WORK_MS`], what it would take there.
fn time_scale(threads: usize, net: &'static net::Net) -> f64 {
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            std::thread::Builder::new()
                .stack_size(64 << 20)
                .spawn(move || {
                    net::set(Some(net));
                    let mut knobs = search::DEFAULTS;
                    knobs[13] = 1;
                    let mut times = Vec::new();
                    for round in 0..5 {
                        let mut time = 0.0;
                        for map in 0..6u64 {
                            let mut rng = Rng(0x5eed_0000 + map * 977 + round * 131_071);
                            let map = ice_and_fire_referee::map::generate(rng.next(), ice_and_fire_referee::League::Bronze);
                            let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
                            let mut openings = [opening_of(1, 6), opening_of(1, 6)];
                            while state.outcome().is_none() && state.game_turn() < 14 {
                                let turn = i64::from(state.game_turn());
                                search::set_knobs(knobs);
                                let now = Instant::now();
                                let hard: Option<Instant> = None;
                                let limit = search::Limit { soft: hard, hard, deep: None, max_evals: 400 };
                                let thought = search::think(&state, limit, &mut openings[state.to_act()]);
                                if turn >= 6 {
                                    time += now.elapsed().as_secs_f64();
                                }
                                for command in thought.commands {
                                    state.apply(command);
                                }
                                state.end_turn();
                            }
                        }
                        times.push(time);
                    }
                    times.sort_by(f64::total_cmp);
                    times[2] * 1e3
                })
                .expect("thread")
        })
        .collect();
    let mut all: Vec<f64> = handles.into_iter().map(|h| h.join().expect("join")).collect();
    all.sort_by(f64::total_cmp);
    let ms = all[all.len() / 2];
    println!("fixed work {ms:.1} ms");
    (ms / WORK_MS).clamp(0.3, 4.0)
}

/// See [`time_scale`].
const WORK_MS: f64 = 1150.0;

/// The opening the bot plays, but for its crowding and its frontier's cap.
fn opening_of(crowd: i64, cap: i64) -> Planned {
    let objective = Objective { cells: 2, income: 0, gold: 1, cut: 1, joints: 2, tips: 2, reach: 4, voronoi: 1, chokes: 0, assign: false, order: Order::Frontier { cap: cap as _ } };
    let planner = Planner::Solo { turns: 8, width: 8, objective, replan_from: 0 };
    let sets = solo::SETS.iter().map(|&params| Params { safe_spot: u8::MAX, crowd, horizon: 16, after_contact: 0, ..params }).collect();
    Planned::new(planner, sets, Params::V003).with_tie_pick(TiePick::Blue)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args[1] == "factors" {
        return factors(&args[2..]);
    }
    if args[1] == "early" {
        return early(&args[2..]);
    }
    if args[1] == "rollout" {
        return rollout(&args[2..]);
    }
    if args[1] == "bench" {
        return bench(&args[2..]);
    }
    if args[1] == "noise" {
        // noise NET LEAVES SEED: how far apart searches of several sizes score the same leaves.
        let net = net::open(&args[2]);
        let (count, seed): (usize, u64) = (args[3].parse().unwrap(), args[4].parse().unwrap());
        let mut rng = Rng(seed);
        let mut rows: Vec<Vec<f64>> = Vec::new();
        while rows.len() < count {
            let map = ice_and_fire_referee::map::generate(rng.next(), ice_and_fire_referee::League::Bronze);
            let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
            let mut openings = [opening(&mut rng, true), opening(&mut rng, true)];
            while state.outcome().is_none() && rows.len() < count {
                let me = state.to_act();
                let limit = |n| search::Limit { soft: None, hard: None, deep: None, max_evals: n };
                net::set(None);
                if state.game_turn() >= 6 {
                    net::evenly(rng.next());
                }
                let commands = search::think(&state, limit(200), &mut openings[me]).commands;
                for leaf in net::drawn().into_iter().take(1).flatten() {
                    let seat = leaf.to_act();
                    let mut row = vec![eval::eval(&leaf, seat) as f64 * 1.35, net::leaf(net.expect("net"), &leaf, seat) as f64];
                    for (who, tries) in [(None, 100), (None, 250), (None, 1000), (None, 3000), (net, 250), (net, 1000), (net, 3000)] {
                        net::set(who);
                        let found = search::think(&leaf, limit(tries), &mut openings[seat]);
                        row.push(found.score.unwrap_or(9999) as f64);
                    }
                    if row.iter().all(|x| x.abs() < 900.0) {
                        rows.push(row);
                    }
                }
                net::set(None);
                for command in commands {
                    state.apply(command);
                }
                state.end_turn();
            }
        }
        let names = ["hand", "net", "h100", "h250", "h1000", "h3000", "n250", "n1000", "n3000"];
        println!("mean squared difference of 10 tanh(score/300)^2 over {} leaves; last row: mean score", rows.len());
        println!("{:>6} {}", "", names.map(|n| format!("{n:>6}")).join(" "));
        for i in 0..names.len() {
            let line: Vec<String> = (0..names.len())
                .map(|j| {
                    let sum: f64 = rows.iter().map(|r| ((r[i] / 300.0).tanh() - (r[j] / 300.0).tanh()).powi(2)).sum();
                    format!("{:6.3}", 10.0 * sum / rows.len() as f64)
                })
                .collect();
            println!("{:>6} {}", names[i], line.join(" "));
        }
        let means: Vec<String> = (0..names.len()).map(|i| format!("{:6.1}", rows.iter().map(|r| r[i]).sum::<f64>() / rows.len() as f64)).collect();
        println!("{:>6} {}", "mean", means.join(" "));
        return;
    }
    if args[1] == "micro" {
        let net = net::open(&args[2]);
        net::set(net);
        let mut leaves = Vec::new();
        let map = ice_and_fire_referee::map::generate(9001, ice_and_fire_referee::League::Bronze);
        let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
        let mut openings = [opening(&mut Rng(0), false), opening(&mut Rng(0), false)];
        while state.outcome().is_none() {
            let me = state.to_act();
            let limit = search::Limit { soft: None, hard: None, deep: None, max_evals: 150 };
            net::KEEP.with(|k| *k.borrow_mut() = (state.game_turn() >= 8).then(Vec::new));
            let commands = search::think(&state, limit, &mut openings[me]).commands;
            leaves.extend(net::KEEP.with(|k| k.borrow_mut().take()).unwrap_or_default());
            for command in commands {
                state.apply(command);
            }
            state.end_turn();
        }
        println!("{} leaves", leaves.len());
        net::micro(net.expect("a net"), &leaves);
        return;
    }
    if args[1] == "duel" {
        return duel(&args[2..]);
    }
    let out = Arc::new(Mutex::new(std::io::BufWriter::new(
        std::fs::File::create(&args[1]).expect("out"),
    )));
    let seed: u64 = args[2].parse().expect("seed");
    let seconds: f64 = args[3].parse().expect("seconds");
    let threads: usize = args[4].parse().expect("threads");
    let lo: f64 = args.get(5).map_or(60.0, |a| a.parse().expect("lo"));
    let side_tries: u64 = args.get(7).map_or(250, |a| a.parse().expect("side"));
    let hi: f64 = args.get(6).map_or(500.0, |a| a.parse().expect("hi"));
    // CG_PLAY: nets (files, or -, separated by commas), one drawn for each
    // side of each game; CG_LABEL: the net of the searches that label.
    let nets: Vec<Option<&'static net::Net>> =
        std::env::var("CG_PLAY").unwrap_or("-".into()).split(',').map(net::open).collect();
    let label = net::open(&std::env::var("CG_LABEL").unwrap_or("-".into()));
    let label_is = std::env::var("CG_LABEL").unwrap_or("-".into());
    let same: Vec<bool> = std::env::var("CG_PLAY").unwrap_or("-".into()).split(',').map(|n| n == label_is).collect();
    let (nets, same) = (Arc::new(nets), Arc::new(same));
    // CG_ONLY: no leaves, and the positions played up to that turn alone,
    // so that the time goes to games and their results.
    let full = std::env::var("CG_FULL").is_ok();
    let only: Option<usize> = std::env::var("CG_ONLY").ok().map(|a| a.parse().expect("CG_ONLY"));
    let next = Arc::new(AtomicU64::new(0));
    let end = Instant::now() + Duration::from_secs_f64(seconds);
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let (out, next, nets, same) = (out.clone(), next.clone(), nets.clone(), same.clone());
            std::thread::Builder::new()
                .stack_size(64 << 20)
                .spawn(move || {
                    let mut stats = [0u64; 4];
                    while Instant::now() < end {
                        let game = next.fetch_add(1, Ordering::Relaxed);
                        let mut rng = Rng(seed.wrapping_mul(0x1_0000_0001).wrapping_add(game << 20));
                        let map_seed = rng.next();
                        let map = ice_and_fire_referee::map::generate(
                            map_seed,
                            ice_and_fire_referee::League::Bronze,
                        );
                        let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
                        let vary = [rng.unit() < 0.5, rng.unit() < 0.5];
                        let mut openings = [opening(&mut rng, vary[0]), opening(&mut rng, vary[1])];
                        let base: [f64; 2] =
                            std::array::from_fn(|_| lo * (hi / lo).powf(rng.unit()));
                        let plays: [usize; 2] = std::array::from_fn(|_| (rng.next() % nets.len() as u64) as usize);
                        let mut rows: Vec<(usize, Vec<u8>)> = Vec::new();
                        // With CG_ONLY, a game that both sides' scores call decided
                        // three turns in a row ends there (CG_FULL: never).
                        let (mut sure, mut called) = (0i32, None);
                        while state.outcome().is_none() && (called.is_none() || full) {
                            let me = state.to_act();
                            let turn = state.game_turn();
                            let mut tries = base[me] * (0.6 + 0.8 * rng.unit());
                            let dice = rng.unit();
                            let weak = turn >= 5 && dice < 0.06;
                            let cut = turn >= 3 && dice > 0.90;
                            if weak {
                                tries = 12.0;
                            }
                            let now = Instant::now();
                            let limit = if turn < 6 {
                                let budget = if turn == 1 { 8.0 } else { 1.5 };
                                let d = now + Duration::from_secs_f64(budget / 1000.0);
                                search::Limit { soft: Some(d), hard: Some(d), deep: None, max_evals: tries as u64 }
                            } else {
                                search::Limit { soft: None, hard: None, deep: None, max_evals: tries as u64 }
                            };
                            if turn >= 6 && only.is_none() {
                                net::sample(rng.next());
                                net::evenly(rng.next());
                            }
                            net::set(nets[plays[me]]);
                            let thought = search::think(&state, limit, &mut openings[me]);
                            net::set(label);
                            let score = thought.score.filter(|_| same[plays[me]]);
                            // One near-best leaf of our plans, three drawn evenly.
                            let near = net::sampled().into_iter().take(1);
                            let leaves: Vec<State> = net::drawn()
                                .into_iter()
                                .chain(near)
                                .flatten()
                                .filter(|l| l.outcome().is_none())
                                .collect();
                            for leaf in leaves {
                                let limit = search::Limit { soft: None, hard: None, deep: None, max_evals: side_tries };
                                let seat = leaf.to_act();
                                let found = search::think(&leaf, limit, &mut openings[seat]);
                                rows.push((seat, record(&leaf, game as u32, true, found.score, true)));
                            }
                            if turn >= 4 && only.is_none_or(|last| turn as usize <= last) {
                                rows.push((me, record(&state, game as u32, weak || cut, score, false)));
                            }
                            if let (Some(_), Some(score), None) = (only, thought.score, called) {
                                let red = if me == 0 { score } else { -score };
                                sure = if red >= 450 { sure.max(0) + 1 } else if red <= -450 { sure.min(0) - 1 } else { 0 };
                                if sure.abs() >= 3 {
                                    called = Some(usize::from(sure < 0));
                                }
                            }
                            let commands: Vec<Command> = if cut {
                                thought.commands.iter().copied().filter(|_| rng.unit() < 0.6).collect()
                            } else {
                                thought.commands
                            };
                            for command in commands {
                                state.apply(command);
                            }
                            state.end_turn();
                        }
                        if let (Some(w), Some(called)) = (state.outcome(), called) {
                            stats[3] += u64::from(!matches!(w, Outcome::Win(w) if w == called));
                        }
                        let result = |seat: usize| match state.outcome().or(called.map(Outcome::Win)) {
                            Some(Outcome::Win(w)) => if w == seat { 1i8 } else { -1 },
                            _ => 0,
                        };
                        let n = rows.len();
                        stats[0] += 1;
                        stats[1] += n as u64;
                        stats[2] += u64::from(result(0) == 1);
                        let mut file = out.lock().expect("lock");
                        for (i, (seat, mut row)) in rows.into_iter().enumerate() {
                            row[300] = result(seat) as u8;
                            let left = ((n - i) as u16).to_le_bytes();
                            row[302] = left[0];
                            row[303] = left[1];
                            file.write_all(&row).expect("write");
                        }
                    }
                    stats
                })
                .expect("thread")
        })
        .collect();
    let mut total = [0u64; 4];
    for h in handles {
        let s = h.join().expect("join");
        for i in 0..4 {
            total[i] += s[i];
        }
    }
    out.lock().expect("lock").flush().expect("flush");
    println!("games {} positions {} red wins {} called wrong {}", total[0], total[1], total[2], total[3]);
}
