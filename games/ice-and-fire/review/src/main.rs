//! `ice-and-fire-review`: turns recorded games into review files, and
//! summarizes a reviewed batch (`cg_review`).
//!
//! ```sh
//! ice-and-fire-review games --out DIR [--text DIR] GAME.json...
//! ice-and-fire-review summary DIR > DIR/summary-data.md
//! ice-and-fire-review report DIR [--curves FILE] > report.md
//! ice-and-fire-review towers [--csv DIR] [--jobs N] GAME.json... > towers.md
//! ice-and-fire-review bank --out FILE [--count N] [--seed S] [--jobs N] [--all-plies] GAME.json...
//! ice-and-fire-review screening [--jobs N] GAME.json... > screening.md
//! ice-and-fire-review codingame --out DIR [--kind ranking] [--strict] LOG.json... > check.md
//! ice-and-fire-review codingame-report --data DIR --me NAME [--kinds ranking,test] [--release NAME] [--our-seat 0|1] [--top N] --out DIR
//! ice-and-fire-review codingame-moments --data DIR --me NAME [--kinds ranking,test] [--release NAME] [--our-seat 0|1] [--top N] [--examples K] [--out DIR] > moments.md
//! ice-and-fire-review codingame-opening --data DIR --me NAME [--kinds ranking,test] [--batch B] [--release NAME] [--our-seat 0|1] [--top N] [--turns T] [--leaderboard FILE] [--jobs N] > opening.md
//! ice-and-fire-review codingame-units --data DIR --me NAME [--kinds ranking,test] [--batch B] [--release NAME] [--our-seat 0|1] [--top N] [--leaderboard FILE] > units.csv
//! ice-and-fire-review codingame-roles --data DIR --me NAME [--kinds ranking,test] [--batch B] [--release NAME] [--our-seat 0|1] [--players A,B] [--top N] [--leaderboard FILE] [--turns T] [--from-turn F] [--min-value V] [--jobs N] > roles.md
//! ice-and-fire-review codingame-surprise --data DIR --me NAME --judge BIN [--release NAME] [--top N] [--tries N] [--limit PLIES] [--jobs N] [--leaderboard FILE] [--pass] --out DIR
//! ice-and-fire-review codingame-style --data DIR --me NAME [--kinds ranking,test] [--release NAME] [--players A,B] [--top N] [--leaderboard FILE] [--jobs N] > style.md
//! ice-and-fire-review codingame-early --data DIR --me NAME [--kinds ranking,test] [--turns T] > early.csv
//! ice-and-fire-review codingame-test-day --data DIR --batch NAME [--turn 14] [--resamples 10000] [--seed 1] > test-day.md
//! ice-and-fire-review codingame-approach --data DIR --me NAME [--release NAME] [--kinds ranking,test] [--jobs N] --out DIR
//! ice-and-fire-review opening-proxy --opening NAME --child COMMAND
//! ice-and-fire-review opening-study --dir DIR [--jobs N] > report.md
//! ice-and-fire-review codingame-capability-suite --data DIR --me NAME [--reference PLAYER] [--per N] [--per-game N] [--seed S] [--mover PLAYER] [--kinds ranking,test] [--release NAME] [--jobs N] > suite.tsv
//! ice-and-fire-review codingame-capabilities --data DIR --me NAME --suite FILE [--bot NAME=COMMAND...] [--tries N] [--reference PLAYER] [--csv FILE] [--jobs N] > capabilities.md
//! ice-and-fire-review codingame-judge --data DIR --me NAME (--judge BIN --out DIR | --bank FILE) [--release NAME] [--players A,B | --top N] [--tries N] [--limit PLIES] [--jobs N]
//! ```

