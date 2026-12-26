//! `ice-and-fire-trainer`: fits the plan bot's networks and packs them
//! (`games/ice-and-fire/guides/training.md`). Run with `--help`.

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use clap::{Args, Parser, Subcommand};
use ice_and_fire_trainer::fit::{self, Settings};
use ice_and_fire_trainer::net::{Kind, Weights, UNITS};
use ice_and_fire_trainer::pack;

#[derive(Parser)]
#[command(about = "Fits the small networks that A Code of Ice and Fire's plan bot reads")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Fits a network on the positions of playouts.
    Fit(Fit),
    /// Writes networks as the bot's module `net/weights.rs`.
    Pack(Pack),
}

#[derive(Args)]
struct Fit {
    /// Files of positions, or folders whose `.bin` files are read.
    #[arg(long, required = true, num_args = 1..)]
    data: Vec<PathBuf>,
    /// The network's file.
    #[arg(long)]
    out: PathBuf,
    /// Units of the first layer: 32, 64, 128, 256, 512 or 1024.
    #[arg(long, default_value_t = 64)]
    units: usize,
    /// The network to start from, in place of random weights; it has its own
    /// number of units.
    #[arg(long, conflicts_with = "units")]
    init: Option<PathBuf>,
    /// Pairs of units of that network to keep: the others are left out before
    /// the training goes on, which makes up for them.
    #[arg(long, requires = "init")]
    keep: Option<usize>,
    /// The first and the last turn whose positions are learnt, as `1-8`.
    #[arg(long, value_parser = turns, conflicts_with = "leaves")]
    turns: Option<(u8, u8)>,
    /// Networks whose mean output is learnt, in place of scores and results.
    #[arg(long, value_delimiter = ',')]
    teach: Vec<PathBuf>,
    /// The share of the results beside the teachers' mean; without teachers it is 3.
    #[arg(long, default_value_t = Settings::default().beside, requires = "teach")]
    beside: f32,
    /// The share of the search's score in what the teachers say of a position.
    #[arg(long, default_value_t = 0.0, requires = "teach")]
    told: f32,
    /// The share of a step's positions drawn among the fifth where the search's
    /// score and the teachers disagree most.
    #[arg(long, default_value_t = Settings::default().hard, requires = "teach", conflicts_with = "leaves")]
    hard: f32,
    /// The share of the later turns of its playout in a position's score.
    #[arg(long, default_value_t = 0.0)]
    later: f32,
    /// The share of the positions that are read, drawn at random: more games in
    /// the same memory.
    #[arg(long, default_value_t = 1.0)]
    thin: f32,
    /// The share of a step's positions that are leaves of searches (the bot's
    /// mode `playouts --leaves`), which only the teachers score.
    #[arg(long, default_value_t = Settings::default().leaves, requires = "teach")]
    leaves: f32,
    /// The weight, for leaves, of the loss of how those of one search compare.
    #[arg(long, default_value_t = Settings::default().apart, requires = "leaves")]
    apart: f32,
    /// The share of its slope that a unit out of 0 to 1 learns by.
    #[arg(long, default_value_t = Settings::default().leak)]
    leak: f32,
    /// The units of the first layer are squared.
    #[arg(long, action = clap::ArgAction::Set, default_value_t = false, conflicts_with = "init")]
    squared: bool,
    /// The first layer sees the position from both sides, with the same weights.
    #[arg(long, action = clap::ArgAction::Set, default_value_t = false, conflicts_with = "init")]
    both: bool,
    /// The network does not read the most each side can lose to one cut, which
    /// takes the bot long to find: a constant stands for both.
    #[arg(long, action = clap::ArgAction::Set, default_value_t = false)]
    no_cuts: bool,
    /// The share of a step's positions that are two plans of one search, one
    /// that won its game and one that lost it.
    #[arg(long, default_value_t = Settings::default().duels, requires = "duel")]
    duels: f32,
    /// The weight, for those, of the loss of telling which one won.
    #[arg(long, default_value_t = Settings::default().duel, requires = "duels")]
    duel: f32,
    /// The share of the search's scores, in place of the results, in what those
    /// learn.
    #[arg(long, default_value_t = Settings::default().scored, requires = "duels")]
    scored: f32,
    /// The share, beside the score's loss, of that of the land each area's side
    /// wins or loses a few turns later, which only the training predicts.
    #[arg(long, default_value_t = Settings::default().land)]
    land: f32,
    /// How many turns later.
    #[arg(long, default_value_t = Settings::default().ahead)]
    ahead: u8,
    /// The share of themselves, times the rate, that the weights lose each step.
    #[arg(long, default_value_t = Settings::default().decay)]
    decay: f32,
    #[arg(long, default_value_t = Settings::default().steps)]
    steps: usize,
    /// Positions a step.
    #[arg(long, default_value_t = Settings::default().batch)]
    batch: usize,
    /// The learning rate at the first step.
    #[arg(long, default_value_t = Settings::default().rate)]
    rate: f32,
    /// The learning rate at the last step.
    #[arg(long, default_value_t = Settings::default().last_rate)]
    last_rate: f32,
    /// The share of the mean of the weights that each step keeps.
    #[arg(long, default_value_t = Settings::default().mean)]
    mean: f32,
    #[arg(long, default_value_t = Settings::default().seed)]
    seed: u64,
    /// Threads, all the processors' by default.
    #[arg(long)]
    threads: Option<usize>,
}

