//! The command line shared by every game's arena binary, with ten
//! commands: `match`, `sum`, `sprt`, `sprt-check`, `league`, `replay`,
//! `leaderboard`, and the nightly league's `plan`, `play` and `merge`
//! (ADR 0049).

use std::collections::{BTreeSet, HashMap};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::{mpsc, Arc, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};

use crate::blocks::{self, BlockTest, FaultCheck, Outcome};
use crate::leaderboard;
use crate::league::{self, PairingResult, Rating};

use crate::ratings::{elo_margins, elo_ratings, MatchupResult};
use crate::record::{Record, Sampler};
use crate::referee::RefereeFactory;
use crate::runner::{BotSpec, MatchOptions};
use crate::sprt::{SequentialTest, SprtSettings, Verdict};
use crate::summary::{allowed_timeouts, Faults, Summary};
use crate::tournament::{
    self, shard_seed, ArrivingPairs, Flow, GameRecord, PairSource, Tournament,
};

/// Plays bots against each other as separate processes, the way CodinGame
/// does, in seat-swapped pairs.
#[derive(Debug, Parser)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Plays two bots and summarizes the results from the first one's side.
    Match(MatchArgs),
    /// Adds up the games of several match outputs between the same two bots
    /// (a fixed-size run shared between runners, ADR 0073) and prints their summary
    /// as `match` does.
    Sum(SumArgs),
    /// Plays a candidate against a baseline until a sequential probability
    /// ratio test decides whether the candidate is stronger.
    Sprt(SprtArgs),
    /// Adds up the blocks of games an SPRT played on several runners (ADR
    /// 0049) and checks the test's bounds after each whole round of blocks.
    SprtCheck(SprtCheckArgs),
    /// Plays every pair of bots and computes Elo ratings; with `--results`,
    /// plays only a new release's pairings not yet stored.
    League(LeagueArgs),
    /// Plays stored pairings of a league results file again, each with its
    /// stored seed, and writes each as a new line of the file's format.
    Replay(ReplayArgs),
    /// Chooses tonight's pairings of the nightly league (ADR 0049) from the
    /// results file and writes them as a plan, without playing.
    Plan(PlanArgs),
    /// Plays the lines of a plan and writes each finished pairing as a new
    /// line of the results file's format.
    Play(PlayArgs),
    /// Adds the new lines of the nightly league to a results file, reporting
    /// drift against the pairings already stored.
    Merge(MergeArgs),
    /// Writes the game's LEADERBOARD.md from a league results file, or
    /// checks that a committed one matches it.
    Leaderboard(LeaderboardArgs),
}

/// Options every command shares.
#[derive(Debug, clap::Args)]
pub struct CommonArgs {
    /// Seed from which all game and bot seeds are derived.
    #[arg(long, default_value_t = 1)]
    pub seed: u64,

    /// Games played at the same time [default: number of CPUs].
    #[arg(long)]
    pub jobs: Option<usize>,

    /// Write one JSON line per game to this file.
    #[arg(long, value_name = "FILE")]
    pub out: Option<PathBuf>,

    /// Write each kept game, with every answer, as a JSON file in this
    /// directory, created if missing. Files are named
    /// GAME-SEED-pPAIR-SWAPPED.json (SWAPPED is 1 for the second game of a
    /// pair). A league adds the number of the bots' matchup, as in
    /// GAME-SEED-m0v1-p3-1.json. Existing files are never overwritten: use a
    /// new or empty directory.
    #[arg(long, value_name = "DIR")]
    pub records: Option<PathBuf>,

    /// Keep about N games per pair of bots (each matchup of a league), a
    /// mix of wins, draws and losses of the first bot, plus every game lost
    /// by a fault. Without it, --records keeps every game.
    #[arg(long, value_name = "N", requires = "records")]
    pub records_sample: Option<usize>,

    /// Multiply the game's time limits. Bots receive the factor in
    /// CG_TIME_SCALE to scale their own budget.
    #[arg(long, default_value_t = 1.0)]
    pub time_scale: f64,

    /// Milliseconds added to every scaled time limit, without telling the
    /// bots, to absorb the delays of a busy machine. 0 keeps CodinGame's
    /// limits.
    #[arg(long, value_name = "MS", default_value_t = 0)]
    pub time_tolerance_ms: u64,

    /// Moves the referee imposes at the start of each game, to vary the
    /// positions. 0 plays exactly as on CodinGame.
    #[arg(long, default_value_t = 0)]
    pub opening_plies: u32,

    /// Show what bots print to stderr instead of discarding it.
    #[arg(long)]
    pub show_bot_stderr: bool,

    /// Exit with status 1 if any bot times out, crashes or answers invalidly.
    #[arg(long)]
    pub expect_no_faults: bool,

    /// Exit with status 1 if this bot times out, crashes or answers
    /// invalidly; the other bots' faults only lose them their games.
    #[arg(long, value_name = "NAME")]
    pub expect_no_faults_from: Option<String>,

    /// Timeouts that `--expect-no-faults` and `--expect-no-faults-from`
    /// tolerate, as a fraction of each bot's games, rounded down: 0.01
    /// allows 10 in 1,000 games. A timeout still loses its game. Crashes
    /// and invalid answers are never tolerated.
    #[arg(
        long,
        value_name = "RATE",
        default_value_t = 0.0,
        allow_negative_numbers = true
    )]
    pub max_timeout_rate: f64,
}

#[derive(Debug, clap::Args)]
pub struct MatchArgs {
    /// A bot as NAME=COMMAND. Give exactly two. The command is split on
    /// spaces, for example `v2=target/release/uttt-bot-random`.
    #[arg(long = "bot", value_name = "NAME=COMMAND", required = true)]
    pub bots: Vec<String>,

    /// Number of seat-swapped pairs; twice as many games are played.
    #[arg(long, default_value_t = 100)]
    pub pairs: u32,

    /// Take the pairs to play from standard input instead of --pairs: lines
    /// `FIRST COUNT`, for the pairs FIRST to FIRST+COUNT-1, played as they
    /// arrive until the input ends. A pair's games depend on its number and
    /// --seed only: the pairs of one run can be shared out between machines
    /// in any way (ADR 0073).
    #[arg(long, conflicts_with_all = ["pairs", "shard", "block_pairs", "block_dir"])]
    pub pairs_from_stdin: bool,

    /// Exit with status 1 if the first bot's score is below this, from 0 to 1.
    #[arg(long)]
    pub min_score: Option<f64>,

    /// Exit with status 1 if the first bot is clearly weaker: the 95%
    /// interval of its Elo advantage lies entirely below 0.
    #[arg(long)]
    pub expect_not_worse: bool,

    /// This match is the share of an SPRT split over several runners (ADR
    /// 0049) played by this shard (runner): the games' seeds derive from
    /// --seed and the shard, so that no two shards play the same games.
    #[arg(long, value_name = "K")]
    pub shard: Option<u16>,