mod approach;
mod bank;
mod capabilities;
mod codingame;
mod early;
mod incursions;
mod judge;
mod mincut;
mod opening;
mod profiles;
mod profiling;
mod proxy;
mod proxy_study;
mod replay;
mod roles;
mod screening;
mod study;
mod style;
mod surprise;
mod test_day;
#[cfg(test)]
mod test_util;
mod trace;
mod units;
mod wall;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use cg_arena::record::Record;
use cg_review::report;
use cg_review::summary::{load, summarize, SUMMARY_SUFFIX};
use cg_review::text::{game_text, metrics_csv};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "ice-and-fire-review",
    about = "Review files of recorded A Code of Ice and Fire games"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Writes, for each record, NAME.md (the game file a reviewer reads),
    /// NAME.csv (the metrics) and NAME.summary.json (the result, phases and
    /// decisive moments), NAME being the record's file name without
    /// `.json`. It refuses to write over any of the records.
    Games {
        /// The directory to write to, created if missing.
        #[arg(long)]
        out: PathBuf,
        /// Where to write the game files instead, created if missing: they
        /// are large and the records rebuild them.
        #[arg(long)]
        text: Option<PathBuf>,
        /// Game records written by the arena (`--records`).
        #[arg(required = true)]
        records: Vec<PathBuf>,
    },
    /// Prints the summary of a batch: the files `games` wrote in DIR, and the
    /// reviewers' notes in NAME.review.md when present.
    Summary {
        /// The batch's directory.
        dir: PathBuf,
    },
    /// Prints the metrics report of the games `games` wrote in DIR (ADR
    /// 0044): from which turn each metric tells the winner, the metrics that
    /// tell it best at a few turns, the two bots compared, and the same by
    /// slice (length, seats, winner, lead at turn 10), from the start and
    /// before the end.
    Report {
        /// The directory of the games' NAME.csv and NAME.summary.json.
        dir: PathBuf,
        /// Also write every metric's points, turn by turn from the start and
        /// before the end, for every slice of the batch, as JSON here, for
        /// charts.
        #[arg(long)]
        curves: Option<PathBuf>,
    },
    /// Prints the tower and threat study of the records: every tower built
    /// and what became of it, every ply's threat to the enemy HQ against
    /// whether it was carried out, and every ply's cuts against what was
    /// taken.
    Towers {
        /// Also write the study's rows as towers.csv, threats.csv and
        /// cuts.csv in this directory, created if missing.
        #[arg(long)]
        csv: Option<PathBuf>,
        /// Records replayed at the same time.
        #[arg(long, default_value_t = 2)]
        jobs: usize,
        /// Game records written by the arena (`--records`).
        #[arg(required = true)]
        records: Vec<PathBuf>,
    },
    /// Writes a bank of middle-game positions drawn from the records, for
    /// the plan bot's analysis mode (`bank` in `ice-and-fire-bot-plan`,
    /// built with `--features analysis`).
    Bank {
        /// The file to write; it may not exist yet.
        #[arg(long)]
        out: PathBuf,
        /// Positions to draw (all of them if there are fewer).
        #[arg(long, default_value_t = 5000)]
        count: usize,
        /// The seed of the draw.
        #[arg(long, default_value_t = 22022)]
        seed: u64,
        /// Records replayed at the same time.
        #[arg(long, default_value_t = 2)]
        jobs: usize,
        /// Draw from every ply of the games, the opening and the endgame
        /// included, not only the middle game's.
        #[arg(long)]
        all_plies: bool,
        /// Game records written by the arena (`--records`).
        #[arg(required = true)]
        records: Vec<PathBuf>,
    },
    /// Prints the screening report of a match's records: per bot, its score
    /// by seat, towers, mines and units by level a game, the gold it kept,
    /// its faults and its think times.
    Screening {
        /// Records replayed at the same time.
        #[arg(long, default_value_t = 2)]
        jobs: usize,
        /// Game records written by the arena (`--records`).
        #[arg(required = true)]
        records: Vec<PathBuf>,
    },
    /// Converts CodinGame logs (the API's JSON logs) into records, replays
    /// each with our engine and prints, as Markdown, where the engine
    /// disagrees with CodinGame: the winner, a command carried out or
    /// refused, a command that is not read.
    Codingame {
        /// Where to write the records, as GAME_ID.json, created if missing.
        #[arg(long)]
        out: PathBuf,
        /// How the games were played: ranking, test or replay.
        #[arg(long, default_value = "ranking", value_parser = ["ranking", "test", "replay"])]
        kind: String,
        /// Exit with 1 when a game disagrees or does not convert.
        #[arg(long)]
        strict: bool,
        /// The logs, `<game_id>.json`.
        #[arg(required = true)]
        logs: Vec<PathBuf>,
    },
    /// Writes the profiles of the players met on CodinGame and our
    /// weaknesses, from a data directory of `scripts/codingame.sh` (logs,
    /// index and leaderboard snapshots): results and ends by opponent, then
    /// for each of the top players its key metrics, events, decisive moments
    /// and openings, then the metrics at which our losses fall behind. Games
    /// that disagree with our engine are left out and listed.
    CodingameReport {
        /// The game's data directory, for example `data/ice-and-fire`.
        #[arg(long)]
        data: PathBuf,
        /// Our nickname on CodinGame, for games whose index has no seat.
        #[arg(long)]
        me: String,
        /// The kinds of games to use, separated by commas.
        #[arg(long, value_delimiter = ',', default_values_t = ["ranking".to_string(), "test".to_string(), "replay".to_string()])]
        kinds: Vec<String>,
        /// Only the games of this batch.
        #[arg(long)]
        batch: Option<String>,
        /// Only our games played by this release (the index's `release`,
        /// which test games carry and ranking games get from
        /// `scripts/codingame.sh fetch --backfill-releases`).
        #[arg(long)]
        release: Option<String>,
        /// Only the games in which we sat in this seat, 0 or 1 (the index's
        /// `our_seat`): the seats do not start alike.
        #[arg(long)]
        our_seat: Option<usize>,
        /// Profiles for the top N players of the snapshot that have a game.
        #[arg(long, default_value_t = 10)]
        top: usize,
        /// Profiles for these players instead, separated by commas.
        #[arg(long, value_delimiter = ',')]
        players: Vec<String>,
        /// The leaderboard snapshot, instead of the newest in the data directory.
        #[arg(long)]
        leaderboard: Option<PathBuf>,
        /// Also write the numbers as JSON here.
        #[arg(long)]
        json: Option<PathBuf>,
        /// The folder to write the report's files to, created if missing:
        /// tables as CSV, one SVG chart a metric or event, the data of every
        /// turn, `README.md` and `signals.md`.
        #[arg(long)]
        out: PathBuf,
        /// Games replayed at the same time.
        #[arg(long, default_value_t = 4)]
        jobs: usize,
    },
    /// Prints, for each of our losses on CodinGame, its decisive moment (the
    /// first large cut, HQ threat or debt against us) with the board before
    /// and after it, how exposed we were before it, and what each side
    /// held; a summary by opponent group first, then examples against each
    /// of the top players. Reads the data directory as `codingame-report`.
    CodingameMoments {
        /// The game's data directory, for example `data/ice-and-fire`.
        #[arg(long)]
        data: PathBuf,
        /// Our nickname on CodinGame, for games whose index has no seat.
        #[arg(long)]
        me: String,
        /// The kinds of games to use, separated by commas.
        #[arg(long, value_delimiter = ',', default_values_t = ["ranking".to_string(), "test".to_string(), "replay".to_string()])]
        kinds: Vec<String>,
        /// Only the games of this batch.
        #[arg(long)]
        batch: Option<String>,
        /// Only our games played by this release (see `codingame-report`).
        #[arg(long)]
        release: Option<String>,
        /// Only the games in which we sat in this seat (see `codingame-report`).
        #[arg(long)]
        our_seat: Option<usize>,
        /// The focus players are the top N of the snapshot that we met.
        #[arg(long, default_value_t = 10)]
        top: usize,
        /// Example losses against each focus player.
        #[arg(long, default_value_t = 3)]
        examples: usize,
        /// The leaderboard snapshot, instead of the newest in the data directory.
        #[arg(long)]
        leaderboard: Option<PathBuf>,
        /// Games replayed at the same time.
        #[arg(long, default_value_t = 4)]
        jobs: usize,
        /// Write moments.csv, summary.csv, examples.md and README.md into
        /// this folder, instead of printing the Markdown report.
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Prints, as Markdown, the style measures of the zasmu study
    /// (research/codingame/2026-11-18-zasmu-strategy.md) for each group and
    /// seat: each player of `--players`, the rest of the top N of the
    /// leaderboard snapshot, and our releases in games against them.
    CodingameStyle {
        /// The game's data directory, for example `data/ice-and-fire`.
        #[arg(long)]
        data: PathBuf,
        /// Our nickname on CodinGame, for games whose index has no seat.
        #[arg(long)]
        me: String,
        /// The kinds of games to use, separated by commas.
        #[arg(long, value_delimiter = ',', default_values_t = ["ranking".to_string(), "test".to_string(), "replay".to_string()])]
        kinds: Vec<String>,
        /// Only our games played by this release (see `codingame-report`).
        #[arg(long)]
        release: Option<String>,
        /// Players who each form a group, separated by commas.
        #[arg(long, value_delimiter = ',')]
        players: Vec<String>,
        /// The rest of the top N of the snapshot form one group (0: none).
        #[arg(long, default_value_t = 6)]
        top: usize,
        /// The leaderboard snapshot, instead of the newest in the data directory.
        #[arg(long)]
        leaderboard: Option<PathBuf>,
        /// Games replayed at the same time.
        #[arg(long, default_value_t = 4)]
        jobs: usize,
    },
    /// Prints, as CSV, the same early-game measures as `codingame-early`
    /// for arena records, a row a side and game turn, each side's group
    /// its bot's name.
    Early {
        /// The last game turn written.
        #[arg(long, default_value_t = 15)]
        turns: u32,
        /// Records replayed at the same time.
        #[arg(long, default_value_t = 4)]
        jobs: usize,
        /// Game records written by the arena (`--records`).
        #[arg(required = true)]
        records: Vec<PathBuf>,
    },
    /// Fits the zasmu-likeness score (the early-game judge) on the CodinGame
    /// games: for each seat, a logistic regression that tells the reference
    /// player's sides from the other players' at the start of their ply of
    /// the game turn; prints the report (cross-validated AUC, whether the
    /// score predicts the winner) and writes the models' Rust source.
    EarlyFit {
        /// The game's data directory, for example `data/ice-and-fire`.
        #[arg(long)]
        data: PathBuf,
        /// Our nickname on CodinGame, for games whose index has no seat.
        #[arg(long)]
        me: String,
        /// The kinds of games to use, separated by commas.
        #[arg(long, value_delimiter = ',', default_values_t = ["ranking".to_string(), "test".to_string()])]
        kinds: Vec<String>,
        /// The player whose positions the score looks for.
        #[arg(long, default_value = "zasmu")]
        reference: String,
        /// The game turn of the positions.
        #[arg(long, default_value_t = 12)]
        turn: u32,
        /// Where to write the models, for example
        /// `games/ice-and-fire/early/src/score/weights.rs`.
        #[arg(long)]
        weights: Option<PathBuf>,
    },
    /// Prints whether the zasmu-likeness difference at its game turn
    /// predicts the full game's winner in arena records (AUC), beside the
    /// difference of active cells, by pairing and for all. Give it records
    /// of full games (`ice-and-fire-arena`): the cut arena's records carry
    /// the scored winner.
    EarlyCheck {
        /// Records replayed at the same time.
        #[arg(long, default_value_t = 4)]
        jobs: usize,
        /// Game records written by the arena (`--records`).
        #[arg(required = true)]
        records: Vec<PathBuf>,
    },
    /// Prints, as Markdown, how the sides take the middle chokes up to a
    /// game turn (phase 1 of the early-game plan): when they first hold
    /// one, how each is taken (a move, with the unit's detour, or a
    /// training) and lost, where they train, where their units head, and
    /// their gold, for each group of `--players` and each of our releases
    /// of `--releases`, by seat and by the map's number of middle chokes;
    /// and, on every map, where each side's land comes from turn by turn
    /// (cells gained from neutral, from the enemy, retaken; cells lost).
    CodingameMiddle {
        /// The game's data directory, for example `data/ice-and-fire`.
        #[arg(long)]
        data: PathBuf,
        /// Our nickname on CodinGame, for games whose index has no seat.
        #[arg(long)]
        me: String,
        /// The kinds of games to use, separated by commas.
        #[arg(long, value_delimiter = ',', default_values_t = ["ranking".to_string(), "test".to_string()])]
        kinds: Vec<String>,
        /// The groups reported, separated by commas: a player's name, or
        /// `LABEL=P1+P2+...` for several players pooled under a label.
        #[arg(long, value_delimiter = ',', required = true)]
        players: Vec<String>,
        /// Our releases reported, as the index names them
        /// (`ice-and-fire-v029`), separated by commas.
        #[arg(long, value_delimiter = ',')]
        releases: Vec<String>,
        /// The last game turn studied.
        #[arg(long, default_value_t = 12)]
        turns: u32,
    },
    /// Prints an opening suite as TSV: every CodinGame game of the given
    /// players against one of our releases that reached game turn 12, with
    /// the player's seat, the map's seed, the release it met, and its early
    /// measures (active cells, Voronoi share, middle chokes, units, gold) at
    /// the start of its plies of game turns 5 to 10 and 12, and its
    /// zasmu-likeness at 12.
    EarlySuite {
        /// The game's data directory, for example `data/ice-and-fire`.
        #[arg(long)]
        data: PathBuf,
        /// Our nickname on CodinGame, for games whose index has no seat.
        #[arg(long)]
        me: String,
        /// The kinds of games to use, separated by commas.
        #[arg(long, value_delimiter = ',', default_values_t = ["ranking".to_string(), "test".to_string()])]
        kinds: Vec<String>,
        /// The players whose games make the suite, separated by commas.
        #[arg(long, value_delimiter = ',', required = true)]
        players: Vec<String>,
        /// A comment written at the top of the suite (`#` lines).
        #[arg(long, default_value = "")]
        comment: String,
    },
    /// Plays a bot from each start of an opening suite (the map, the
    /// player's seat and the release it met, given as a binary) to the end
    /// of game turn 12, and prints, as Markdown, the players' early
    /// measures beside the bot's, by player and seat, then how the bot took
    /// the middle chokes and where its land came from.
    EarlyOpenings {
        /// The suite, as `early-suite` wrote it.
        #[arg(long)]
        suite: PathBuf,
        /// The bot, as NAME=COMMAND.
        #[arg(long)]
        bot: String,
        /// A release the players met, as RELEASE=COMMAND with the release's
        /// name as the suite writes it (`ice-and-fire-v026`); starts whose
        /// release has none are left out.
        #[arg(long = "opponent", required = true)]
        opponents: Vec<String>,
        /// Multiply the game's time limits, as the arena's option (from
        /// `scripts/calibrate.sh`).
        #[arg(long, default_value_t = 1.0)]
        time_scale: f64,
        /// Starts played at the same time.
        #[arg(long, default_value_t = 4)]
        jobs: usize,
    },
    /// Prints, as CSV, the early game's territory measures of each side of
    /// the CodinGame games (active cells, centre cells, steps to the centre,
    /// share of the choke cells, Voronoi share, units, gold, income, buildings), a row a side and game turn.
    CodingameEarly {
        /// The game's data directory, for example `data/ice-and-fire`.
        #[arg(long)]
        data: PathBuf,
        /// Our nickname on CodinGame, for games whose index has no seat.
        #[arg(long)]
        me: String,
        /// The kinds of games to use, separated by commas.
        #[arg(long, value_delimiter = ',', default_values_t = ["ranking".to_string(), "test".to_string(), "replay".to_string()])]
        kinds: Vec<String>,
        /// The last game turn written.
        #[arg(long, default_value_t = 15)]
        turns: u32,
    },
    /// Prints, as CSV, each side's incursions in the CodinGame games: its
    /// units next to the enemy's land that the enemy cannot kill or cut off
    /// this turn, the cells they may enter and the cut they threaten, a row
    /// a side and game turn (`incursions.rs`).
    CodingameIncursions {
        /// The game's data directory, for example `data/ice-and-fire`.
        #[arg(long)]
        data: PathBuf,
        /// Our nickname on CodinGame, for games whose index has no seat.
        #[arg(long)]
        me: String,
        /// The kinds of games to use, separated by commas.
        #[arg(long, value_delimiter = ',', default_values_t = ["ranking".to_string(), "test".to_string(), "replay".to_string()])]
        kinds: Vec<String>,
        /// Only the games of these players, separated by commas (all when
        /// empty).
        #[arg(long, value_delimiter = ',')]
        names: Vec<String>,
        /// The last game turn written.
        #[arg(long, default_value_t = 40)]
        turns: u32,
    },
    /// Prints the result of a test day (ADR 0067), read from its batch
    /// (`DIR/batches/NAME.json`) and the logs of its games: per bot the games,
    /// results and win rate with a 95% interval, and the land (our active
    /// cells minus the opponent's) at the start of a game turn; and, over the
    /// maps both bots played, the candidate's minus the release's land and
    /// win rate with a 95% percentile interval from resampling the maps.
    /// Games that cannot be read or replayed are counted and left out; exact
    /// copies are not removed.
    CodingameTestDay {
        /// The game's data directory, for example `data/ice-and-fire`.
        #[arg(long)]
        data: PathBuf,
        /// The batch's name, the file `DIR/batches/NAME.json` without `.json`.
        #[arg(long)]
        batch: String,
        /// The game turn whose start the land is read at.
        #[arg(long, default_value_t = 14)]
        turn: u32,
        /// Draws of the resampling of the maps.
        #[arg(long, default_value_t = 10_000)]
        resamples: usize,
        /// The seed of the resampling.
        #[arg(long, default_value_t = 1)]
        seed: u64,
    },
    /// Plays alternative openings for our side on each of our CodinGame
    /// games' maps, the opponent replaying its real commands, and compares
    /// them at the middle game's turn (at most 9) by the approach measures
    /// (`reach`, `exposed30`, `inner_units`, `frontier_units`, `cells`).
    /// Writes `rows.csv` and `README.md` to `--out`.
    CodingameApproach {
        /// The game's data directory, for example `data/ice-and-fire`.
        #[arg(long)]
        data: PathBuf,
        /// Our nickname on CodinGame, for games whose index has no seat.
        #[arg(long)]
        me: String,
        /// Only our games played by this release (see `codingame-report`).
        #[arg(long)]
        release: Option<String>,
        /// The kinds of games to use, separated by commas.
        #[arg(long, value_delimiter = ',', default_values_t = ["ranking".to_string(), "test".to_string(), "replay".to_string()])]
        kinds: Vec<String>,
        /// Games played at the same time.
        #[arg(long, default_value_t = 4)]
        jobs: usize,
        /// The directory to write to, created if missing.
        #[arg(long)]
        out: PathBuf,
    },
    /// A bot for the arena: the plan bot (`--child`) plays, but before its
    /// handover from the opening to the middle game the proxy answers with
    /// an alternative opening's commands (`pass`, `bot-sym`, `bot-asym`,
    /// `pfNN-sym`, `pfNN-asym`; `pass` is the control).
    OpeningProxy {
        /// The alternative opening.
        #[arg(long)]
        opening: String,
        /// The command of the real bot, split on spaces.
        #[arg(long)]
        child: String,
    },
    /// Reports a self-play study of alternative openings: reads, in `--dir`,
    /// each alternative's `NAME.jsonl` and `records-NAME/` (`arena match
    /// --out` and `--records`), and writes `README.md` there.
    OpeningStudy {
        /// The study's directory.
        #[arg(long)]
        dir: PathBuf,
        /// Records replayed at the same time.
        #[arg(long, default_value_t = 4)]
        jobs: usize,
    },
    /// Prints a suite of capability tests drawn from the CodinGame games
    /// (`games/ice-and-fire/capabilities/README.md`): positions where a side
    /// can finish, should save toward its strike, should defend against
    /// the opponent's, or where the reference player built a wall, one test
    /// a line. Reads the data directory as `codingame-report`.
    CodingameCapabilitySuite {
        /// The game's data directory, for example `data/ice-and-fire`.
        #[arg(long)]
        data: PathBuf,
        /// Our nickname on CodinGame, for games whose index has no seat.
        #[arg(long)]
        me: String,
        /// The player whose answers alone make wall tests.
        #[arg(long, default_value = "zasmu")]
        reference: String,
        /// The most tests of each capability.
        #[arg(long, default_value_t = 100)]
        per: usize,
        /// The most tests of each capability from one game.
        #[arg(long, default_value_t = 2)]
        per_game: usize,
        /// The seed of the draw.
        #[arg(long, default_value_t = 20261119)]
        seed: u64,
        /// Only the positions this player answered in the games.
        #[arg(long)]
        mover: Option<String>,
        /// The kinds of games to draw from, separated by commas.
        #[arg(long, value_delimiter = ',', default_values_t = ["ranking".to_string(), "test".to_string(), "replay".to_string()])]
        kinds: Vec<String>,
        /// Only our games played by this release (see `codingame-report`).
        #[arg(long)]
        release: Option<String>,
        /// Games replayed at the same time.
        #[arg(long, default_value_t = 4)]
        jobs: usize,
    },
    /// Prints, for each bot, the share of a suite's capability tests it
    /// passes, beside the answers the players sent in the games. Each bot
    /// takes the mover's seat and is fed the game's inputs from its first
    /// turn up to the test. With no bot, only the players' answers.
    CodingameCapabilities {
        /// The game's data directory, for example `data/ice-and-fire`.
        #[arg(long)]
        data: PathBuf,
        /// Our nickname on CodinGame, for games whose index has no seat.
        #[arg(long)]
        me: String,
        /// The suite, as `codingame-capability-suite` wrote it.
        #[arg(long)]
        suite: PathBuf,
        /// A bot to test, `NAME=COMMAND`; may be repeated; none for the
        /// players' answers alone.
        #[arg(long = "bot")]
        bots: Vec<String>,
        /// The bots' `CG_FIXED_ITERS` (0: their own clock).
        #[arg(long, default_value_t = 600)]
        tries: u64,
        /// The reference player of the suite's wall tests.
        #[arg(long, default_value = "zasmu")]
        reference: String,
        /// Also write one row a test, with each bot's verdict, as CSV here.
        #[arg(long)]
        csv: Option<PathBuf>,
        /// Bots run at the same time.
        #[arg(long, default_value_t = 4)]
        jobs: usize,
    },
    /// Prints the opening study of the CodinGame games (stage S0 of the
    /// goal-directed opening): by seat, for our releases, the top players
    /// and the others, what each unit turn did (took a cell, or why not),
    /// what the trainings took afterwards, and the cells held in each zone
    /// of the map. Reads the data directory as `codingame-report`.
    CodingameOpening {
        /// The game's data directory, for example `data/ice-and-fire`.
        #[arg(long)]
        data: PathBuf,
        /// Our nickname on CodinGame, for games whose index has no seat.
        #[arg(long)]
        me: String,
        /// The kinds of games to use, separated by commas.
        #[arg(long, value_delimiter = ',', default_values_t = ["ranking".to_string(), "test".to_string(), "replay".to_string()])]
        kinds: Vec<String>,
        /// Only the games of this batch.
        #[arg(long)]
        batch: Option<String>,
        /// Only our games played by this release (see `codingame-report`).
        #[arg(long)]
        release: Option<String>,
        /// Only the games in which we sat in this seat (see `codingame-report`).
        #[arg(long)]
        our_seat: Option<usize>,
        /// The top N of the snapshot form a group of their own.
        #[arg(long, default_value_t = 10)]
        top: usize,
        /// The last game turn studied.
        #[arg(long, default_value_t = 12)]
        turns: u32,
        /// The leaderboard snapshot, instead of the newest in the data directory.
        #[arg(long)]
        leaderboard: Option<PathBuf>,
        /// Games replayed at the same time.
        #[arg(long, default_value_t = 4)]
        jobs: usize,
    },
    /// Prints, as CSV, what each unit that may move did in a turn of the
    /// CodinGame games (it took a cell, moved inside its side's land, or
    /// stayed, and then whether it could take a cell, was blocked or stood
    /// inside), by group, seat and phase. Reads the data directory as
    /// `codingame-report`.
    CodingameUnits {
        /// The game's data directory, for example `data/ice-and-fire`.
        #[arg(long)]
        data: PathBuf,
        /// Our nickname on CodinGame, for games whose index has no seat.
        #[arg(long)]
        me: String,
        /// The kinds of games to use, separated by commas.
        #[arg(long, value_delimiter = ',', default_values_t = ["ranking".to_string(), "test".to_string(), "replay".to_string()])]
        kinds: Vec<String>,
        /// Only the games of this batch.
        #[arg(long)]
        batch: Option<String>,
        /// Only our games played by this release (see `codingame-report`).
        #[arg(long)]
        release: Option<String>,
        /// Only the games in which we sat in this seat (see `codingame-report`).
        #[arg(long)]
        our_seat: Option<usize>,
        /// The top N of the snapshot form a group of their own.
        #[arg(long, default_value_t = 10)]
        top: usize,
        /// The leaderboard snapshot, instead of the newest in the data directory.
        #[arg(long)]
        leaderboard: Option<PathBuf>,
    },
    /// Prints, as Markdown, the measures of the three goals of the early
    /// game (research/codingame/2026-11-20-frontline-plan.md, Step 1) for
    /// each group and seat: objectives held, frontline units, trainings at
    /// the tip, pockets, idle units and how local the captures are.
    CodingameRoles {
        /// The game's data directory, for example `data/ice-and-fire`.
        #[arg(long)]
        data: PathBuf,
        /// Our nickname on CodinGame, for games whose index has no seat.
        #[arg(long)]
        me: String,
        /// The kinds of games to use, separated by commas.
        #[arg(long, value_delimiter = ',', default_values_t = ["ranking".to_string(), "test".to_string(), "replay".to_string()])]
        kinds: Vec<String>,
        /// Only the games of this batch.
        #[arg(long)]
        batch: Option<String>,
        /// Only our games played by this release (see `codingame-report`).
        #[arg(long)]
        release: Option<String>,
        /// Only the games in which we sat in this seat (see `codingame-report`).
        #[arg(long)]
        our_seat: Option<usize>,
        /// Players who each form a group, separated by commas.
        #[arg(long, value_delimiter = ',')]
        players: Vec<String>,
        /// The rest of the top N of the snapshot form one group (0: none).
        #[arg(long, default_value_t = 10)]
        top: usize,
        /// The leaderboard snapshot, instead of the newest in the data directory.
        #[arg(long)]
        leaderboard: Option<PathBuf>,
        /// The last game turn read.
        #[arg(long, default_value_t = 15)]
        turns: u32,
        /// The first game turn of the by-turn tables.
        #[arg(long, default_value_t = 2)]
        from_turn: u32,
        /// The least value for an objective to count.
        #[arg(long, default_value_t = 3)]
        min_value: i32,
        /// Games replayed at the same time.
        #[arg(long, default_value_t = 4)]
        jobs: usize,
    },
    /// Writes, to a folder, where our bot was overconfident in its CodinGame
    /// games: at each of our plies, the score the plan bot's search expected
    /// for the turn played (the worst over the opponent replies it models)
    /// against the evaluation after the opponent's real reply, with what that
    /// reply did on the board (`rows.csv`, a row a ply, and `README.md`, the
    /// report). Games are read as `codingame-report` reads them.
    CodingameSurprise {
        /// The game's data directory, for example `data/ice-and-fire`.
        #[arg(long)]
        data: PathBuf,
        /// Our nickname on CodinGame, for games whose index has no seat.
        #[arg(long)]
        me: String,
        /// The plan bot built with `--features analysis`
        /// (`target/release/ice-and-fire-bot-plan`).
        #[arg(long)]
        judge: PathBuf,
        /// Only our games played by this release (see `codingame-report`).
        #[arg(long)]
        release: Option<String>,
        /// Opponents in the top N of the snapshot are marked in the rows.
        #[arg(long, default_value_t = 10)]
        top: usize,
        /// Tries of each search.
        #[arg(long, default_value_t = 600)]
        tries: u64,
        /// At most this many plies, spread over the whole list.
        #[arg(long)]
        limit: Option<usize>,
        /// Runs of the bot at the same time.
        #[arg(long, default_value_t = 4)]
        jobs: usize,
        /// The leaderboard snapshot, instead of the newest in the data directory.
        #[arg(long)]
        leaderboard: Option<PathBuf>,
        /// Judge a pass in place of our answer, what the search would have
        /// expected had we done nothing; the other columns describe the game
        /// as played.
        #[arg(long)]
        pass: bool,
        /// The folder to write to, created if missing.
        #[arg(long)]
        out: PathBuf,
    },
    /// Writes, to a folder, for every ply of chosen CodinGame players, what the plan
    /// bot's search would play there and how it scores its own plan and the
    /// one played, with the agreement and the score gap by player and phase
    /// and the plies with the largest gaps. Games are read as
    /// `codingame-report` reads them.
    CodingameJudge {
        /// The game's data directory, for example `data/ice-and-fire`.
        #[arg(long)]
        data: PathBuf,
        /// Our nickname on CodinGame, for games whose index has no seat.
        #[arg(long)]
        me: String,
        /// The plan bot built with `--features analysis`
        /// (`target/release/ice-and-fire-bot-plan`).
        #[arg(long, required_unless_present = "bank")]
        judge: Option<PathBuf>,
        /// Only our games played by this release (see `codingame-report`).
        #[arg(long)]
        release: Option<String>,
        /// The top N players of the newest leaderboard snapshot that have a game.
        #[arg(long, default_value_t = 10)]
        top: usize,
        /// These players instead, separated by commas.
        #[arg(long, value_delimiter = ',')]
        players: Vec<String>,
        /// Tries of each search (the plan bot's `--tries`).
        #[arg(long, default_value_t = 600)]
        tries: u64,
        /// Judge at most this many plies, spread over all of them.
        #[arg(long)]
        limit: Option<usize>,
        /// The leaderboard snapshot, instead of the newest in the data directory.
        #[arg(long)]
        leaderboard: Option<PathBuf>,
        /// Judge processes run at the same time.
        #[arg(long, default_value_t = 4)]
        jobs: usize,
        /// The folder to write to, created if missing: judgements.csv,
        /// summary.csv, largest-gaps.md and README.md.
        #[arg(long, required_unless_present = "bank")]
        out: Option<PathBuf>,
        /// Instead of judging, write the bank block of every chosen ply
        /// (with its `played` line) to this file, in the order they are
        /// read, and stop: no bot runs. `--limit` still applies.
        #[arg(long, conflicts_with_all = ["judge", "out"])]
        bank: Option<PathBuf>,
    },
}

