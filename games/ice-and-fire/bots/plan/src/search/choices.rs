//! Scratch (E226), the mode `choices`: positions of the bot's own games where it
//! compares plans by short games, with what each game said of its plan, and how
//! the plan does when the game is played out from it several times.
//!
//! ```sh
//! choices --out FILE.csv --seed N --minutes M [--threads T] [--think 1400] [--tries 400] [--games 4]
//! ```
//!
//! A line for each plan: position, turn, seat, whether it was the one played, its
//! commands, its distance to the search's own choice (the first line), its replies searched, its own score, then the scores of the opponent's
//! search and of ours after each round of the short games (empty when not
//! played), the playouts and those won.

use std::cell::RefCell;
use std::io::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use cg_core::rng::Rng;
use ice_and_fire_engine::{League, Outcome, State};
use ice_and_fire_referee as referee;
use ice_and_fire_trainer::record::Record;

use super::{after_turn, net, think_from, Limit, Next};
use crate::analysis::think;
use ice_and_fire_tactics::cut::cuts;
use ice_and_fire_engine::state::possibly_cut;

/// A plan that the short games compared.
pub struct Choice {
    pub end: State,
    /// The position after its worst reply, then after each search of its short game.
    pub leaves: Vec<State>,
    pub commands: usize,
    /// How far it ends from the search's own choice, which comes first.
    pub apart: u32,
    pub replies: usize,
    /// Its own score, then what the two searches of each round said.
    pub scores: Vec<i64>,
    pub played: bool,
}

thread_local! {
    static SEEN: RefCell<Vec<Choice>> = const { RefCell::new(Vec::new()) };
}

pub fn note(choices: Vec<Choice>) {
    SEEN.with(|seen| *seen.borrow_mut() = choices);
}

const FIRST: u64 = 4;
const LAST: u64 = 18;
/// Points at which a search names the winner; two in a row end a playout.
const SURE: i64 = 200;

fn limit(tries: u64) -> Limit {
    Limit {
        soft: None,
        hard: None,
        max_evals: tries,
    }
}

/// Between 0.6 and 1.4 times `tries`, so that no two playouts are the same.
fn about(tries: u64, rng: &mut Rng) -> Limit {
    limit((tries as f64 * (0.6 + 0.8 * rng.unit())) as u64)
}

fn position(tries: u64, rng: &mut Rng) -> Option<State> {
    let map = referee::map::generate(rng.next_u64(), referee::League::Bronze);
    let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
    let from = FIRST + rng.below(LAST - FIRST + 1);
    let side = rng.below(2) as usize;
    while u64::from(state.game_turn()) < from || state.to_act() != side {
        state.play_turn(&think(&state, about(tries, rng)).commands);
        if state.outcome().is_some() {
            return None;
        }
    }
    Some(state)
}

/// What the networks say of `start`, where the opponent of `me` acts, then measures
/// that they are not given: the best cuts of each side at its next turn, with its
/// gold and with 15 more, and simple counts, the opponent's first.
fn measures(start: &State, me: usize) -> String {
    let known = net::known::known(start);
    let mut out = vec![
        net::score(start, me),
        known.margins[0],
        known.margins[1],
        known.cuts[0],
        known.cuts[1],
    ];
    for state in [start.clone(), after_turn(start)] {
        let side = state.to_act();
        let gold = state.gold(side);
        for more in [0, 15] {
            let found = cuts(&state, 7, gold + more, 2);
            let best = found.first();
            out.extend(best.map_or([0; 5], |cut| {
                [cut.score, cut.cells, cut.units, cut.buildings, cut.cost]
            }));
            out.push(found.get(1).map_or(0, |cut| cut.score));
        }
        let units = state.units(side);
        out.extend([
            gold,
            state.income(side),
            i64::from(state.active(side).count()),
            i64::from(units.count()),
            i64::from((units & state.units_of_level(2)).count()),
            i64::from((units & state.units_of_level(3)).count()),
            i64::from((state.towers() & state.owned(side)).count()),
            i64::from((state.mines() & state.owned(side)).count()),
            i64::from(possibly_cut(state.active(side)).count()),
        ]);
    }
    out.iter().map(i64::to_string).collect::<Vec<_>>().join(",")
}

