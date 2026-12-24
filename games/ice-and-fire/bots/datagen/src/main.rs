//! Plays the plan bot against itself in-process, fast and with exploration,
//! and writes one fixed-size record a position (the start of a turn, seen
//! from the side to act, its HQ on cell 0).
//!
//! Usage: datagen OUT SEED SECONDS THREADS [TRIES_LO TRIES_HI]
//!
//! Record, little-endian, 304 bytes: 15 planes of 18 bytes (valid, spots,
//! own me, active me, own them, active them, units me, units them, level 1,
//! 2, 3, towers, mines, the cells each side can take next turn, me first),
//! then gold me, gold them, income me, income them (i16), game turn (u8),
//! seat (u8), the evaluation without its two threats on the HQs (i32), the
//! search's score (i32), the game's number (u32), its result for the side to
//! act (i8: 1, 0, -1), whether the turn played was an exploration (u8), plies
//! left (u16), flags (1 can win now, 2 is threatened, 4 has a score), padding.
#![allow(dead_code, unexpected_cfgs, clippy::all)]

mod actions;
mod cuts;
mod eval;
mod mines;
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

fn opening(rng: &mut Rng) -> Planned {
    let vary = rng.unit() < 0.5;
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

fn record(state: &State, game: u32, explored: bool, score: Option<i64>) -> Vec<u8> {
    let me = state.to_act();
    let t = me == 1;
    let mut out = Vec::with_capacity(304);
    let reach = |seat: usize| {
        let movers = eval::movers_from(state, seat, eval::MARGIN_MOVER_LEVEL);
        ice_and_fire_tactics::eval::margin_and_reach(state, seat, movers).1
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
        reach(me),
        reach(1 - me),
    ] {
        put_bits(&mut out, bits, t);
    }
    for v in [state.gold(me), state.gold(1 - me), state.income(me), state.income(1 - me)] {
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
    out.extend_from_slice(&game.to_le_bytes()); // 288
    out.push(0); // 292: result
    out.push(u8::from(explored));
    out.extend_from_slice(&[0, 0]); // 294: plies left
    out.push(u8::from(win) | u8::from(threat) << 1 | u8::from(score.is_some()) << 2); // 296
    out.resize(304, 0);
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = Arc::new(Mutex::new(std::io::BufWriter::new(
        std::fs::File::create(&args[1]).expect("out"),
    )));
    let seed: u64 = args[2].parse().expect("seed");
    let seconds: f64 = args[3].parse().expect("seconds");
    let threads: usize = args[4].parse().expect("threads");
    let lo: f64 = args.get(5).map_or(60.0, |a| a.parse().expect("lo"));
    let hi: f64 = args.get(6).map_or(500.0, |a| a.parse().expect("hi"));
    let next = Arc::new(AtomicU64::new(0));
    let end = Instant::now() + Duration::from_secs_f64(seconds);
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let (out, next) = (out.clone(), next.clone());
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
                        let mut openings = [opening(&mut rng), opening(&mut rng)];
                        let base: [f64; 2] =
                            std::array::from_fn(|_| lo * (hi / lo).powf(rng.unit()));
                        let mut rows: Vec<(usize, Vec<u8>)> = Vec::new();
                        while state.outcome().is_none() {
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
                            let thought = search::think(&state, limit, &mut openings[me]);
                            if turn >= 4 {
                                rows.push((me, record(&state, game as u32, weak || cut, thought.score)));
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
                        let result = |seat: usize| match state.outcome() {
                            Some(Outcome::Win(w)) => if w == seat { 1i8 } else { -1 },
                            _ => 0,
                        };
                        let n = rows.len();
                        stats[0] += 1;
                        stats[1] += n as u64;
                        stats[2] += u64::from(result(0) == 1);
                        let mut file = out.lock().expect("lock");
                        for (i, (seat, mut row)) in rows.into_iter().enumerate() {
                            row[292] = result(seat) as u8;
                            let left = ((n - i) as u16).to_le_bytes();
                            row[294] = left[0];
                            row[295] = left[1];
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
    println!("games {} positions {} red wins {}", total[0], total[1], total[2]);
}