/// The records in file name order, so that a batch gives the same output
/// whatever order the shell lists them in.
fn sorted(mut records: Vec<PathBuf>) -> Vec<PathBuf> {
    records.sort();
    records.dedup();
    records
}

/// The three files of the record `path`: the game file in `text_dir`, the
/// others in `out`, with what each holds.
fn outputs(path: &Path, out: &Path, text_dir: &Path) -> Result<[PathBuf; 3], String> {
    let name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| format!("{}: no file name", path.display()))?;
    Ok([
        text_dir.join(format!("{name}.md")),
        out.join(format!("{name}.csv")),
        out.join(format!("{name}{SUMMARY_SUFFIX}")),
    ])
}

/// The path to compare files by: canonical when the file exists.
fn same_file_key(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

/// Writes the three files of one record.
fn write_game(path: &Path, out: &Path, text_dir: &Path) -> Result<(), String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let record: Record =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    if record.game != "ice-and-fire" {
        return Err(format!(
            "{}: a record of {}, not of ice-and-fire",
            path.display(),
            record.game
        ));
    }
    let name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| format!("{}: no file name", path.display()))?;
    let trace = trace::trace(name, &record);
    let summary =
        serde_json::to_string_pretty(&trace.summary()).map_err(|e| format!("{name}: {e}"))?;
    let files = outputs(path, out, text_dir)?;
    for (file, body) in files
        .iter()
        .zip([game_text(&trace), metrics_csv(&trace), summary + "\n"])
    {
        fs::write(file, body).map_err(|e| format!("{}: {e}", file.display()))?;
    }
    Ok(())
}

