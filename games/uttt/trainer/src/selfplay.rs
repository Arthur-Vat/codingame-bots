//! Self-play games between two searches, recording at each searched
//! position what a search longer than a turn's found: its root score and,
//! if wanted, the visits of each move. Side games leave a game by a random
//! move and play on from there.

use cg_core::rng::Rng;
use cg_search::{Budget, Game, Mcts};
use uttt_engine::nnue::Network;
use uttt_engine::search::NnueBoard;
use uttt_engine::{Board, Move, MoveList, Status};
use uttt_policy::{PatternBoard, PatternPolicy, PlayoutPolicy, PolicyBoard};

use crate::data::{GameRecord, Searched};

/// How the first moves of a game are chosen, for variety.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opening {
    /// Legal moves drawn uniformly, without searching; their positions are
    /// not recorded.
    Random,
    /// Searched and recorded as every later move, but drawn at random in
    /// proportion to the root's visits instead of the most visited, as
    /// AlphaZero does; a move that wins the game is still played. The draw
    /// ignores proofs, which searches rarely reach in an opening, so it may
    /// pick a move proven lost.
    Sampled,
}

/// How self-play games are played.
#[derive(Clone, Copy, Debug)]
pub struct SelfPlay {
    /// Search iterations per move.
    pub iterations: u64,
    /// Moves at the start of each game chosen by `opening`.
    pub opening_plies: u32,
    pub opening: Opening,
    /// The temperature of sampled openings: each move is drawn in
    /// proportion to its visits raised to `1 / temperature`, so above 1 the
    /// draw is flatter than the visits and the openings more varied.
    pub opening_temperature: f64,
    /// Drops a game whose first search after the opening expects a score
    /// above this for the side to move, or below 1 minus this: one side
    /// is then nearly sure to win already.
    pub balance: Option<f64>,
    /// The search's exploration constant, as in the bot.
    pub exploration: f64,
    /// Whether the search creates all the children of a node at once and
    /// backs up their minimax value, as the bot does since E018; it needs
    /// `network` to estimate them.
    pub expand_all: bool,
    /// The weight of a child's minimax value in selection, as in the bot
    /// (E020).
    pub minimax_weight: f64,
    /// PUCT as in the bot (E030): the temperature of the priors from the
    /// children's estimates (0 for none) and the weight of their bias.
    pub value_temperature: f64,
    pub prior_weight: f64,
    /// The NNUE that judges the search's new nodes instead of playouts, as
    /// in the bot since E017; it replaces `policy` and `patterns`.
    pub network: Option<&'static Network<256>>,
    /// The playout policy, as in the bot; decisive playouts when `None`.
    pub policy: Option<&'static PlayoutPolicy>,
    /// A pattern policy (E015) for the playouts and, as in the bot, the
    /// order of each node's children; it replaces `policy` when set.
    pub patterns: Option<&'static PatternPolicy>,
    /// Whether to record the visits of each move, which the playout policy
    /// is fitted to; the value network needs only the root's score.
    pub record_visits: bool,
    /// Side games played from each game kept: each leaves the game at one
    /// of its searched positions after the opening, drawn at random, by a
    /// random legal move other than the one played, then plays on as the
    /// game does, with new search trees, recording only the positions after
    /// that move. Two side games may leave by the same move, and then
    /// copy each other, which `fit-nnue` drops. They cover
    /// positions the search judges but would not play into, each with the
    /// result of its own game.
    pub side_games: u32,
}

impl SelfPlay {
    /// The game of [`SelfPlay::play_all`] without its side games, or `None`
    /// if `balance` drops it; for the tests.
    #[cfg(test)]
    pub fn play(&self, seed: u64) -> Option<GameRecord> {
        self.play_all(seed).into_iter().next()
    }

