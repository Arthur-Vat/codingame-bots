//! Many matches between two bots, in parallel, in seat-swapped pairs.
//!
//! Each pair plays one game seed twice, once with each bot in seat 0. This
//! cancels the advantage of moving first and the luck of the seed, including
//! the opening the referee imposes.

use std::ops::Range;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use cg_core::rng::Rng;
use serde::{Deserialize, Serialize};

use crate::referee::{GameSetup, RefereeFactory};
use crate::runner::{run_match, ArenaError, BotSpec, MatchOptions, MatchRecord};

/// What to play.
#[derive(Clone, Debug)]
pub struct Tournament {
    /// The two bots. Results are reported from the first one's point of view.
    pub bots: [BotSpec; 2],
    /// Number of seat-swapped pairs; twice as many games are played.
    pub pairs: u32,
    /// Seed from which every game seed is derived.
    pub seed: u64,
    /// Moves the referee imposes at the start of each game (see
    /// [`GameSetup::opening_plies`]).
    pub opening_plies: u32,
    /// Matches played at the same time.
    pub jobs: usize,
    pub options: MatchOptions,
}

/// One game of a tournament; also the line of a `--out` file read back.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GameRecord {
    pub pair: u32,
    /// False when the first bot sits in seat 0, true in the other game of the pair.
    pub swapped: bool,
    #[serde(flatten)]
    pub game: MatchRecord,
}

/// The seed of every game in pair `pair`.
pub fn pair_seed(tournament_seed: u64, pair: u32) -> u64 {
    Rng::new(tournament_seed ^ (u64::from(pair) << 32 | 0x5EED)).next_u64()
}

/// The seed of the tournament that shard `shard` plays in an SPRT split over
/// several runners (ADR 0049, decision 1): a function of the SPRT's seed and
/// the shard, so that no two runners play the same games. The pairs of the
/// shard's tournament then differ from every other shard's.
pub fn shard_seed(seed: u64, shard: u16) -> u64 {
    Rng::new(seed ^ (u64::from(shard) << 48 | 0xB10C)).next_u64()
}

/// Whether to keep playing, as decided after each game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flow {
    Continue,
    /// Start no new game. Games already running finish but are not reported.
    Stop,
}

/// The next pair a tournament plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NextPair {
    Pair(u32),
    /// None yet: ask again a little later.
    Wait,
    /// None ever again.
    End,
}

/// Where a tournament takes its pairs from, asked by its workers in turn.
/// It never blocks: it answers [`NextPair::Wait`] instead.
pub trait PairSource: Send {
    fn next_pair(&mut self) -> NextPair;
}

/// A fixed range of pairs.
impl PairSource for Range<u32> {
    fn next_pair(&mut self) -> NextPair {
        self.next().map_or(NextPair::End, NextPair::Pair)
    }
}

/// Ranges of pairs that arrive while the tournament plays, until the sender
/// is dropped (`match --pairs-from-stdin`, ADR 0073).
pub struct ArrivingPairs {
    ranges: Receiver<Range<u32>>,
    current: Range<u32>,
}

impl ArrivingPairs {
    pub fn new(ranges: Receiver<Range<u32>>) -> ArrivingPairs {
        ArrivingPairs {
            ranges,
            current: 0..0,
        }
    }
}

impl PairSource for ArrivingPairs {
    fn next_pair(&mut self) -> NextPair {
        loop {
            if let Some(pair) = self.current.next() {
                return NextPair::Pair(pair);
            }
            match self.ranges.try_recv() {
                Ok(range) => self.current = range,
                Err(TryRecvError::Empty) => return NextPair::Wait,
                Err(TryRecvError::Disconnected) => return NextPair::End,
            }
        }
    }
}

/// The games of a source's pairs, in order: each pair's two games one after
/// the other.
struct Games<S> {
    pairs: S,
    /// The pair whose second game is not handed out yet.
    second: Option<u32>,
}

impl<S: PairSource> Games<S> {
    /// The next pair, and whether it is its second game (seats swapped).
    fn next_game(&mut self) -> (NextPair, bool) {
        if let Some(pair) = self.second.take() {
            return (NextPair::Pair(pair), true);
        }
        let next = self.pairs.next_pair();
        if let NextPair::Pair(pair) = next {
            self.second = Some(pair);
        }
        (next, false)
    }
}

/// How long a worker without a game waits before it asks again.
const IDLE: Duration = Duration::from_millis(20);

/// Plays the tournament, calling `on_game` from the calling thread as games
/// finish, in completion order, until all games are played or `on_game`
/// returns [`Flow::Stop`]. `new_referee` builds each game.
///
/// Stops at the first match that cannot be played (for example a bot that
/// cannot be started) and returns that error.
pub fn run<F: RefereeFactory>(
    tournament: &Tournament,
    new_referee: &F,
    on_game: impl FnMut(&GameRecord) -> Flow,
) -> Result<(), ArenaError> {
    run_pairs(tournament, 0..tournament.pairs, new_referee, on_game)
}

/// [`run`] on the pairs of `pairs` instead of the first
/// [`Tournament::pairs`]. A pair's games depend on its number and the
/// tournament's seed only, not on when or with which others it is played.
pub fn run_pairs<F: RefereeFactory>(
    tournament: &Tournament,
    pairs: impl PairSource,
    new_referee: &F,
    mut on_game: impl FnMut(&GameRecord) -> Flow,
) -> Result<(), ArenaError> {
    let games = Mutex::new(Games {
        pairs,
        second: None,
    });
    let stop = AtomicBool::new(false);
    let (sender, results) = mpsc::channel();
    let mut first_error = None;

    thread::scope(|scope| {
        for _ in 0..tournament.jobs.max(1) {
            let sender = sender.clone();
            let (games, stop) = (&games, &stop);
            scope.spawn(move || {
                while !stop.load(Ordering::Relaxed) {
                    let next = games.lock().expect("no worker panics").next_game();
                    let (pair, swapped) = match next {
                        (NextPair::Pair(pair), swapped) => (pair, swapped),
                        (NextPair::Wait, _) => {
                            thread::sleep(IDLE);
                            continue;
                        }
                        (NextPair::End, _) => break,
                    };
                    let result = play_game(tournament, new_referee, pair, swapped);
                    if result.is_err() {
                        stop.store(true, Ordering::Relaxed);
                    }
                    if sender.send(result).is_err() {
                        break;
                    }
                }
            });
        }
        drop(sender);
        let mut stopped = false;
        for result in results {
            match result {
                Ok(_) if stopped => {}
                Ok(record) => {
                    if on_game(&record) == Flow::Stop {
                        stopped = true;
                        stop.store(true, Ordering::Relaxed);
                    }
                }
                Err(error) => {
                    first_error.get_or_insert(error);
                }
            }
        }
    });
    first_error.map_or(Ok(()), Err)
}

fn play_game<F: RefereeFactory>(
    tournament: &Tournament,
    new_referee: &F,
    pair: u32,
    swapped: bool,
) -> Result<GameRecord, ArenaError> {
    let seed = pair_seed(tournament.seed, pair);
    let [first, second] = &tournament.bots;
    let bots = if swapped {
        [second, first]
    } else {
        [first, second]
    };
    let mut referee = new_referee(&GameSetup {
        seed,
        opening_plies: tournament.opening_plies,
    });
    let game = run_match(referee.as_mut(), bots, seed, &tournament.options)?;
    Ok(GameRecord {
        pair,
        swapped,
        game,
    })
}

#[cfg(all(test, unix))]
mod tests;
