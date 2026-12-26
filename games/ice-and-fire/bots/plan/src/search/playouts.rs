//! The mode `playouts`: positions of the bot's own games for the training of
//! its networks (`ice-and-fire-trainer`, `games/ice-and-fire/guides/training.md`).
//!
//! ```sh
//! cargo +1.90.0 run --release -p ice-and-fire-bot-plan --features analysis -- \
//!   playouts --out FILE.bin --seed N --minutes M [--threads T] [--tries 150] [--sure 200] \
//!   [--starts BANK [--share 50]] [--leaves 1]
//! ```
//!
//! On a map of its own, the bot plays both sides up to a turn drawn from 1 to
//! [`LAST`]. There, a search draws up to [`STARTS`] of the positions it looks
//! at: half the time any of them, half the time those that its best plans
//! lead to, so that the network learns the positions that searches score, not
//! only those that games reach. Each is played out, both sides thinking
//! `--tries` tries a turn, more or less. Its positions, up to [`WINDOW`]
//! turns after the start, are written with the score of their search and the result
//! of the playout. A playout ends when both sides' searches name the same
//! winner by `--sure` points, one turn after the other.
//!
//! With `--starts`, `--share` games in a hundred do not begin on a map: the
//! search that draws the starts is that of a position of this bank
//! ([`crate::analysis`]), of turns 1 to [`LAST`], for example from games of
//! CodinGame.
//!
//! With `--leaves 1`, nothing is played out: the bot plays whole games, and
//! each search leaves [`GROUP`] of the positions it asked the score of, without
//! a score or a result ([`flag::LEAF`]): networks already trained say what they
//! are worth. They are what a network is asked in a game, most of them after
//! plans that no game follows.

use std::cell::RefCell;
use std::io::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use cg_core::rng::Rng;
use ice_and_fire_engine::{League, Outcome, State};
use ice_and_fire_referee as referee;
use ice_and_fire_trainer::record::{flag, Record, GROUP};

use super::{after_turn, net, then_reply, Limit, Reply};
use crate::analysis::think;

/// The last turn a start is drawn from; half the starts are of turns 1 to 6.
const LAST: u64 = 16;
/// The starts drawn from one search.
const STARTS: usize = 3;
/// The turns after a start whose positions are written, besides its own.
const WINDOW: u32 = 12;
/// The tries of the searches whose best plans are drawn from.
const CLOSE_TRIES: u64 = 600;
/// A plan this many points off the best so far, below or above, is drawn half
/// as often as one that equals it.
const CLOSE: f64 = 30.0;
/// The room a thread needs for the deepest search.
const STACK: usize = 16 << 20;

/// The leaves drawn from a search.
struct Draw {
    rng: Rng,
    /// Whether only the leaves of the plans near the best are drawn.
    close: bool,
    /// Each with the weight of all the leaves offered to it.
    kept: [(f64, Option<State>); STARTS],
}

thread_local! {
    /// The draw in progress in this thread, if any.
    static DRAW: RefCell<Option<Draw>> = const { RefCell::new(None) };
}

impl Draw {
    /// Offers a leaf of this weight to each of the starts.
    fn offer(&mut self, weight: f64, leaf: impl Fn() -> State) {
        for (sum, kept) in &mut self.kept {
            *sum += weight;
            if self.rng.unit() * *sum < weight {
                *kept = Some(leaf());
            }
        }
    }
}

/// The leaves drawn from a search, each as likely as any other, for `--leaves`.
struct Sample {
    rng: Rng,
    /// How many leaves the search has asked the score of.
    seen: u64,
    kept: Vec<State>,
}

/// The leaves drawn from a search, some of which an HQ taken decides.
const DRAWN: usize = 2 * GROUP;

thread_local! {
    /// The sample in progress in this thread, if any.
    static SAMPLE: RefCell<Option<Sample>> = const { RefCell::new(None) };
}

