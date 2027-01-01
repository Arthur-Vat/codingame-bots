//! Scratch (E228): how often the side to act can take the HQ now, by what, and does.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use cg_core::rng::Rng;
use ice_and_fire_engine::{Bits, Command, League, Outcome, State, HQ};
use ice_and_fire_referee as referee;
use ice_and_fire_tactics::chain::chain_to;
use ice_and_fire_tactics::eval::can_take_hq_now;

use super::{apply_all, think_from, xy, Limit, Next};

/// A unit's step, then a chain of trainings, that takes the HQ now.
pub fn stepped(state: &State) -> Option<Vec<Command>> {
    let me = state.to_act();
    let enter = state.enterable_by_level(me);
    for from in state.movable_units().iter() {
        let (id, level) = state.unit_at(from)?;
        for to in (Bits::cell(from).neighbours() & enter[usize::from(level) - 1]).iter() {
            let (x, y) = xy(to);
            let step = Command::Move { id, x, y };
            let mut after = state.clone();
            if !after.apply(step) {
                continue;
            }
            if let Some(chain) = chain_to(&after, HQ[1 - me], after.gold(me)) {
                if apply_all(&mut after, &chain.commands)
                    && after.outcome() == Some(Outcome::Win(me))
                {
                    let mut all = vec![step];
                    all.extend(chain.commands);
                    return Some(all);
                }
            }
        }
    }
    None
}

/// `kills --seed N --minutes M [--threads T]`
pub fn run(args: &[String]) -> Result<String, String> {
    let number = |name: &str, or: f64| {
        let at = args.iter().position(|arg| arg == name);
        at.map_or(Ok(or), |at| args[at + 1].parse::<f64>())
            .map_err(|_| format!("bad {name}"))
    };
    let (seed, minutes) = (number("--seed", 1.0)? as u64, number("--minutes", 1.0)?);
    let threads = number("--threads", 1.0)? as usize;
    let scale = cg_core::time::time_scale();
    let end = Instant::now() + Duration::from_secs_f64(60.0 * minutes);
    let games = AtomicU64::new(0);
    // By kind (none, plain, stepped, said but not found): turns, taken, won.
    let table = Mutex::new([[0u64; 3]; 4]);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                crate::net::load();
                while Instant::now() < end {
                    let number = games.fetch_add(1, Ordering::Relaxed);
                    let mut rng = Rng::new(seed.wrapping_shl(32) | number);
                    let map = referee::map::generate(rng.next_u64(), referee::League::Bronze);
                    let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
                    let mut next = [Next::new(), Next::new()];
                    let mut seen = Vec::new();
                    while state.outcome().is_none() {
                        let me = state.to_act();
                        // Whether a chain alone does, a step first, or a step first that
                        // the quick test does not see.
                        let plain = chain_to(&state, HQ[1 - me], state.gold(me)).is_some();
                        let kind = match (plain, stepped(&state).is_some()) {
                            (true, _) => 1,
                            (false, false) => 0,
                            _ if can_take_hq_now(&state, me) => 2,
                            _ => 3,
                        };
                        let now = Instant::now();
                        let ms = if state.game_turn() == 1 { 300.0 } else { 56.0 };
                        let budget = Duration::from_secs_f64(ms / 1000.0 * scale);
                        let limit = Limit {
                            soft: Some(now + budget.mul_f64(crate::search::SOFT_SHARE)),
                            hard: Some(now + budget),
                            max_evals: u64::MAX,
                        };
                        let commands = think_from(&state, limit, &mut next[me]).commands;
                        state.play_turn(&commands);
                        let taken = state.outcome() == Some(Outcome::Win(me));
                        seen.push((kind, me, taken));
                    }
                    let winner = state.outcome();
                    let mut table = table.lock().expect("lock");
                    for (kind, me, taken) in seen {
                        table[kind][0] += 1;
                        table[kind][1] += u64::from(taken);
                        table[kind][2] += u64::from(winner == Some(Outcome::Win(me)));
                    }
                }
            });
        }
    });
    let table = table.into_inner().expect("lock");
    Ok(format!(
        "{} games; turns, taken, won: none {:?}, plain {:?}, stepped {:?}, not foretold {:?}\n",
        games.into_inner(),
        table[0],
        table[1],
        table[2],
        table[3]
    ))
}