/// The winner of a game that goes on from `state`.
fn winner(mut state: State, tries: u64, rng: &mut Rng) -> Option<usize> {
    let mut sure = None;
    loop {
        match state.outcome() {
            Some(Outcome::Win(winner)) => return Some(winner),
            Some(Outcome::Draw) => return None,
            None => {}
        }
        let me = state.to_act();
        let thought = think(&state, about(tries, rng));
        if let Some(score) = thought.score {
            let named = (score.abs() >= SURE).then(|| if score > 0 { me } else { 1 - me });
            if named.is_some() && named == sure {
                return named;
            }
            sure = named;
        }
        state.play_turn(&thought.commands);
    }
}

/// `--games 0`: the positions after the plans, in the trainer's format, without a
/// game: `start` is 32 times the position's number plus 4 times the plan's place, plus
/// 0 after the plan, 1 after its worst reply, 2 and 3 after its short game's searches.
fn records(number: u64, choices: &[Choice]) -> Vec<u8> {
    let mut out = Vec::new();
    for (place, choice) in choices.iter().enumerate() {
        let start = after_turn(&choice.end);
        for (which, state) in std::iter::once(&start).chain(&choice.leaves).enumerate() {
            if state.outcome().is_some() || which > 3 {
                continue;
            }
            let known = net::known::known(state);
            let score = net::score(state, state.to_act());
            let name = number as u32 * 32 + place as u32 * 4 + which as u32;
            Record::new(state, &known, score, name).write(&mut out);
        }
    }
    out
}

fn rows(number: u64, seed: u64, [whole, tries, games]: [u64; 3]) -> Vec<u8> {
    let mut rng = Rng::new(seed.wrapping_shl(32) | number);
    let Some(state) = position(tries, &mut rng) else {
        return Vec::new();
    };
    note(Vec::new());
    let thought = think_from(&state, limit(whole), &mut Next::new());
    let choices = SEEN.with(RefCell::take);
    // Decided games teach nothing of the choice.
    if choices.len() < 2 || thought.score.is_none_or(|score| score.abs() >= 400) {
        return Vec::new();
    }
    let me = state.to_act();
    if games == 0 {
        return records(number, &choices);
    }
    let mut text = String::new();
    for choice in choices {
        let start = after_turn(&choice.end);
        // The same games by players that think twice as long: what both agree on does
        // not depend on the player.
        let [won, again] = [tries, 2 * tries].map(|tries| {
            (0..games)
                .map(|_| match winner(start.clone(), tries, &mut rng) {
                    Some(winner) => f64::from(u8::from(winner == me)),
                    None => 0.5,
                })
                .sum::<f64>()
        });
        // What a search of the opponent's turn says, short and long.
        let searched = [tries / 2, 5 * tries].map(|tries| {
            let score = think(&start, limit(tries)).score.unwrap_or(0);
            (-score).to_string()
        });
        let mut scores = choice.scores.iter().map(i64::to_string).collect::<Vec<_>>();
        scores.resize(5, String::new());
        text += &format!(
            "{number},{},{me},{},{},{},{},{},{games},{won},{},{again},{}\n",
            state.game_turn(),
            u8::from(choice.played),
            choice.commands,
            choice.apart,
            choice.replies,
            scores.join(","),
            measures(&start, me),
            searched.join(",")
        );
    }
    text.into_bytes()
}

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
    let path = of("--out").ok_or("choices needs --out FILE")?;
    let seed = number("--seed")?.ok_or("choices needs --seed N")? as u64;
    let minutes = number("--minutes")?.ok_or("choices needs --minutes M")?;
    let threads = number("--threads")?.unwrap_or(4.0) as usize;
    let settings = [
        number("--think")?.unwrap_or(1400.0) as u64,
        number("--tries")?.unwrap_or(400.0) as u64,
        number("--games")?.unwrap_or(4.0) as u64,
    ];
    let most = number("--most")?.map_or(u64::MAX, |most| most as u64);
    let end = Instant::now() + Duration::from_secs_f64(minutes * 60.0);
    let file = Mutex::new(std::fs::File::create(&path).map_err(|err| format!("{path}: {err}"))?);
    let positions = AtomicU64::new(0);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            std::thread::Builder::new()
                .stack_size(16 << 20)
                .spawn_scoped(scope, || {
                    net::load();
                    while Instant::now() < end {
                        let position = positions.fetch_add(1, Ordering::Relaxed);
                        if position > most {
                            break;
                        }
                        let text = rows(position, seed, settings);
                        file.lock()
                            .expect("lock")
                            .write_all(&text)
                            .expect("write");
                    }
                })
                .expect("thread");
        }
    });
    Ok(format!("{} positions\n", positions.into_inner()))
}