    /// Plays one game from `seed`, then its `side_games`: the game first,
    /// then each side game with at least one recorded position; empty if
    /// `balance` drops the game. Each side keeps its own search tree from
    /// move to move, as the bot does. Positions with a move that wins the
    /// game at once are not recorded: the search plays that move without
    /// searching.
    pub fn play_all(&self, seed: u64) -> Vec<GameRecord> {
        match (self.network, self.patterns, self.policy) {
            (Some(network), _, _) => {
                self.play_as(seed, false, |board| NnueBoard::new(board, network))
            }
            (None, Some(policy), _) => {
                self.play_as(seed, true, |board| PatternBoard { board, policy })
            }
            (None, None, Some(policy)) => {
                self.play_as(seed, false, |board| PolicyBoard { board, policy })
            }
            (None, None, None) => self.play_as(seed, false, |board| board),
        }
    }

    /// Plays one game and its side games, searching `position(board)` at
    /// each move, with the game's priors if `priors`.
    fn play_as<G: Game<Move = Move>>(
        &self,
        seed: u64,
        priors: bool,
        position: impl Fn(Board) -> G,
    ) -> Vec<GameRecord> {
        let mut rng = Rng::new(seed);
        let Some(game) = self.play_from(&[], &mut rng, priors, &position) else {
            return Vec::new();
        };
        // A stream of its own, so that the game is the same with or without
        // side games.
        let mut side = Rng::new(seed ^ SIDE_GAMES);
        let mut games = vec![game];
        for _ in 0..self.side_games {
            if let Some(start) = side_start(&games[0], self.opening_plies, &mut side) {
                let game = self.play_from(&start, &mut side, priors, &position);
                games.extend(game.filter(|game| !game.searched.is_empty()));
            }
        }
        games
    }

    /// Plays a game on from the moves `start` to its end, recording the
    /// positions searched after them; `None` if `balance` drops it, which
    /// cannot happen to a side game, since it starts after the opening. The
    /// searches start with empty trees, so a side game's first searches
    /// reuse nothing of the game's.
    fn play_from<G: Game<Move = Move>>(
        &self,
        start: &[Move],
        rng: &mut Rng,
        priors: bool,
        position: &impl Fn(Board) -> G,
    ) -> Option<GameRecord> {
        let mut searches = [
            Mcts::new(self.exploration, rng.next_u64()),
            Mcts::new(self.exploration, rng.next_u64()),
        ];
        for search in &mut searches {
            search.priors = priors;
            search.expand_all = self.expand_all;
            search.minimax_weight = self.minimax_weight;
            search.value_temperature = self.value_temperature;
            search.prior_weight = self.prior_weight;
        }
        let mut board = Board::new();
        for &mv in start {
            board.play(mv);
        }
        let mut record = GameRecord {
            moves: start.to_vec(),
            searched: Vec::new(),
        };
        let mut moves = Vec::new();
        while board.status() == Status::Ongoing {
            let ply = record.moves.len();
            let opening = ply < self.opening_plies as usize;
            let mv = if opening && self.opening == Opening::Random {
                board.random_move(rng)
            } else {
                let root = position(board);
                root.legal_moves(&mut moves);
                let search = &mut searches[board.to_move()];
                let result = search.search(&root, &moves, Budget::Iterations(self.iterations));
                if let Some(balance) = self.balance {
                    let score = result.expected_score;
                    let first = ply == self.opening_plies as usize;
                    if first && result.iterations > 0 && (score > balance || score < 1.0 - balance)
                    {
                        return None;
                    }
                }
                let mv = if opening && result.iterations > 0 {
                    sample(search.root_visits(), self.opening_temperature, rng)
                        .unwrap_or(result.best)
                } else {
                    result.best
                };
                if board.game_winning_move().is_none() && result.iterations > 0 {
                    record.searched.push(Searched {
                        ply: record.moves.len() as u8,
                        score: Some(result.expected_score as f32),
                        visits: if self.record_visits {
                            search.root_visits().collect()
                        } else {
                            Vec::new()
                        },
                    });
                }
                mv
            };
            record.moves.push(mv);
            board.play(mv);
        }
        Some(record)
    }
}