#[derive(Args)]
struct Pack {
    /// Files of positions, or folders: a few thousand positions are drawn, to
    /// choose how finely each weight is kept.
    #[arg(long, required = true, num_args = 1..)]
    data: Vec<PathBuf>,
    /// The module to write.
    #[arg(long)]
    out: PathBuf,
    /// Where the networks come from, for the module's first line.
    #[arg(long)]
    source: String,
    /// The step to which the weights are rounded; larger takes less room.
    #[arg(long, default_value_t = 0.0025)]
    step: f32,
    /// The networks, in the order in which the bot reads them; `FILE:STEP`
    /// for another step than `--step`, `FILE:STEP:PAIRS` to keep that many pairs
    /// of units.
    #[arg(required = true)]
    networks: Vec<String>,
}

/// The files of `paths`, the `.bin` ones of the folders in the order of their
/// names.
fn files(paths: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    for path in paths {
        if !path.is_dir() {
            out.push(path.clone());
            continue;
        }
        let entries =
            std::fs::read_dir(path).map_err(|err| format!("{}: {err}", path.display()))?;
        let mut found: Vec<PathBuf> = entries
            .filter_map(|entry| Some(entry.ok()?.path()))
            .filter(|path| path.is_dir() || path.extension().is_some_and(|end| end == "bin"))
            .collect();
        found.sort();
        out.extend(files(&found)?);
    }
    Ok(out)
}

/// Reads `FIRST-LAST`.
fn turns(text: &str) -> Result<(u8, u8), String> {
    let (first, last) = text.split_once('-').ok_or("not FIRST-LAST")?;
    let turn = |text: &str| text.parse().map_err(|_| format!("{text}: not a turn"));
    Ok((turn(first)?, turn(last)?))
}

/// What stands for the cuts with `--no-cuts`, about their mean: `NO_CUTS` of
/// the bot's `src/net.rs`.
const NO_CUTS: i16 = 10;