impl Sample {
    /// Vitter's algorithm R (1985).
    fn offer(&mut self, leaf: &State) {
        self.seen += 1;
        if self.kept.len() < DRAWN {
            self.kept.push(leaf.clone());
            return;
        }
        let at = self.rng.below(self.seen) as usize;
        if at < DRAWN {
            self.kept[at] = leaf.clone();
        }
    }
}

/// A leaf that the search asks the score of.
pub fn see(leaf: &State) {
    SAMPLE.with(|sample| {
        if let Some(sample) = sample.borrow_mut().as_mut() {
            sample.offer(leaf);
        }
    });
    DRAW.with(|draw| match draw.borrow_mut().as_mut() {
        Some(draw) if !draw.close => draw.offer(1.0, || leaf.clone()),
        _ => {}
    });
}

/// A plan of `me` whose state is `end` before its turn ends, worth `worst` after the worst of
/// the replies of `memory` when the score to beat is `bound`.
pub(super) fn offer(end: &State, memory: &[Reply], me: usize, worst: i64, bound: i64) {
    // Out of the cell while the leaves are scored again.
    let Some(mut draw) = DRAW.with(RefCell::take) else {
        return;
    };
    if draw.close {
        let off = if bound < -1_000_000 {
            0
        } else {
            worst.saturating_sub(bound)
        };
        let off = off.clamp(-10_000, 10_000) as f64 / CLOSE;
        draw.offer(1.0 / (1.0 + off * off), || {
            let turn = after_turn(end);
            let leaves = memory
                .iter()
                .map(|reply| then_reply(&turn, &reply.commands));
            let worst = leaves.min_by_key(|leaf| net::score(leaf, me));
            worst.unwrap_or(turn)
        });
    }
    DRAW.with(|cell| *cell.borrow_mut() = Some(draw));
}

/// How to make the playouts.
struct Settings {
    seed: u64,
    tries: u64,
    sure: i64,
    /// Positions to begin from, and how many games in a hundred do.
    bank: Vec<State>,
    share: u64,
}

/// A search of `tries` tries, with no time limit.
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

/// The positions of turns 1 to [`LAST`] of a bank, not over yet.
fn read_starts(text: &str) -> Result<Vec<State>, String> {
    let mut states = Vec::new();
    for position in crate::analysis::read_bank(text)? {
        if (1..=LAST).contains(&u64::from(position.game_turn)) {
            let state = position
                .state()
                .map_err(|err| format!("{}: {err}", position.name))?;
            if state.outcome().is_none() {
                states.push(state);
            }
        }
    }
    if states.is_empty() {
        return Err(format!("no position of turns 1 to {LAST}"));
    }
    Ok(states)
}

/// A position that the bot reaches on a new map by playing both sides, or
/// none if the game ends before.
fn from_map(settings: &Settings, rng: &mut Rng) -> Option<State> {
    let map = referee::map::generate(rng.next_u64(), referee::League::Bronze);
    let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
    let from = if rng.below(2) == 0 {
        1 + rng.below(6)
    } else {
        7 + rng.below(LAST - 6)
    };
    let side = rng.below(2) as usize;
    // Three games in ten begin with worse turns, for other lines of play.
    let loose = rng.below(10) < 3;
    while u64::from(state.game_turn()) < from || state.to_act() != side {
        let early = loose && state.game_turn() <= 3;
        let tries = if early { 20 } else { settings.tries };
        state.play_turn(&think(&state, about(tries, rng)).commands);
        if state.outcome().is_some() {
            return None;
        }
    }
    Some(state)
}