/// Mixed into a game's seed for its side games' random stream.
const SIDE_GAMES: u64 = 0x5eed_51de_9a3e_5000;

/// The moves a side game of `game` starts from: the game's moves up to one
/// of its searched positions from ply `opening_plies` on, drawn uniformly,
/// then a legal move drawn uniformly among the others than the one the game
/// played there. `None` when the game has no such position with two legal
/// moves or more.
fn side_start(game: &GameRecord, opening_plies: u32, rng: &mut Rng) -> Option<Vec<Move>> {
    let mut legal = MoveList::new();
    let choices: Vec<(Board, u8)> = game
        .positions()
        .filter(|(board, searched)| {
            board.legal_moves(&mut legal);
            u32::from(searched.ply) >= opening_plies && legal.len() > 1
        })
        .map(|(board, searched)| (board, searched.ply))
        .collect();
    let &(board, ply) = rng.pick(&choices)?;
    let ply = usize::from(ply);
    board.legal_moves(&mut legal);
    let others: Vec<Move> = legal
        .iter()
        .copied()
        .filter(|&mv| mv != game.moves[ply])
        .collect();
    let mut start = game.moves[..ply].to_vec();
    start.push(*rng.pick(&others)?);
    Some(start)
}

/// A move drawn in proportion to its visits raised to `1 / temperature`,
/// or `None` without visits. At temperature 1, the draw is exact, on
/// integers.
fn sample(
    visits: impl Iterator<Item = (Move, u32)>,
    temperature: f64,
    rng: &mut Rng,
) -> Option<Move> {
    let visits: Vec<(Move, u32)> = visits.filter(|&(_, n)| n > 0).collect();
    if temperature != 1.0 {
        // Relative to the most visited, so that a temperature below 1
        // cannot overflow.
        let most = f64::from(visits.iter().map(|&(_, n)| n).max().unwrap_or(1));
        let weights: Vec<f64> = visits
            .iter()
            .map(|&(_, n)| (f64::from(n) / most).powf(1.0 / temperature))
            .collect();
        let mut left = rng.unit() * weights.iter().sum::<f64>();
        for (&(mv, _), weight) in visits.iter().zip(&weights) {
            if left < *weight {
                return Some(mv);
            }
            left -= weight;
        }
        // Rounding may leave a sliver past the last weight.
        return visits.last().map(|&(mv, _)| mv);
    }
    let total: u64 = visits.iter().map(|&(_, n)| u64::from(n)).sum();
    if total == 0 {
        return None;
    }
    let mut left = rng.below(total);
    for (mv, n) in visits {
        if left < u64::from(n) {
            return Some(mv);
        }
        left -= u64::from(n);
    }
    unreachable!("the draw is below the total")
}

/// Whether `selfplay` starts another game: not once `games` are played, nor
/// once `elapsed_seconds` has reached `limit_seconds`. Checked before each
/// game, so a limit shorter than one game still plays one, and a game
/// started always finishes.
pub fn starts_game(
    played: u32,
    games: u32,
    elapsed_seconds: f64,
    limit_seconds: Option<u64>,
) -> bool {
    played < games && limit_seconds.is_none_or(|limit| elapsed_seconds < limit as f64)
}

/// A progress line of `selfplay`, such as `10,800 of 25,000 games (43%),
/// 528,079 positions, 5,649 s`; with a time limit, how far through the time
/// it is instead of the share of games, such as `10,800 games, 528,079
/// positions, 5,649 of 12,000 s`.
pub fn progress(
    played: u32,
    games: u32,
    positions: usize,
    seconds: f64,
    limit_seconds: Option<u64>,
) -> String {
    match limit_seconds {
        Some(limit) => format!(
            "{} games, {} positions, {} of {} s",
            thousands(u64::from(played)),
            thousands(positions as u64),
            thousands(seconds.round() as u64),
            thousands(limit)
        ),
        None => format!(
            "{} of {} games ({:.0}%), {} positions, {} s",
            thousands(u64::from(played)),
            thousands(u64::from(games)),
            100.0 * f64::from(played) / f64::from(games.max(1)),
            thousands(positions as u64),
            thousands(seconds.round() as u64)
        ),
    }
}