fn run(cli: Cli) -> Result<(), String> {
    match cli.command {
        Command::Games { out, text, records } => {
            let text = text.unwrap_or_else(|| out.clone());
            for dir in [&out, &text] {
                fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            }
            // No output may be one of the records.
            let inputs: Vec<PathBuf> = records.iter().map(|p| same_file_key(p)).collect();
            for path in &records {
                for file in outputs(path, &out, &text)? {
                    if inputs.contains(&same_file_key(&file)) {
                        return Err(format!(
                            "{} would be overwritten: write elsewhere with --out or --text",
                            file.display()
                        ));
                    }
                }
            }
            for path in &records {
                write_game(path, &out, &text)?;
            }
            eprintln!("wrote {} games to {}", records.len(), out.display());
            Ok(())
        }
        Command::Report { dir, curves } => {
            let (games, _, problems) = load(&dir)?;
            if games.is_empty() {
                return Err(format!("{}: no game files", dir.display()));
            }
            for problem in &problems {
                eprintln!("left out: {problem}");
            }
            let meanings = trace::metrics()
                .into_iter()
                .map(|m| (m.key, m.meaning))
                .collect();
            print!("{}", report::report(&games, &meanings));
            if let Some(file) = curves {
                let json = serde_json::to_string(&report::sliced(&games))
                    .map_err(|e| format!("curves: {e}"))?;
                fs::write(&file, json).map_err(|e| format!("{}: {e}", file.display()))?;
            }
            Ok(())
        }
        Command::Towers { csv, jobs, records } => {
            let games = replay::map_records(&sorted(records), jobs, study::study)?;
            if let Some(dir) = csv {
                fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
                for (name, text) in study::csv(&games) {
                    let file = dir.join(name);
                    fs::write(&file, text).map_err(|e| format!("{}: {e}", file.display()))?;
                }
            }
            print!("{}", study::report(&games));
            Ok(())
        }
        Command::Bank {
            out,
            count,
            seed,
            jobs,
            all_plies,
            records,
        } => {
            if out.exists() {
                return Err(format!("{} exists: write elsewhere", out.display()));
            }
            let blocks = replay::map_records(&sorted(records), jobs, |game| {
                let plies = if all_plies {
                    0..game.steps.len()
                } else {
                    bank::middle_plies(game)
                };
                plies.map(|ply| bank::block(game, ply)).collect::<Vec<_>>()
            })?;
            let candidates: Vec<(usize, usize)> = blocks
                .iter()
                .enumerate()
                .flat_map(|(g, b)| (0..b.len()).map(move |i| (g, i)))
                .collect();
            let total = candidates.len();
            let drawn = bank::draw(candidates, count, seed);
            let text: String = drawn.iter().map(|&(g, i)| blocks[g][i].as_str()).collect();
            fs::write(&out, text).map_err(|e| format!("{}: {e}", out.display()))?;
            eprintln!(
                "wrote {} of {total} {} positions of {} games to {}",
                drawn.len(),
                if all_plies { "game" } else { "middle-game" },
                blocks.len(),
                out.display()
            );
            Ok(())
        }
        Command::Screening { jobs, records } => {
            let games = replay::map_records(&sorted(records), jobs, screening::sides)?;
            print!("{}", screening::report(&games));
            Ok(())
        }
        Command::Codingame {
            out,
            kind,
            strict,
            logs,
        } => {
            let (text, clean) = codingame::run(&sorted(logs), &out, &kind)?;
            print!("{text}");
            if strict && !clean {
                return Err("some games disagree or did not convert".to_string());
            }
            Ok(())
        }
        Command::CodingameReport {
            data,
            me,
            kinds,
            batch,
            release,
            our_seat,
            top,
            players,
            leaderboard,
            json,
            out,
            jobs,
        } => {
            let (numbers, files) = profiles::run(&profiles::Request {
                data,
                me,
                kinds,
                batch,
                release,
                our_seat,
                top,
                players,
                leaderboard,
                jobs,
            })?;
            fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
            eprintln!("writing {} files to {}", files.len(), out.display());
            for (name, body) in files {
                let file = out.join(name);
                fs::write(&file, body).map_err(|e| format!("{}: {e}", file.display()))?;
            }
            if let Some(file) = json {
                fs::write(&file, numbers).map_err(|e| format!("{}: {e}", file.display()))?;
            }
            Ok(())
        }
        Command::CodingameMoments {
            data,
            me,
            kinds,
            batch,
            release,
            our_seat,
            top,
            examples,
            leaderboard,
            jobs,
            out,
        } => {
            let text = profiles::run_moments(
                &profiles::Request {
                    data,
                    me,
                    kinds,
                    batch,
                    release,
                    our_seat,
                    top,
                    players: Vec::new(),
                    leaderboard,
                    jobs,
                },
                examples,
                out.as_deref(),
            )?;
            print!("{text}");
            Ok(())
        }
        Command::CodingameStyle {
            data,
            me,
            kinds,
            release,
            players,
            top,
            leaderboard,
            jobs,
        } => {
            let text = style::run(&profiles::Request {
                data,
                me,
                kinds,
                batch: None,
                release,
                our_seat: None,
                top,
                players,
                leaderboard,
                jobs,
            })?;
            print!("{text}");
            Ok(())
        }
        Command::Early {
            turns,
            jobs,
            records,
        } => {
            print!("{}", early::run_records(&sorted(records), jobs, turns)?);
            Ok(())
        }
        Command::EarlyFit {
            data,
            me,
            kinds,
            reference,
            turn,
            weights,
        } => {
            let (models, report) = early::fit::run(
                &profiles::Request {
                    kinds,
                    ..every_game(data, me, 1)
                },
                &reference,
                turn,
            )?;
            if let Some(path) = weights {
                std::fs::write(&path, early::fit::weights_source(&models, turn, &reference))
                    .map_err(|e| format!("{}: {e}", path.display()))?;
            }
            print!("{report}");
            Ok(())
        }
        Command::EarlyCheck { jobs, records } => {
            print!("{}", early::fit::check(&sorted(records), jobs)?);
            Ok(())
        }
        Command::CodingameMiddle {
            data,
            me,
            kinds,
            players,
            releases,
            turns,
        } => {
            let text = early::middle::run(
                &profiles::Request {
                    kinds,
                    ..every_game(data, me, 1)
                },
                &players,
                &releases,
                turns,
            )?;
            print!("{text}");
            Ok(())
        }
        Command::EarlySuite {
            data,
            me,
            kinds,
            players,
            comment,
        } => {
            let text = early::suite::suite(
                &profiles::Request {
                    kinds,
                    ..every_game(data, me, 1)
                },
                &players,
                &comment,
            )?;
            print!("{text}");
            Ok(())
        }
        Command::EarlyOpenings {
            suite,
            bot,
            opponents,
            time_scale,
            jobs,
        } => {
            let suite_text =
                std::fs::read_to_string(&suite).map_err(|e| format!("{}: {e}", suite.display()))?;
            print!(
                "{}",
                early::suite::openings(&early::suite::OpeningsRequest {
                    suite_text,
                    bot,
                    opponents,
                    time_scale,
                    jobs,
                })?
            );
            Ok(())
        }
        Command::CodingameEarly {
            data,
            me,
            kinds,
            turns,
        } => {
            let text = early::run(
                &profiles::Request {
                    kinds,
                    ..every_game(data, me, 1)
                },
                turns,
            )?;
            print!("{text}");
            Ok(())
        }
        Command::CodingameIncursions {
            data,
            me,
            kinds,
            names,
            turns,
        } => {
            let text = incursions::run(
                &profiles::Request {
                    kinds,
                    players: names,
                    ..every_game(data, me, 1)
                },
                turns,
            )?;
            print!("{text}");
            Ok(())
        }
        Command::CodingameTestDay {
            data,
            batch,
            turn,
            resamples,
            seed,
        } => {
            print!("{}", test_day::run(&data, &batch, turn, resamples, seed)?);
            Ok(())
        }
        Command::CodingameApproach {
            data,
            me,
            release,
            kinds,
            jobs,
            out,
        } => {
            let text = approach::run(&approach::Request {
                data,
                me,
                kinds,
                release,
                jobs,
                out,
            })?;
            eprintln!("{text}");
            Ok(())
        }
        Command::OpeningProxy { opening, child } => {
            proxy::run(proxy::parse_opening(&opening)?, &child)
        }
        Command::OpeningStudy { dir, jobs } => {
            print!("{}", proxy_study::run(&dir, jobs)?);
            Ok(())
        }
        Command::CodingameCapabilitySuite {
            data,
            me,
            reference,
            per,
            per_game,
            seed,
            mover,
            kinds,
            release,
            jobs,
        } => {
            let (text, summary) = capabilities::run_suite(&capabilities::SuiteRequest {
                base: profiles::Request {
                    kinds,
                    release,
                    ..every_game(data, me, jobs)
                },
                reference,
                per,
                per_game,
                seed,
                mover,
            })?;
            eprintln!("{summary}");
            print!("{text}");
            Ok(())
        }
        Command::CodingameCapabilities {
            data,
            me,
            suite,
            bots,
            tries,
            reference,
            csv,
            jobs,
        } => {
            let text = capabilities::run(&capabilities::Request {
                base: every_game(data, me, jobs),
                suite,
                bots,
                tries,
                reference,
                csv,
            })?;
            print!("{text}");
            Ok(())
        }
        Command::CodingameUnits {
            data,
            me,
            kinds,
            batch,
            release,
            our_seat,
            top,
            leaderboard,
        } => {
            let text = units::run(&profiles::Request {
                data,
                me,
                kinds,
                batch,
                release,
                our_seat,
                top,
                players: Vec::new(),
                leaderboard,
                jobs: 1,
            })?;
            print!("{text}");
            Ok(())
        }
        Command::CodingameRoles {
            data,
            me,
            kinds,
            batch,
            release,
            our_seat,
            players,
            top,
            leaderboard,
            turns,
            from_turn,
            min_value,
            jobs,
        } => {
            let text = roles::run(
                &profiles::Request {
                    data,
                    me,
                    kinds,
                    batch,
                    release,
                    our_seat,
                    top,
                    players,
                    leaderboard,
                    jobs,
                },
                turns,
                from_turn,
                min_value,
            )?;
            print!("{text}");
            Ok(())
        }
        Command::CodingameOpening {
            data,
            me,
            kinds,
            batch,
            release,
            our_seat,
            top,
            turns,
            leaderboard,
            jobs,
        } => {
            let text = opening::run(
                &profiles::Request {
                    data,
                    me,
                    kinds,
                    batch,
                    release,
                    our_seat,
                    top,
                    players: Vec::new(),
                    leaderboard,
                    jobs,
                },
                turns,
            )?;
            print!("{text}");
            Ok(())
        }
        Command::CodingameSurprise {
            data,
            me,
            judge,
            release,
            top,
            tries,
            limit,
            jobs,
            leaderboard,
            out,
            pass,
        } => {
            let text = surprise::run(&surprise::Request {
                data,
                me,
                judge,
                release,
                top,
                tries,
                limit,
                jobs,
                leaderboard,
                out,
                pass,
            })?;
            eprint!("{text}");
            Ok(())
        }
        Command::CodingameJudge {
            data,
            me,
            judge,
            release,
            top,
            players,
            tries,
            limit,
            leaderboard,
            jobs,
            out,
            bank,
        } => {
            judge::run(&judge::Request {
                data,
                me,
                judge,
                players,
                release,
                top,
                tries,
                limit,
                jobs,
                leaderboard,
                out,
                bank,
            })?;
            Ok(())
        }
        Command::Summary { dir } => {
            let (games, notes, problems) = load(&dir)?;
            if games.is_empty() {
                return Err(format!("{}: no game files", dir.display()));
            }
            print!("{}", summarize(&games, &notes, &problems));
            Ok(())
        }
    }
}

/// A request for every game of the data directory, of every kind.
fn every_game(data: PathBuf, me: String, jobs: usize) -> profiles::Request {
    profiles::Request {
        data,
        me,
        kinds: Vec::new(),
        batch: None,
        release: None,
        our_seat: None,
        top: 0,
        players: Vec::new(),
        leaderboard: None,
        jobs,
    }
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("ice-and-fire-review: {err}");
            ExitCode::FAILURE
        }
    }
}