    /// With --block-dir: cut the games into blocks of this many pairs, the
    /// pairs 0 to N-1 being block 0, and so on. --pairs must be a whole
    /// number of blocks.
    #[arg(long, value_name = "N", requires = "block_dir")]
    pub block_pairs: Option<u32>,

    /// Write each block to this directory, created if missing, as
    /// block-N.jsonl (the lines `--out` writes), as soon as all its games
    /// are played. A file is never partly written: the match writes it under
    /// another name and renames it.
    #[arg(long, value_name = "DIR", requires = "block_pairs")]
    pub block_dir: Option<PathBuf>,

    #[command(flatten)]
    pub common: CommonArgs,
}

#[derive(Debug, clap::Args)]
pub struct SumArgs {
    /// Match outputs (the files `match --out` wrote), all between the same
    /// two bots; the first bot of the first file is the first bot.
    #[arg(value_name = "FILE", required = true)]
    pub files: Vec<PathBuf>,

    /// Exit with status 1 if a bot lost more games on time than this
    /// fraction of all the games allows (rounded down), or any by a crash
    /// or an invalid answer. Without it, faults are only reported.
    #[arg(long, value_name = "R", allow_negative_numbers = true)]
    pub max_timeout_rate: Option<f64>,
}

#[derive(Debug, clap::Args)]
pub struct SprtArgs {
    /// The bot under test, as NAME=COMMAND.
    #[arg(long, value_name = "NAME=COMMAND")]
    pub candidate: String,

    /// The bot to beat, as NAME=COMMAND.
    #[arg(long, value_name = "NAME=COMMAND")]
    pub baseline: String,

    /// H0: the candidate is at most this many Elo stronger.
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true)]
    pub elo0: f64,

    /// H1: the candidate is at least this many Elo stronger.
    #[arg(long, default_value_t = 10.0, allow_negative_numbers = true)]
    pub elo1: f64,

    /// Probability of accepting a candidate that is not stronger.
    #[arg(long, default_value_t = 0.05)]
    pub alpha: f64,

    /// Probability of rejecting a candidate that is stronger.
    #[arg(long, default_value_t = 0.05)]
    pub beta: f64,

    /// Pairs after which an undecided test stops, as inconclusive.
    #[arg(long, default_value_t = 10_000)]
    pub max_pairs: u32,

    #[command(flatten)]
    pub common: CommonArgs,
}

#[derive(Debug, clap::Args)]
pub struct SprtCheckArgs {
    /// The games of one block, the file `match --out` wrote. Give it once
    /// per block, in the order the blocks are counted: the blocks of a round
    /// together (one per shard), round after round.
    #[arg(long = "block", value_name = "FILE", required = true)]
    pub blocks: Vec<PathBuf>,

    /// Blocks in a round (the number of shards). The bounds are checked
    /// after each whole round; a last group of fewer blocks is left out.
    #[arg(long, value_name = "N", default_value_t = 1)]
    pub round_blocks: usize,

    /// The name of the bot under test, as in the games.
    #[arg(long, value_name = "NAME")]
    pub candidate: String,

    /// The name of the bot to beat, as in the games.
    #[arg(long, value_name = "NAME")]
    pub baseline: String,

    /// H0: the candidate is at most this many Elo stronger.
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true)]
    pub elo0: f64,

    /// H1: the candidate is at least this many Elo stronger.
    #[arg(long, default_value_t = 10.0, allow_negative_numbers = true)]
    pub elo1: f64,

    /// Probability of accepting a candidate that is not stronger.
    #[arg(long, default_value_t = 0.05)]
    pub alpha: f64,

    /// Probability of rejecting a candidate that is stronger.
    #[arg(long, default_value_t = 0.05)]
    pub beta: f64,

    /// Pairs at which a test still undecided after a round stops, as
    /// inconclusive.
    #[arg(long, default_value_t = 10_000)]
    pub max_pairs: u32,

    /// Stop with a fault, at the first round after which this bot (the
    /// candidate or the baseline) has lost a game by a crash or an invalid
    /// answer, or lost more games on time than --max-timeout-rate allows in
    /// the games counted so far.
    #[arg(long, value_name = "NAME")]
    pub expect_no_faults_from: Option<String>,

    /// Timeouts tolerated, as a fraction of the games counted so far,
    /// rounded down: 0.01 allows 10 in 1,000 games.
    #[arg(
        long,
        value_name = "RATE",
        default_value_t = 0.0,
        allow_negative_numbers = true
    )]
    pub max_timeout_rate: f64,
}

#[derive(Debug, clap::Args)]
pub struct LeagueArgs {
    /// A bot as NAME=COMMAND. Give at least two.
    #[arg(long = "bot", value_name = "NAME=COMMAND", required = true)]
    pub bots: Vec<String>,

    /// Seat-swapped pairs played by each pair of bots.
    #[arg(long, default_value_t = 100)]
    pub pairs: u32,

    /// The bot rated 0 Elo [default: the first one]. With --results it may be
    /// a bot that appears only in the results file.
    #[arg(long, value_name = "NAME")]
    pub anchor: Option<String>,

    /// Plays incrementally: reads the pairings stored in this JSON-lines
    /// file (see docs/adr/0038-incremental-league.md), plays only the
    /// pairings of the release --new not yet stored, and rates every bot of
    /// the file and of the --bot options over stored and new pairings. The
    /// file must exist; an empty one is fine. Every bot of the file other
    /// than --new needs a --bot, since any of them may be chosen.
    #[arg(long, value_name = "FILE", requires_all = ["new", "new_results"])]
    pub results: Option<PathBuf>,

    /// The release being rated, one of the --bot options. It plays its
    /// opponents as the first bot of each pairing; if the results file
    /// already holds a pairing of it, no new pairing is played.
    #[arg(long, value_name = "NAME", requires = "results")]
    pub new: Option<String>,

    /// Creates (truncates) this file and appends each new pairing to it as
    /// one line of the results file's format, flushed at once, so that a
    /// crash keeps the pairings already finished.
    #[arg(long, value_name = "FILE", requires = "results")]
    pub new_results: Option<PathBuf>,

    /// The previous release, played first. Without one (the first release),
    /// the new release's rating is taken to be the anchor's, 0, when the
    /// nearest opponents are chosen.
    #[arg(long, value_name = "NAME", requires = "results")]
    pub previous: Option<String>,