/// Up to [`STARTS`] positions to play out.
fn starts(settings: &Settings, rng: &mut Rng) -> Vec<State> {
    let banked = !settings.bank.is_empty() && rng.below(100) < settings.share;
    let state = if banked {
        settings.bank[rng.below(settings.bank.len() as u64) as usize].clone()
    } else {
        let Some(state) = from_map(settings, rng) else {
            return Vec::new();
        };
        state
    };
    let close = rng.below(2) == 0;
    let draw = Draw {
        rng: Rng::new(rng.next_u64()),
        close,
        kept: [const { (0.0, None) }; STARTS],
    };
    DRAW.with(|cell| *cell.borrow_mut() = Some(draw));
    let tries = if close {
        limit(CLOSE_TRIES)
    } else {
        about(settings.tries, rng)
    };
    think(&state, tries);
    let drawn = DRAW.with(RefCell::take);
    let kept = drawn.into_iter().flat_map(|draw| draw.kept);
    kept.filter_map(|(_, leaf)| leaf)
        .filter(|leaf| leaf.outcome().is_none())
        .collect()
}

/// Plays `state` out and returns its records.
fn play_out(settings: &Settings, mut state: State, start: u32, rng: &mut Rng) -> Vec<Record> {
    let last = state.game_turn() + WINDOW;
    let mut rows: Vec<(usize, Record)> = Vec::new();
    // The winner named by the last search, if it was sure.
    let mut sure = None;
    let winner = loop {
        match state.outcome() {
            Some(Outcome::Win(winner)) => break Some(winner),
            Some(Outcome::Draw) => break None,
            None => {}
        }
        let me = state.to_act();
        let thought = think(&state, about(settings.tries, rng));
        if let Some(score) = thought.score {
            if state.game_turn() <= last {
                let known = net::known::known(&state);
                rows.push((me, Record::new(&state, &known, score, start)));
            }
            let named = (score.abs() >= settings.sure).then(|| if score > 0 { me } else { 1 - me });
            if named.is_some() && named == sure {
                break named;
            }
            sure = named;
        }
        state.play_turn(&thought.commands);
    };
    for (me, record) in &mut rows {
        record.result = winner.map_or(0, |winner| if winner == *me { 1 } else { -1 });
    }
    rows.into_iter().map(|(_, record)| record).collect()
}

/// The records of the leaves of every search of a game of the bot against
/// itself on a new map; the searches are numbered from `first` on.
fn leaves(settings: &Settings, first: u32, rng: &mut Rng) -> Vec<Record> {
    let map = referee::map::generate(rng.next_u64(), referee::League::Bronze);
    let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
    // As in `from_map`.
    let loose = rng.below(10) < 3;
    let mut records = Vec::new();
    let mut sure = None;
    for number in first.. {
        if state.outcome().is_some() {
            break;
        }
        let sample = Sample {
            rng: Rng::new(rng.next_u64()),
            seen: 0,
            kept: Vec::new(),
        };
        SAMPLE.with(|cell| *cell.borrow_mut() = Some(sample));
        let early = loose && state.game_turn() <= 3;
        let tries = if early { 20 } else { settings.tries };
        let thought = think(&state, about(tries, rng));
        let kept = SAMPLE.with(RefCell::take).map_or(Vec::new(), |s| s.kept);
        let group: Vec<Record> = kept
            .iter()
            .map(|leaf| Record::new(leaf, &net::known::known(leaf), 0, number))
            .filter(|record| !record.decided())
            .map(|mut record| {
                record.flags |= flag::LEAF;
                record
            })
            .take(GROUP)
            .collect();
        if group.len() == GROUP {
            records.extend(group);
        }
        // Over as a playout is.
        let me = state.to_act();
        let named = thought
            .score
            .filter(|score| score.abs() >= settings.sure)
            .map(|score| if score > 0 { me } else { 1 - me });
        if named.is_some() && named == sure {
            break;
        }
        sure = named;
        state.play_turn(&thought.commands);
    }
    records
}