fn fit(args: Fit) -> Result<(), String> {
    let clock = Instant::now();
    let mut records = fit::read(&files(&args.data)?, args.thin)?;
    if let Some((first, last)) = args.turns {
        records.retain(|record| (first..=last).contains(&record.turn));
    }
    println!(
        "{} positions read in {:.0} s",
        records.len(),
        clock.elapsed().as_secs_f32()
    );
    let threads = args
        .threads
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, std::num::NonZero::get));
    let settings = Settings {
        steps: args.steps,
        batch: args.batch,
        rate: args.rate,
        last_rate: args.last_rate,
        mean: args.mean,
        beside: args.beside,
        leaves: args.leaves,
        apart: args.apart,
        duels: args.duels,
        duel: args.duel,
        scored: args.scored,
        hard: args.hard,
        leak: args.leak,
        land: args.land,
        ahead: args.ahead,
        decay: args.decay,
        seed: args.seed,
        threads,
        ..Settings::default()
    };
    let kind = Kind {
        squared: args.squared,
        both: args.both,
    };
    let mut start = match &args.init {
        Some(path) => Weights::load(path)?,
        None if UNITS.contains(&args.units) => Weights::random(args.units, args.seed, kind),
        None => return Err(format!("--units {}: one of {UNITS:?}", args.units)),
    };
    let teachers = args
        .teach
        .iter()
        .map(|path| Weights::load(path))
        .collect::<Result<Vec<_>, _>>()?;
    let mut aims = (!teachers.is_empty()).then(|| fit::taught(&records, &teachers, threads));
    let apart = match &mut aims {
        Some(aims) if args.told > 0.0 || args.hard > 0.0 => {
            println!("a point of score is {:.5} units", fit::unit(aims, &records));
            fit::told(aims, &records, args.told)
        }
        _ => Vec::new(),
    };
    // Once the teachers, which read them, have seen the positions.
    if args.no_cuts {
        for record in &mut records {
            record.numbers[6..].fill(NO_CUTS);
        }
    }
    if let Some(count) = args.keep {
        pack::keep(&mut start, &records, count);
    }
    if args.later > 0.0 {
        if let Some(aims) = &mut aims {
            fit::later(aims, &records, args.later);
        } else {
            let mut labels = fit::scores(&records);
            fit::later(&mut labels, &records, args.later);
            for (record, label) in records.iter_mut().zip(labels) {
                record.score = (100.0 * label).round() as i16;
            }
        }
    }
    let (net, measure) = fit::train(
        start,
        &records,
        aims.as_deref(),
        &apart,
        &settings,
        |line| println!("{line}"),
    )?;
    net.save(&args.out)?;
    println!("{measure}, in {:.0} s", clock.elapsed().as_secs_f32());
    Ok(())
}

fn pack(args: Pack) -> Result<(), String> {
    let records = fit::read(&files(&args.data)?, 1.0)?;
    let some = pack::some(&records);
    let mut all = pack::Writer::default();
    for name in &args.networks {
        let mut parts = name.split(':');
        let path = parts.next().unwrap_or_default();
        let step = match parts.next() {
            Some(step) => step.parse().map_err(|_| format!("{name}: bad step"))?,
            None => args.step,
        };
        let net = Weights::load(path.as_ref())?;
        let count = match parts.next() {
            Some(count) => count.parse().map_err(|_| format!("{name}: bad count"))?,
            None => net.units / 2,
        };
        let rounded = pack::write(&net, step, count, &some, &mut all)?;
        let blur = pack::blur(&net, &rounded, &some);
        println!(
            "{path}: {count} pairs of {}, {blur:.2} points off",
            net.units / 2
        );
    }
    let module = pack::module(&all.finish(), &args.source);
    println!("{} characters", module.encode_utf16().count());
    std::fs::write(&args.out, module).map_err(|err| format!("{}: {err}", args.out.display()))
}

fn main() -> ExitCode {
    // A thread that panics would leave the others waiting for it.
    let report = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        report(panic);
        std::process::exit(101);
    }));
    let done = match Cli::parse().command {
        Command::Fit(args) => fit(args),
        Command::Pack(args) => pack(args),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("ice-and-fire-trainer: {err}");
            ExitCode::FAILURE
        }
    }
}