    /// Opponents played whatever their rating, in this order, separated by
    /// commas (the workflow gives `greedy,v001`).
    #[arg(
        long,
        value_name = "NAME,NAME",
        value_delimiter = ',',
        requires = "results"
    )]
    pub fixed_opponents: Vec<String>,

    /// How many more opponents the new release plays: the known bots whose
    /// rating is closest to its own, among those linked to the anchor. When
    /// the previous release, the fixed opponents and these cover every known
    /// bot, all of them are played.
    #[arg(long, value_name = "N", default_value_t = 5, requires = "results")]
    pub nearest: usize,

    /// Replays one stored pairing, as A,B in either order, after the new
    /// pairings, and reports whether its score is within the interval of the
    /// stored ones, all the lines of the pair combined: a sign that the
    /// machine's speed has changed. It plays the pairs of the pair's first
    /// line, with a seed of its own. It is never
    /// written to --new-results, and a result outside the interval prints a
    /// line starting `warning: canary` without changing the exit status.
    #[arg(long, value_name = "A,B", requires = "results")]
    pub canary: Option<String>,

    /// Written to each new pairing's line as `commit`.
    #[arg(long, value_name = "SHA", requires = "results")]
    pub commit: Option<String>,

    /// The machine's speed in units a millisecond of the calibration
    /// workload, when the time scale was calibrated to CodinGame's (ADR
    /// 0048), written to each new pairing's line as `speed`.
    #[arg(long, value_name = "UNITS", requires = "results")]
    pub speed: Option<f64>,

    /// Prints the opponents chosen (estimated from the previous release's
    /// rating) and the canary, and exits without playing.
    #[arg(long, requires = "results")]
    pub plan: bool,

    #[command(flatten)]
    pub common: CommonArgs,
}

#[derive(Debug, clap::Args)]
pub struct ReplayArgs {
    /// A bot as NAME=COMMAND: every bot of the pairings replayed.
    #[arg(long = "bot", value_name = "NAME=COMMAND", required = true)]
    pub bots: Vec<String>,

    /// The league results file that stores the pairings (see
    /// docs/adr/0038-incremental-league.md).
    #[arg(long, value_name = "FILE")]
    pub results: PathBuf,

    /// A stored pairing to replay, as A,B in either order. Give it once per
    /// pairing; they are played in the order given. Every stored line of the
    /// pair is replayed, in file order, each with its own seed, number of
    /// pairs and order of A and B.
    #[arg(long = "pairing", value_name = "A,B", required = true)]
    pub pairings: Vec<String>,

    /// Creates (truncates) this file and appends each replayed pairing to it
    /// as one line of the results file's format, flushed at once.
    #[arg(long, value_name = "FILE")]
    pub new_results: PathBuf,

    /// Seat-swapped pairs played by each pairing [default: the stored
    /// pairing's].
    #[arg(long)]
    pub pairs: Option<u32>,

    /// Written to each line as `commit`.
    #[arg(long, value_name = "SHA")]
    pub commit: Option<String>,

    /// The machine's speed in units a millisecond of the calibration
    /// workload (ADR 0048), written to each line as `speed`.
    #[arg(long, value_name = "UNITS")]
    pub speed: Option<f64>,

    #[command(flatten)]
    pub common: CommonArgs,
}

#[derive(Debug, clap::Args)]
pub struct PlanArgs {
    /// The league results file (see docs/adr/0038-incremental-league.md).
    /// Bots in it but not in --pool are rated, never planned.
    #[arg(long, value_name = "FILE")]
    pub results: PathBuf,

    /// The bots the night may play: the game's releases and baselines.
    #[arg(long, value_name = "NAME,NAME", value_delimiter = ',', required = true)]
    pub pool: Vec<String>,

    /// The releases in release order, a subset of the pool: the previous
    /// release of a release is the one before it.
    #[arg(long, value_name = "NAME,NAME", value_delimiter = ',', required = true)]
    pub releases: Vec<String>,

    /// The bot rated 0 Elo; in the pool.
    #[arg(long, value_name = "NAME")]
    pub anchor: String,

    /// Opponents every bot plays, whatever its rating; in the pool.
    #[arg(long, value_name = "NAME,NAME", value_delimiter = ',')]
    pub fixed_opponents: Vec<String>,

    /// How many opponents beyond the previous release and the fixed ones a
    /// bot should have played.
    #[arg(long, value_name = "N", default_value_t = 5)]
    pub nearest: usize,

    /// Seat-swapped pairs of each pairing of a bot that lacks games.
    #[arg(long, value_name = "N", default_value_t = 800)]
    pub new_pairs: u32,

    /// Pairs for the night. The pairings of bots that lack games are planned
    /// whatever the budget; what remains is split between the top and the
    /// other bots.
    #[arg(long, value_name = "N")]
    pub budget_pairs: u64,

    /// Pairs in one step of the top's or the others' share.
    #[arg(long, value_name = "N", default_value_t = 200)]
    pub block_pairs: u32,

    /// How many of the best bots the target covers.
    #[arg(long, value_name = "N", default_value_t = 10)]
    pub top: usize,

    /// The half-width in Elo of the 95% interval each of them should reach.
    #[arg(long, value_name = "ELO", default_value_t = 10.0)]
    pub target_margin: f64,

    /// The share of what the new bots leave that goes to the other bots.
    #[arg(long, value_name = "SHARE", default_value_t = 0.2)]
    pub low_share: f64,

    /// The night, YYYY-MM-DD, or YYYY-MM-DD-N for a second plan of the same
    /// night: it varies the seeds from one night to the next.
    #[arg(long, value_name = "DATE")]
    pub night: String,

    /// The seed the pairings' seeds derive from.
    #[arg(long, default_value_t = 1)]
    pub seed: u64,

    /// Runners to share the lines between.
    #[arg(long, value_name = "N", default_value_t = 1)]
    pub shards: usize,

    /// The most pairs one plan line holds; a pair's pairs beyond it are split
    /// into lines with seeds of their own, so the shards share the work
    /// evenly (about 9 minutes a line on a runner at 400).
    #[arg(long, value_name = "PAIRS", default_value_t = 400)]
    pub max_line_pairs: u32,

    /// Write the plan, a JSON line per pairing, to this file.
    #[arg(long, value_name = "FILE")]
    pub out: PathBuf,
}

#[derive(Debug, clap::Args)]
pub struct PlayArgs {
    /// A bot as NAME=COMMAND: every bot of the lines played.
    #[arg(long = "bot", value_name = "NAME=COMMAND", required = true)]
    pub bots: Vec<String>,

    /// The plan, as `plan` wrote it.
    #[arg(long, value_name = "FILE")]
    pub plan: PathBuf,

    /// Plays only the lines of this shard [default: all].
    #[arg(long, value_name = "K")]
    pub shard: Option<usize>,

    /// Starts no new line of the plan once this many minutes have passed
    /// since `play` started; a line already started finishes, and its result
    /// is written as usual. 0 plays nothing.
    #[arg(long, value_name = "M")]
    pub deadline_minutes: Option<u64>,

    /// Creates (truncates) this file and appends each finished pairing to it
    /// as one line of the results file's format, flushed at once.
    #[arg(long, value_name = "FILE")]
    pub new_results: PathBuf,

    /// Written to each line as `commit`.
    #[arg(long, value_name = "SHA")]
    pub commit: Option<String>,

    /// The machine's speed in units a millisecond of the calibration
    /// workload (ADR 0048), written to each line as `speed`.
    #[arg(long, value_name = "UNITS")]
    pub speed: Option<f64>,