/// Runs the mode with its arguments; returns its report.
pub fn run(args: &[String]) -> Result<String, String> {
    let mut out = None;
    let mut seed = None;
    let mut minutes = None;
    let mut threads = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    let (mut tries, mut sure) = (150u64, 200i64);
    let (mut bank, mut share) = (Vec::new(), 50u64);
    let mut of_leaves = false;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let value = args.next().ok_or_else(|| format!("{arg} needs a value"))?;
        let bad = || format!("bad {arg}");
        match arg.as_str() {
            "--out" => out = Some(value.clone()),
            "--seed" => seed = Some(value.parse::<u64>().map_err(|_| bad())?),
            "--minutes" => minutes = Some(value.parse::<f64>().map_err(|_| bad())?),
            "--threads" => threads = value.parse::<usize>().map_err(|_| bad())?.max(1),
            "--tries" => tries = value.parse::<u64>().map_err(|_| bad())?.max(1),
            "--sure" => sure = value.parse::<i64>().map_err(|_| bad())?.max(1),
            "--starts" => {
                let text = std::fs::read_to_string(value).map_err(|err| format!("{value}: {err}"));
                bank = read_starts(&text?).map_err(|err| format!("{value}: {err}"))?;
            }
            "--share" => {
                share = value.parse::<u64>().map_err(|_| bad())?;
                if share > 100 {
                    return Err(bad());
                }
            }
            "--leaves" => of_leaves = value.parse::<u8>().map_err(|_| bad())? != 0,
            other => return Err(format!("unknown argument {other}")),
        }
    }
    let path = out.ok_or("playouts needs --out FILE")?;
    let seed = seed.ok_or("playouts needs --seed N")?;
    let minutes = minutes.ok_or("playouts needs --minutes M")?;
    let settings = Settings {
        seed,
        tries,
        sure,
        bank,
        share,
    };
    let end = Instant::now() + Duration::from_secs_f64(minutes * 60.0);
    let file = std::fs::File::create(&path).map_err(|err| format!("{path}: {err}"))?;
    let file = Mutex::new(file);
    let (games, played) = (AtomicU64::new(0), AtomicU64::new(0));
    let work = || -> Result<u64, String> {
        let mut written = 0;
        while Instant::now() < end {
            let game = games.fetch_add(1, Ordering::Relaxed);
            let mut rng = Rng::new(settings.seed.wrapping_shl(32) | game);
            let mut bytes = Vec::new();
            if of_leaves {
                // A game has 200 searches at most.
                for record in leaves(&settings, (game as u32) << 8, &mut rng) {
                    record.write(&mut bytes);
                    written += 1;
                }
                let mut file = file.lock().map_err(|_| "a thread panicked")?;
                file.write_all(&bytes)
                    .map_err(|err| format!("{path}: {err}"))?;
                continue;
            }
            for start in starts(&settings, &mut rng) {
                played.fetch_add(1, Ordering::Relaxed);
                // One number for the starts of a search, which are alike.
                for record in play_out(&settings, start, game as u32, &mut rng) {
                    record.write(&mut bytes);
                    written += 1;
                }
            }
            let mut file = file.lock().map_err(|_| "a thread panicked")?;
            // Unbuffered, so that a run stopped early keeps its whole games.
            file.write_all(&bytes)
                .map_err(|err| format!("{path}: {err}"))?;
        }
        Ok(written)
    };
    let mut positions = 0;
    std::thread::scope(|scope| -> Result<(), String> {
        let spawn = |_| {
            std::thread::Builder::new()
                .stack_size(STACK)
                .spawn_scoped(scope, work)
        };
        let handles: Vec<_> = (0..threads).map(spawn).collect();
        for handle in handles {
            let handle = handle.map_err(|err| err.to_string())?;
            positions += handle.join().map_err(|_| "a thread panicked")??;
        }
        Ok(())
    })?;
    let (games, played) = (games.into_inner(), played.into_inner());
    Ok(format!(
        "{games} games, {played} playouts, {positions} positions\n"
    ))
}

#[cfg(test)]
mod tests;