/// `value` with a comma between each group of three digits.
pub fn thousands(value: u64) -> String {
    let digits = value.to_string();
    let mut grouped = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

/// Reads the playout weights from Rust source written by `uttt-trainer
/// fit-policy`, such as `games/uttt/training/class_weights.rs`.
pub fn read_policy_weights(source: &str) -> Result<[u32; uttt_policy::CLASSES], String> {
    let start = source
        .find("PLAYOUT_WEIGHTS")
        .and_then(|at| source[at..].find("= [").map(|offset| at + offset + 3))
        .ok_or("no `PLAYOUT_WEIGHTS = [` in the source")?;
    let end = source[start..]
        .find(']')
        .ok_or("the weights' list does not end")?;
    let weights = source[start..start + end]
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(|item| {
            item.parse::<u32>()
                .map_err(|err| format!("{item:?}: {err}"))
        })
        .collect::<Result<Vec<u32>, String>>()?;
    let count = weights.len();
    weights
        .try_into()
        .map_err(|_| format!("{count} weights instead of {}", uttt_policy::CLASSES))
}

/// The text between the quotes of the constant `name` in Rust source,
/// as written.
fn read_constant(source: &str, name: &str) -> Option<String> {
    let start = source
        .find(&format!("{name}: &str"))
        .and_then(|at| source[at..].find('"').map(|offset| at + offset + 1))?;
    let end = source[start..].find('"')?;
    Some(source[start..start + end].to_string())
}

/// Reads a pattern policy from Rust source written by `uttt-trainer
/// fit-patterns`, such as `games/uttt/training/pattern_weights.rs`: the packed
/// weights of `PATTERN_PACKED` or, in older files and releases, the base64
/// characters of `PATTERN_TEXT`. The policy draws every move of a playout.
/// The packed characters are read as they are: some of them are white space
/// to Unicode.
pub fn read_pattern_policy(source: &str) -> Result<PatternPolicy, String> {
    if let Some(packed) = read_constant(source, "PATTERN_PACKED") {
        let bytes = cg_pack::unpack(&packed).ok_or("the packed weights do not unpack")?;
        PatternPolicy::decode_packed(&bytes)
    } else if let Some(text) = read_constant(source, "PATTERN_TEXT") {
        // Base64 characters only: no line continuations or white space.
        let text: String = text
            .chars()
            .filter(|c| !c.is_whitespace() && *c != '\\')
            .collect();
        PatternPolicy::decode(&text)
    } else {
        Err("no `PATTERN_PACKED: &str` or `PATTERN_TEXT: &str` in the source".to_string())
    }
}

/// Reads the NNUE of `uttt_engine::nnue`, width 256, from Rust source
/// written by `uttt-trainer fit-nnue`, such as
/// `games/uttt/bots/mcts/src/nnue_weights.rs` (the bot's), or from a
/// release: the packed characters of `NNUE_WEIGHTS`, compressed
/// (`cg_pack::unpack_compressed`) or, in the releases before the
/// compression, only packed (`cg_pack::unpack`).
pub fn read_network(source: &str) -> Result<Network<256>, String> {
    let packed =
        read_constant(source, "NNUE_WEIGHTS").ok_or("no `NNUE_WEIGHTS: &str` in the source")?;
    let bytes = cg_pack::unpack_compressed(&packed)
        .filter(|bytes| Network::<256>::from_bytes(bytes).is_ok())
        .or_else(|| cg_pack::unpack(&packed))
        .ok_or("the packed weights do not unpack")?;
    Network::<256>::from_bytes(&bytes).map_err(|err| format!("not a network of width 256: {err}"))
}

#[cfg(test)]
mod tests;