    #[command(flatten)]
    pub common: CommonArgs,
}

#[derive(Debug, clap::Args)]
pub struct MergeArgs {
    /// The league results file; it must exist, an empty one is fine.
    #[arg(long, value_name = "FILE")]
    pub results: PathBuf,

    /// A file of new lines, in the results file's format. Give it once per
    /// file; they are added in the order given.
    #[arg(long = "add", value_name = "FILE", required = true)]
    pub add: Vec<PathBuf>,

    /// Write the stored lines, then the added ones, to this file. It may be
    /// the --results file.
    #[arg(long, value_name = "FILE")]
    pub out: PathBuf,
}

#[derive(Debug, clap::Args)]
pub struct LeaderboardArgs {
    /// The league results file (see docs/adr/0038-incremental-league.md),
    /// read with the checks `league --results` makes.
    #[arg(long, value_name = "FILE")]
    pub results: PathBuf,

    /// The folder of the game's release files: bots with a file
    /// `GAME-NAME.rs` in it are releases. By default the folder `releases`
    /// next to the results file. The links keep the path `releases/`, as
    /// seen from `games/GAME/`, wherever the folder is.
    #[arg(long, value_name = "DIR")]
    pub releases: Option<PathBuf>,

    /// The bot rated 0 Elo. It must appear in the results file unless the
    /// file is empty.
    #[arg(long, value_name = "NAME")]
    pub anchor: String,

    /// The game's journal index: the table rows whose last column says
    /// Promoted: `GAME-vNNN` give a release's experiment and date.
    #[arg(long, value_name = "FILE")]
    pub journal: PathBuf,

    /// Write the Markdown to this file instead of standard output.
    #[arg(long, value_name = "FILE", conflicts_with = "check")]
    pub out: Option<PathBuf>,

    /// Write nothing; exit with status 1 unless this file holds exactly the
    /// generated Markdown.
    #[arg(long, value_name = "FILE")]
    pub check: Option<PathBuf>,
}

/// Runs the arena for one game. `name` is the binary's name for `--help`;
/// the game's id in game records is `name` without a trailing `-arena`
/// (`uttt-arena` records the game `uttt`). `new_referee` builds each game.
///
/// Exit status: 0 on success (for `sprt`: the candidate is accepted), 1 when
/// a check failed (a fault with `--expect-no-faults`, a score below
/// `--min-score`, a candidate rejected or undecided), 2 when the arena could
/// not run. `sprt-check` also exits with 3 for a fault of the bot it checks
/// and 4 when the blocks given reach no verdict yet.
pub fn main<F: RefereeFactory>(name: &'static str, new_referee: F) -> ExitCode {
    let matches = Cli::command().name(name).get_matches();
    let cli = match Cli::from_arg_matches(&matches) {
        Ok(cli) => cli,
        Err(err) => err.exit(),
    };
    let game = game_id(name);
    if let Command::SprtCheck(args) = &cli.command {
        return match run_sprt_check(args) {
            Ok(code) => ExitCode::from(code),
            Err(message) => {
                eprintln!("error: {message}");
                ExitCode::from(2)
            }
        };
    }
    let result = match cli.command {
        Command::SprtCheck(_) => unreachable!("handled above"),
        Command::Sum(args) => run_sum(&args),
        Command::Match(args) => run_match(args, game, &new_referee),
        Command::Sprt(args) => run_sprt(args, game, &new_referee),
        Command::League(args) => run_league(args, game, &new_referee),
        Command::Replay(args) => incremental::run_replay(&args, game, &new_referee),
        Command::Plan(args) => nightly::run_plan(&args),
        Command::Play(args) => incremental::run_play(&args, game, &new_referee),
        Command::Merge(args) => nightly::run_merge(&args),
        Command::Leaderboard(args) => run_leaderboard(&args, game, name),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

/// The game's id in game records: the binary's name without `-arena`.
fn game_id(binary: &str) -> &str {
    binary.strip_suffix("-arena").unwrap_or(binary)
}

fn run_match<F: RefereeFactory>(
    args: MatchArgs,
    game: &str,
    new_referee: &F,
) -> Result<bool, String> {
    let mut args = args;
    if let Some(shard) = args.shard {
        args.common.seed = shard_seed(args.common.seed, shard);
    }
    let mut blocks = Blocks::create(args.block_dir.as_deref(), args.block_pairs, args.pairs)?;
    let [first, second] = two_bots(&args.bots)?;
    check_fault_name(&args.common, &[first.name.clone(), second.name.clone()])?;
    let tournament = tournament([first, second], args.pairs, &args.common)?;
    let mut output = Output::create(args.common.out.as_deref())?;
    let mut records = Records::create(&args.common, game, "arena match")?;
    let mut summary = Summary::new(tournament.bots.clone().map(|bot| bot.name));
    let on_game = |game: &GameRecord| {
        summary.add(game);
        blocks.add(game);
        Flow::Continue
    };
    if args.pairs_from_stdin {
        let (pairs, bad_line) = pairs_from(BufReader::new(io::stdin()));
        play_pairs(
            &tournament,
            pairs,
            None,
            new_referee,
            &mut output,
            &mut records,
            on_game,
        )?;
        if let Some(message) = bad_line.get() {
            return Err(message.clone());
        }
    } else {
        play(&tournament, new_referee, &mut output, &mut records, on_game)?;
    }
    output.finish()?;
    let records_result = records.finish();
    blocks.finish()?;

    print_match_summary(&summary);
    let mut passed = faults_ok(&args.common, &summary);
    if let (Some(minimum), Some(score)) = (args.min_score, summary.score()) {
        if score < minimum {
            eprintln!("error: score {score:.3} is below the minimum {minimum}");
            passed = false;
        }
    }
    if args.expect_not_worse && summary.is_clearly_worse() {
        let [first, second] = &summary.names;
        eprintln!("error: {first} is clearly weaker than {second}");
        passed = false;
    }
    records_result.map(|()| passed)
}

/// The pairs that `--pairs-from-stdin` reads from `input`, line by line as
/// they arrive, in a thread of their own. A line that is not `FIRST COUNT`
/// ends them, and is reported in the second value.
fn pairs_from(input: impl BufRead + Send + 'static) -> (ArrivingPairs, Arc<OnceLock<String>>) {
    let (sender, ranges) = mpsc::channel();
    let bad_line = Arc::new(OnceLock::new());
    let error = Arc::clone(&bad_line);
    thread::spawn(move || {
        for line in input.lines() {
            let range = line
                .map_err(|err| format!("cannot read the pairs: {err}"))
                .and_then(|line| {
                    parse_pairs(&line).ok_or(format!("the pairs line '{line}' is not FIRST COUNT"))
                });
            match range {
                Ok(range) => {
                    if sender.send(range).is_err() {
                        break;
                    }
                }
                Err(message) => {
                    // Set before the sender is dropped, which ends the match.
                    let _ = error.set(message);
                    break;
                }
            }
        }
    });
    (ArrivingPairs::new(ranges), bad_line)
}

/// The pairs that the line `FIRST COUNT` names.
fn parse_pairs(line: &str) -> Option<Range<u32>> {
    let (first, count) = line.trim().split_once(' ')?;
    let first: u32 = first.parse().ok()?;
    let count: u32 = count.trim_start().parse().ok()?;
    Some(first..first.checked_add(count)?)
}

/// The summary `match` and `sum` print.
fn print_match_summary(summary: &Summary) {
    println!("{summary}");
}

/// The `sum` command: reads the match outputs, checks that they hold
/// different games of the same two bots, and prints their summary. Exit
/// status 1 only with `--max-timeout-rate` and faults beyond it.
fn run_sum(args: &SumArgs) -> Result<bool, String> {
    if let Some(rate) = args.max_timeout_rate {
        if !(0.0..1.0).contains(&rate) {
            return Err("--max-timeout-rate must be at least 0 and below 1".to_string());
        }
    }
    let files = args
        .files
        .iter()
        .map(|path| blocks::read_block(path).map(|games| (path, games)))
        .collect::<Result<Vec<_>, _>>()?;
    let summary = sum_files(&files)?;
    print_match_summary(&summary);
    Ok(match args.max_timeout_rate {
        Some(rate) => report_faults(&summary, rate, |_| true),
        None => true,
    })
}

/// Adds up the games of several files, each made of complete pairs of the
/// same two bots, none played twice.
fn sum_files(files: &[(&PathBuf, Vec<GameRecord>)]) -> Result<Summary, String> {
    let first = files
        .iter()
        .find_map(|(_, games)| games.first())
        .ok_or("the files hold no game")?;
    let seat = usize::from(first.swapped);
    let names = [
        first.game.seats[seat].clone(),
        first.game.seats[1 - seat].clone(),
    ];
    let mut total = Summary::new(names.clone());
    let mut seen = BTreeSet::new();
    for (path, games) in files {
        for game in games {
            if !seen.insert((game.game.seed, game.swapped)) {
                return Err(format!(
                    "{}: the game of seed {} with {} in seat 0 appears twice (shards played without --shard?)",
                    path.display(),
                    game.game.seed,
                    game.game.seats[0]
                ));
            }
        }
        let mut part = Summary::new(names.clone());
        blocks::add_block(&mut part, games, &names)
            .map_err(|err| format!("{}: {err}", path.display()))?;
        total.merge(&part);
    }
    Ok(total)
}

fn run_sprt<F: RefereeFactory>(
    args: SprtArgs,
    game: &str,
    new_referee: &F,
) -> Result<bool, String> {
    let settings = SprtSettings {
        elo0: args.elo0,
        elo1: args.elo1,
        alpha: args.alpha,
        beta: args.beta,
    };
    settings.validate()?;
    let candidate = BotSpec::parse(&args.candidate)?;
    let baseline = BotSpec::parse(&args.baseline)?;
    if candidate.name == baseline.name {
        return Err("the candidate and the baseline need different names".to_string());
    }
    check_fault_name(
        &args.common,
        &[candidate.name.clone(), baseline.name.clone()],
    )?;
    let tournament = tournament([candidate, baseline], args.max_pairs, &args.common)?;
    let mut output = Output::create(args.common.out.as_deref())?;
    let mut records = Records::create(&args.common, game, "arena sprt")?;
    let mut summary = Summary::new(tournament.bots.clone().map(|bot| bot.name));
    let mut test = SequentialTest::new(settings);
    play(
        &tournament,
        new_referee,
        &mut output,
        &mut records,
        |game| {
            summary.add(game);
            match test.add(game) {
                Verdict::Continue => Flow::Continue,
                _ => Flow::Stop,
            }
        },
    )?;
    output.finish()?;
    let records_result = records.finish();

    println!("{summary}");
    print_sprt_line(&settings, test.llr(), test.counted_pairs());
    let verdict = test.verdict();
    let [candidate, baseline] = &summary.names;
    println!(
        "Verdict: {}",
        match verdict {
            Verdict::Accepted => format!("ACCEPTED: {candidate} is stronger than {baseline}"),
            Verdict::Rejected => format!("REJECTED: {candidate} is not stronger than {baseline}"),
            Verdict::Continue => format!("INCONCLUSIVE after {} pairs", args.max_pairs),
        }
    );
    let passed = faults_ok(&args.common, &summary) && verdict == Verdict::Accepted;
    records_result.map(|()| passed)
}

/// The SPRT's line: its settings, the LLR with its bounds, the pairs counted.
fn print_sprt_line(settings: &SprtSettings, llr: f64, pairs: u32) {
    let (lower, upper) = settings.bounds();
    println!(
        "SPRT elo0={} elo1={} alpha={} beta={}: LLR {:.2} (bounds {:.2}, {:.2}) after {} pairs",
        settings.elo0, settings.elo1, settings.alpha, settings.beta, llr, lower, upper, pairs
    );
}

/// The `sprt-check` command: adds up the blocks of an SPRT played on several
/// runners and prints what `sprt` prints. Exit status: 0 when the candidate is
/// accepted, 1 when it is rejected or the test is undecided at the cap, 3 when
/// the bot checked for faults has lost too many games by one, 4 when the
/// blocks reach no verdict yet. Errors are status 2, as everywhere.
fn run_sprt_check(args: &SprtCheckArgs) -> Result<u8, String> {
    let settings = SprtSettings {
        elo0: args.elo0,
        elo1: args.elo1,
        alpha: args.alpha,
        beta: args.beta,
    };
    settings.validate()?;
    if args.candidate == args.baseline {
        return Err("the candidate and the baseline need different names".to_string());
    }
    if !(0.0..1.0).contains(&args.max_timeout_rate) {
        return Err("--max-timeout-rate must be at least 0 and below 1".to_string());
    }
    let names = [args.candidate.clone(), args.baseline.clone()];
    let faults = match &args.expect_no_faults_from {
        Some(name) => Some(FaultCheck {
            bot: names
                .iter()
                .position(|other| other == name)
                .ok_or_else(|| {
                    format!("--expect-no-faults-from {name:?} is not one of the bots")
                })?,
            max_timeout_rate: args.max_timeout_rate,
        }),
        None => None,
    };
    let games = args
        .blocks
        .iter()
        .map(|path| blocks::read_block(path))
        .collect::<Result<Vec<_>, _>>()?;
    let test = BlockTest {
        settings,
        round_blocks: args.round_blocks,
        max_pairs: args.max_pairs,
        names,
        faults,
    };
    let checked = test.check(&games)?;

    println!("{}", checked.summary);
    let rounds = checked.counted_blocks / args.round_blocks;
    println!(
        "Checked {rounds} rounds of {} blocks ({} blocks counted{})",
        args.round_blocks,
        checked.counted_blocks,
        match checked.left_out_blocks {
            0 => String::new(),
            left => format!(", {left} left out"),
        }
    );
    print_sprt_line(&settings, checked.llr, checked.counted_pairs());
    let [candidate, baseline] = &checked.summary.names;
    let (code, text) = match checked.outcome {
        Outcome::Accepted => (
            0,
            format!("ACCEPTED: {candidate} is stronger than {baseline}"),
        ),
        Outcome::Rejected => (
            1,
            format!("REJECTED: {candidate} is not stronger than {baseline}"),
        ),
        Outcome::Capped => (
            1,
            format!("INCONCLUSIVE after {} pairs", checked.counted_pairs()),
        ),
        Outcome::Fault => {
            // The same report as `sprt` makes of a bot's faults.
            report_faults(&checked.summary, args.max_timeout_rate, |name| {
                args.expect_no_faults_from.as_deref() == Some(name)
            });
            (
                3,
                "REJECTED: a bot lost too many games by a fault".to_string(),
            )
        }
        Outcome::Continue => (
            4,
            format!("NO VERDICT YET after {} pairs", checked.counted_pairs()),
        ),
    };
    println!("Verdict: {text}");
    Ok(code)
}

fn run_league<F: RefereeFactory>(
    args: LeagueArgs,
    game: &str,
    new_referee: &F,
) -> Result<bool, String> {
    let bots = args
        .bots
        .iter()
        .map(|spec| BotSpec::parse(spec))
        .collect::<Result<Vec<_>, _>>()?;
    if args.results.is_some() {
        return incremental::run_incremental_league(&args, &bots, game, new_referee);
    }
    if bots.len() < 2 {
        return Err("a league needs at least two --bot options".to_string());
    }
    let names: Vec<String> = bots.iter().map(|bot| bot.name.clone()).collect();
    check_unique(&names)?;
    check_fault_name(&args.common, &names)?;
    let anchor = match &args.anchor {
        Some(name) => names
            .iter()
            .position(|other| other == name)
            .ok_or_else(|| format!("--anchor {name:?} is not one of the bots"))?,
        None => 0,
    };

    let mut output = Output::create(args.common.out.as_deref())?;
    let mut records = Records::create(&args.common, game, "arena league")?;
    let mut results = Vec::new();
    let mut faults = vec![Faults::default(); bots.len()];
    let mut games = vec![0u32; bots.len()];
    for a in 0..bots.len() {
        for b in a + 1..bots.len() {
            let tournament =
                tournament([bots[a].clone(), bots[b].clone()], args.pairs, &args.common)?;
            let mut summary = Summary::new([names[a].clone(), names[b].clone()]);
            records.start_matchup(&format!("m{a}v{b}"));
            play(
                &tournament,
                new_referee,
                &mut output,
                &mut records,
                |game| {
                    summary.add(game);
                    Flow::Continue
                },
            )?;
            print_pairing(&summary);
            for (bot, found) in [a, b].into_iter().zip(summary.faults) {
                faults[bot].timeouts += found.timeouts;
                faults[bot].crashes += found.crashes;
                faults[bot].invalid += found.invalid;
            }
            games[a] += summary.games();
            games[b] += summary.games();
            results.push(MatchupResult {
                a,
                b,
                score_a: f64::from(summary.wins) + 0.5 * f64::from(summary.draws),
                games: summary.games(),
            });
        }
    }
    output.finish()?;
    let records_result = records.finish();

    let ratings = elo_ratings(bots.len(), &results, anchor);
    let margins = elo_margins(bots.len(), &results, anchor, &ratings);
    let table: Vec<Rating> = (0..bots.len())
        .map(|bot| Rating {
            name: names[bot].clone(),
            rating: ratings[bot],
            margin: margins[bot],
            games: games[bot],
        })
        .collect();
    print_ratings(&table, &names[anchor]);
    let passed = faults_pass(&args.common, &names, &faults, &games);
    records_result.map(|()| passed)
}

/// The `leaderboard` command: generates the game's `LEADERBOARD.md` from the
/// results file and prints it, writes it to `--out`, or compares it with the
/// file `--check` names. `binary` is the arena's name, for the messages.
fn run_leaderboard(args: &LeaderboardArgs, game: &str, binary: &str) -> Result<bool, String> {
    let pairings = league::read_results(&args.results)?;
    let journal = fs::read_to_string(&args.journal)
        .map_err(|err| format!("cannot read {}: {err}", args.journal.display()))?;
    let ratings = if pairings.is_empty() {
        Vec::new()
    } else {
        if !pairings
            .iter()
            .any(|pairing| pairing.involves(&args.anchor))
        {
            return Err(format!(
                "--anchor {:?} is not in {}",
                args.anchor,
                args.results.display()
            ));
        }
        let names = league::known_bots(&pairings, [args.anchor.as_str()]);
        league::rate(&names, &pairings, &args.anchor)?
    };
    let folder = match &args.releases {
        Some(folder) if !folder.is_dir() => {
            return Err(format!("--releases {} is not a folder", folder.display()));
        }
        Some(folder) => folder.clone(),
        None => args
            .results
            .parent()
            .unwrap_or(Path::new(""))
            .join("releases"),
    };
    let releases: BTreeSet<String> = ratings
        .iter()
        .map(|rating| &rating.name)
        .filter(|name| !name.contains(['/', '\\']))
        .filter(|name| folder.join(format!("{game}-{name}.rs")).is_file())
        .cloned()
        .collect();
    let board = leaderboard::render(game, &pairings, &ratings, &args.anchor, &journal, &releases)?;
    for warning in &board.warnings {
        eprintln!("warning: {warning}");
    }
    if let Some(path) = &args.check {
        if fs::read(path).is_ok_and(|bytes| bytes == board.text.as_bytes()) {
            return Ok(true);
        }
        let releases = args
            .releases
            .as_ref()
            .map(|folder| format!(" --releases {}", folder.display()))
            .unwrap_or_default();
        eprintln!(
            "error: {} is not the leaderboard of {}; regenerate it with: {binary} leaderboard \
             --results {} --anchor {} --journal {}{releases} --out {}",
            path.display(),
            args.results.display(),
            args.results.display(),
            args.anchor,
            args.journal.display(),
            path.display()
        );
        return Ok(false);
    }
    match &args.out {
        Some(path) => fs::write(path, board.text.as_bytes())
            .map_err(|err| format!("cannot write {}: {err}", path.display()))?,
        None => io::stdout()
            .write_all(board.text.as_bytes())
            .map_err(|err| format!("cannot write to standard output: {err}"))?,
    }
    Ok(true)
}

/// Errors when two names are the same.
fn check_unique(names: &[String]) -> Result<(), String> {
    for (index, name) in names.iter().enumerate() {
        if names[..index].contains(name) {
            return Err(format!("two bots are named {name:?}"));
        }
    }
    Ok(())
}

/// Prints the result of one pairing of a league.
fn print_pairing(summary: &Summary) {
    println!(
        "{} vs {}: {:.1}% of {} games ({} wins, {} draws, {} losses)",
        summary.names[0],
        summary.names[1],
        100.0 * summary.score().unwrap_or(0.5),
        summary.games(),
        summary.wins,
        summary.draws,
        summary.losses
    );
}

/// Prints the ratings table, best first; bots with no chain of pairings to
/// the anchor come last, without a rating.
fn print_ratings(table: &[Rating], anchor: &str) {
    let mut order: Vec<&Rating> = table.iter().collect();
    order.sort_by(|x, y| {
        y.is_linked()
            .cmp(&x.is_linked())
            .then_with(|| y.rating.total_cmp(&x.rating))
    });
    println!("\nElo ratings, {anchor} at 0, with 95% intervals:");
    for (rank, rating) in order.iter().enumerate() {
        if rating.is_linked() {
            println!(
                "{:>3}. {:<24} {:>+8.1} ± {:<6.1} ({} games)",
                rank + 1,
                rating.name,
                rating.rating,
                rating.margin,
                rating.games
            );
        } else {
            println!(
                "{:>3}. {:<24} {:>8} ± {:<6} ({} games)",
                rank + 1,
                rating.name,
                "n/a",
                "inf",
                rating.games
            );
        }
    }
}

/// Reports the faults of a league's bots and whether the checked ones are
/// acceptable. `games` are the games each bot played in this run.
fn faults_pass(common: &CommonArgs, names: &[String], faults: &[Faults], games: &[u32]) -> bool {
    let mut passed = true;
    for ((name, found), &played) in names.iter().zip(faults).zip(games) {
        if found.total() > 0 {
            println!("faults: {name} lost {} games by a fault", found.total());
            let checked =
                common.expect_no_faults || common.expect_no_faults_from.as_ref() == Some(name);
            if checked && !found.within(played, common.max_timeout_rate) {
                passed = false;
            }
        }
    }
    passed
}

/// Checks that `--expect-no-faults-from` names one of `names`.
fn check_fault_name(common: &CommonArgs, names: &[String]) -> Result<(), String> {
    match &common.expect_no_faults_from {
        Some(name) if !names.contains(name) => Err(format!(
            "--expect-no-faults-from {name:?} is not one of the bots"
        )),
        _ => Ok(()),
    }
}

/// Parses exactly two differently named bots.
fn two_bots(specs: &[String]) -> Result<[BotSpec; 2], String> {
    let bots: Vec<BotSpec> = specs
        .iter()
        .map(|spec| BotSpec::parse(spec))
        .collect::<Result<_, _>>()?;
    let [first, second]: [BotSpec; 2] = bots.try_into().map_err(|bots: Vec<BotSpec>| {
        format!("give exactly two --bot options, not {}", bots.len())
    })?;
    if first.name == second.name {
        return Err(format!(
            "both bots are named {:?}; give them different names",
            first.name
        ));
    }
    Ok([first, second])
}

/// Checks the values of the shared options.
fn check_common(common: &CommonArgs) -> Result<(), String> {
    if common.time_scale.is_nan() || common.time_scale <= 0.0 {
        return Err("--time-scale must be positive".to_string());
    }
    if !(0.0..1.0).contains(&common.max_timeout_rate) {
        return Err("--max-timeout-rate must be at least 0 and below 1".to_string());
    }
    Ok(())
}

/// A tournament between `bots` with the shared options.
fn tournament(bots: [BotSpec; 2], pairs: u32, common: &CommonArgs) -> Result<Tournament, String> {
    check_common(common)?;
    Ok(Tournament {
        bots,
        pairs,
        seed: common.seed,
        opening_plies: common.opening_plies,
        jobs: common
            .jobs
            .unwrap_or_else(|| thread::available_parallelism().map_or(1, usize::from)),
        options: MatchOptions {
            time_scale: common.time_scale,
            time_tolerance: Duration::from_millis(common.time_tolerance_ms),
            show_bot_stderr: common.show_bot_stderr,
            ..MatchOptions::default()
        },
    })
}

/// Plays a tournament, writing each game to `output` and the kept ones to
/// `records`, and reporting progress.
fn play<F: RefereeFactory>(
    tournament: &Tournament,
    new_referee: &F,
    output: &mut Output,
    records: &mut Records,
    on_game: impl FnMut(&GameRecord) -> Flow,
) -> Result<(), String> {
    play_pairs(
        tournament,
        0..tournament.pairs,
        Some(tournament.pairs * 2),
        new_referee,
        output,
        records,
        on_game,
    )
}

/// [`play`] on the pairs of `pairs`, `total` games in all when it is known.
fn play_pairs<F: RefereeFactory>(
    tournament: &Tournament,
    pairs: impl PairSource,
    total: Option<u32>,
    new_referee: &F,
    output: &mut Output,
    records: &mut Records,
    mut on_game: impl FnMut(&GameRecord) -> Flow,
) -> Result<(), String> {
    let [first, second] = &tournament.bots;
    eprintln!(
        "{} vs {}: {} with {} jobs, seed {}",
        first.name,
        second.name,
        match total {
            Some(total) => format!("up to {total} games"),
            None => "the pairs of standard input".to_string(),
        },
        tournament.jobs,
        tournament.seed
    );
    let mut played = 0u32;
    tournament::run_pairs(tournament, pairs, new_referee, |game| {
        output.write(game);
        records.write(tournament, game);
        played += 1;
        if played.is_multiple_of(200) && Some(played) != total {
            eprintln!("  {played} games played");
        }
        on_game(game)
    })
    .map_err(|err| err.to_string())
}

/// Whether the checked bots' faults are acceptable: none, except timeouts
/// within `--max-timeout-rate`. Reports them otherwise.
fn faults_ok(common: &CommonArgs, summary: &Summary) -> bool {
    report_faults(summary, common.max_timeout_rate, |name| {
        common.expect_no_faults || common.expect_no_faults_from.as_deref() == Some(name)
    })
}

/// Whether the faults of the bots `checked` names are acceptable in the
/// games of `summary`; reports the others on standard error.
fn report_faults(summary: &Summary, max_timeout_rate: f64, checked: impl Fn(&str) -> bool) -> bool {
    let games = summary.games();
    let allowed = allowed_timeouts(games, max_timeout_rate);
    let mut ok = true;
    for (name, faults) in summary.names.iter().zip(&summary.faults) {
        if checked(name) && !faults.within(games, max_timeout_rate) {
            eprintln!(
                "error: {name} lost {} games by a fault ({} timeouts, {} crashes, {} invalid \
                 answers; {allowed} timeouts allowed in {games} games)",
                faults.total(),
                faults.timeouts,
                faults.crashes,
                faults.invalid
            );
            ok = false;
        }
    }
    ok
}

/// The optional JSON-lines file of game records.
struct Output {
    file: Option<BufWriter<File>>,
    error: Option<String>,
}

impl Output {
    fn create(path: Option<&Path>) -> Result<Output, String> {
        let file = match path {
            Some(path) => {
                Some(BufWriter::new(File::create(path).map_err(|err| {
                    format!("cannot create {}: {err}", path.display())
                })?))
            }
            None => None,
        };
        Ok(Output { file, error: None })
    }

    fn write(&mut self, game: &GameRecord) {
        if let Some(file) = self.file.as_mut() {
            let written = serde_json::to_writer(&mut *file, game)
                .map_err(|err| err.to_string())
                .and_then(|()| file.write_all(b"\n").map_err(|err| err.to_string()))
                // Each game at once: whoever feeds --pairs-from-stdin counts
                // the lines to know when to send more.
                .and_then(|()| file.flush().map_err(|err| err.to_string()));
            if let Err(err) = written {
                self.error.get_or_insert(err);
            }
        }
    }

    fn finish(mut self) -> Result<(), String> {
        if let Some(file) = self.file.as_mut() {
            file.flush().map_err(|err| err.to_string())?;
        }
        match self.error {
            Some(err) => Err(format!("cannot write results: {err}")),
            None => Ok(()),
        }
    }
}

/// The optional directory of blocks: the games of a match cut into blocks of
/// pairs, each written when it is whole (ADR 0049).
struct Blocks {
    dir: Option<PathBuf>,
    block_pairs: u32,
    /// The games of the blocks not whole yet, by block.
    open: HashMap<u32, Vec<GameRecord>>,
    error: Option<String>,
}

impl Blocks {
    /// Prepares the directory `--block-dir` names, if any; `pairs` must be a
    /// whole number of blocks of `block_pairs`.
    fn create(dir: Option<&Path>, block_pairs: Option<u32>, pairs: u32) -> Result<Blocks, String> {
        let block_pairs = block_pairs.unwrap_or(0);
        if let Some(dir) = dir {
            if block_pairs == 0 || !pairs.is_multiple_of(block_pairs) {
                return Err(format!(
                    "--pairs {pairs} must be a whole number of blocks of --block-pairs {block_pairs}"
                ));
            }
            fs::create_dir_all(dir)
                .map_err(|err| format!("cannot create {}: {err}", dir.display()))?;
        }
        Ok(Blocks {
            dir: dir.map(Path::to_path_buf),
            block_pairs,
            open: HashMap::new(),
            error: None,
        })
    }

    fn add(&mut self, game: &GameRecord) {
        let Some(dir) = &self.dir else { return };
        let block = game.pair / self.block_pairs;
        let games = self.open.entry(block).or_default();
        games.push(game.clone());
        if games.len() < 2 * self.block_pairs as usize {
            return;
        }
        let games = self.open.remove(&block).unwrap_or_default();
        let written = write_block(dir, block, &games);
        if let Err(err) = written {
            self.error.get_or_insert(format!(
                "{}: {err}",
                dir.join(block_file_name(block)).display()
            ));
        }
    }

    fn finish(self) -> Result<(), String> {
        match self.error {
            Some(err) => Err(format!("cannot write a block: {err}")),
            None => Ok(()),
        }
    }
}

fn block_file_name(block: u32) -> String {
    format!("block-{block}.jsonl")
}

/// Writes a block's games as JSON lines, in pair order, under a temporary
/// name first.
fn write_block(dir: &Path, block: u32, games: &[GameRecord]) -> Result<(), String> {
    let mut games: Vec<&GameRecord> = games.iter().collect();
    games.sort_by_key(|game| (game.pair, game.swapped));
    let mut text = Vec::new();
    for game in games {
        serde_json::to_writer(&mut text, game).map_err(|err| err.to_string())?;
        text.push(b'\n');
    }
    let name = block_file_name(block);
    let temporary = dir.join(format!(".{name}.tmp"));
    fs::write(&temporary, &text).map_err(|err| err.to_string())?;
    fs::rename(&temporary, dir.join(name)).map_err(|err| err.to_string())
}

/// The optional directory of game records: one JSON file per kept game.
struct Records {
    dir: Option<PathBuf>,
    game: String,
    source: &'static str,
    limit: Option<usize>,
    sampler: Sampler,
    /// The start of every file name in the current tournament.
    stem: String,
    seed: u64,
    error: Option<String>,
}

impl Records {
    /// Prepares the directory `--records` names, if any.
    fn create(common: &CommonArgs, game: &str, source: &'static str) -> Result<Records, String> {
        if common.records_sample.is_some() && common.records.is_none() {
            return Err("--records-sample needs --records".to_string());
        }
        if let Some(dir) = &common.records {
            fs::create_dir_all(dir)
                .map_err(|err| format!("cannot create {}: {err}", dir.display()))?;
        }
        Ok(Records {
            dir: common.records.clone(),
            game: game.to_string(),
            source,
            limit: common.records_sample,
            sampler: Sampler::new(common.records_sample),
            stem: format!("{game}-{}", common.seed),
            seed: common.seed,
            error: None,
        })
    }

    /// Starts the games of one pair of bots in a league: each pair gets its
    /// own sample and its own file names.
    fn start_matchup(&mut self, tag: &str) {
        self.sampler = Sampler::new(self.limit);
        self.stem = format!("{}-{}-{tag}", self.game, self.seed);
    }

    fn write(&mut self, tournament: &Tournament, game: &GameRecord) {
        let Some(dir) = &self.dir else { return };
        if !self.sampler.keep(game) {
            return;
        }
        let [first, second] = &tournament.bots;
        let seat_bots = if game.swapped {
            [second, first]
        } else {
            [first, second]
        };
        let record = Record::from_match(
            &self.game,
            self.source,
            tournament.opening_plies,
            &game.game,
            &tournament.options,
            seat_bots,
        );
        let path = dir.join(record_file_name(&self.stem, game));
        let written = serde_json::to_vec(&record)
            .map_err(|err| err.to_string())
            .and_then(|json| write_new_file(&path, &json));
        if let Err(err) = written {
            self.error
                .get_or_insert(format!("{}: {err}", path.display()));
        }
    }

    fn finish(self) -> Result<(), String> {
        match self.error {
            Some(err) => Err(format!("cannot write game records: {err}")),
            None => Ok(()),
        }
    }
}

/// Writes `bytes` to a file that must not exist yet: a record is never
/// overwritten.
fn write_new_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|err| {
            if err.kind() == io::ErrorKind::AlreadyExists {
                "the file exists; use a new or empty directory for --records".to_string()
            } else {
                err.to_string()
            }
        })?;
    file.write_all(bytes).map_err(|err| err.to_string())
}

/// `STEM-pPAIR-0.json`, or `-1` for the swapped game of the pair.
fn record_file_name(stem: &str, game: &GameRecord) -> String {
    format!("{stem}-p{}-{}.json", game.pair, u8::from(game.swapped))
}

mod incremental;
mod nightly;

#[cfg(test)]
mod tests;
