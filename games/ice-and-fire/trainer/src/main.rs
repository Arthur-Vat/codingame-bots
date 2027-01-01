//! `ice-and-fire-trainer`: fits the plan bot's networks and packs them
//! (`games/ice-and-fire/guides/training.md`). Run with `--help`.

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use clap::{Args, Parser, Subcommand};
use ice_and_fire_trainer::fit::{self, Settings};
use ice_and_fire_trainer::inputs;
use ice_and_fire_trainer::judge::{searched, Judged, Quality, PHASES};
use ice_and_fire_trainer::net::{Kind, Weights, UNITS};
use ice_and_fire_trainer::pack;
use ice_and_fire_trainer::record::{flag, Record};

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
    /// Says how good networks are at telling the winner, by phase of the game.
    Judge(Judge),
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
    /// The first and the last turn whose positions are learnt, as `1-8`.
    #[arg(long, value_parser = turns, conflicts_with = "leaves")]
    turns: Option<(u8, u8)>,
    /// Scratch: the bot's formula, in percent of its usual share, is added to the output
    /// while the network learns; the files of `--seen` hold it.
    #[arg(long, default_value_t = 0)]
    formula: u32,
    /// Networks whose mean output is learnt, in place of scores and results.
    #[arg(long, value_delimiter = ',')]
    teach: Vec<PathBuf>,
    /// A folder with the files of `--data` where what the bot knows of each position was
    /// found again, which the network learns from; the teachers read those of `--data`.
    #[arg(long)]
    seen: Option<PathBuf>,
    /// The share of the results beside the teachers' mean; without teachers it is 3.
    #[arg(long, default_value_t = Settings::default().beside, requires = "teach")]
    beside: f32,
    /// The share of the later turns of its playout in a position's score.
    #[arg(long, default_value_t = 0.0)]
    later: f32,
    /// The share of the positions that are read, drawn at random: more games in
    /// the same memory.
    #[arg(long, default_value_t = 1.0)]
    thin: f32,
    /// Learn the positions whose HQ is threatened only from the files whose
    /// path holds this text, such as the folder of the newest bot's games, or
    /// one of several texts separated by commas.
    #[arg(long)]
    threats: Option<String>,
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
    /// The network makes boards of its own from what each cell holds (E229).
    #[arg(long, action = clap::ArgAction::Set, default_value_t = false)]
    mixed: bool,
    /// Muon moves the matrices of weights, in place of Adam (E229).
    #[arg(long, action = clap::ArgAction::Set, default_value_t = false)]
    muon: bool,
    /// The network to start from is rounded for the bot at each step, as `pack` would
    /// with this step, and learns to make up for it; `pack` then writes it as it is,
    /// with `exact` for its step.
    #[arg(long, requires = "init")]
    round: Option<f32>,
    /// The pairs of units that it keeps, all by default.
    #[arg(long, requires = "round")]
    pairs: Option<usize>,
    /// The network does not read the most each side can lose to one cut, which
    /// takes the bot long to find: a constant stands for both.
    #[arg(long, action = clap::ArgAction::Set, default_value_t = false)]
    no_cuts: bool,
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
struct Judge {
    /// Files of positions, or folders whose `.bin` files are read; those of the
    /// games that every training keeps aside are judged on.
    #[arg(long, required = true, num_args = 1..)]
    data: Vec<PathBuf>,
    /// Judges on as many positions of the other games too, those learnt from.
    #[arg(long)]
    learnt: bool,
    #[arg(long)]
    threads: Option<usize>,
    /// The networks; `FILE:no-cuts` for one trained with `--no-cuts`.
    #[arg(required = true)]
    networks: Vec<String>,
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
    /// of units, `FILE:STEP:PAIRS:no-cuts` for one trained with `--no-cuts`.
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

/// How many threads the machine runs at once.
fn processors() -> usize {
    std::thread::available_parallelism().map_or(1, std::num::NonZero::get)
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

fn hide_cuts(records: &mut [Record]) {
    for record in records {
        record.numbers[6..].fill(NO_CUTS);
    }
}

fn fit(args: Fit) -> Result<(), String> {
    let clock = Instant::now();
    let mut records = fit::read(&files(&args.data)?, args.thin, args.threats.as_deref())?;
    if let Some((first, last)) = args.turns {
        records.retain(|record| (first..=last).contains(&record.turn));
    }
    println!(
        "{} positions read in {:.0} s",
        records.len(),
        clock.elapsed().as_secs_f32()
    );
    let threads = args.threads.unwrap_or_else(processors);
    let mut settings = Settings {
        steps: args.steps,
        batch: args.batch,
        rate: args.rate,
        last_rate: args.last_rate,
        mean: args.mean,
        beside: args.beside,
        leaves: args.leaves,
        apart: args.apart,
        leak: args.leak,
        land: args.land,
        ahead: args.ahead,
        decay: args.decay,
        muon: args.muon,
        seed: args.seed,
        threads,
        ..Settings::default()
    };
    let kind = Kind {
        squared: args.squared,
        both: args.both,
        mixed: args.mixed,
    };
    let start = match &args.init {
        Some(path) if args.mixed => Weights::load(path)?.mixed(args.seed),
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
    // Once the teachers, which read them, have seen the positions.
    if let Some(seen) = &args.seen {
        records.clear();
        records.shrink_to_fit();
        let [data] = &args.data[..] else {
            return Err("--seen needs one folder of --data".into());
        };
        records = fit::read_as(
            &files(&args.data)?,
            args.thin,
            args.threats.as_deref(),
            |path| seen.join(path.strip_prefix(data).unwrap_or(path)),
        )?;
        if let Some((first, last)) = args.turns {
            records.retain(|record| (first..=last).contains(&record.turn));
        }
        println!("{} positions read again", records.len());
    }
    ice_and_fire_trainer::record::FORMULA.store(args.formula, std::sync::atomic::Ordering::Relaxed);
    if args.no_cuts {
        hide_cuts(&mut records);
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
    let mut start = start;
    if let Some(step) = args.round {
        let every = (records.len() / SOME).max(1);
        let some: Vec<Record> = records.iter().step_by(every).copied().collect();
        let plan = pack::plan(&start, step, args.pairs.unwrap_or(start.units / 2), &some);
        settings.grid = plan.grid();
        start = plan.net;
    }
    let (net, measure) = fit::train(start, &records, aims.as_deref(), &settings, |line| {
        println!("{line}")
    })?;
    net.save(&args.out)?;
    report(&net, &records, threads);
    println!("{measure}, in {:.0} s", clock.elapsed().as_secs_f32());
    Ok(())
}

/// The heads of the table of [`Quality`], two lines.
fn heads() -> String {
    let columns = Quality::HEAD.matches('|').count() + 1;
    format!(
        "| Turns | Network {}\n{}|",
        Quality::HEAD,
        "|---".repeat(columns)
    )
}

/// A network's row in it for one of [`PHASES`].
fn row(name: &str, judged: &Judged, at: usize) -> String {
    let first = PHASES[at].max(1);
    format!("| from {first} | {name} {}", judged.phases[at].quality())
}

const UNIT_HEADS: &str = "| Network | Close positions in the right order | Units that vary | On or off | Never on | Between 0 and 1 at a time |
|---|---|---|---|---|---|";

fn unit_row(name: &str, judged: &Judged) -> String {
    let close = 100.0 * judged.close();
    if judged.units.is_empty() {
        return format!("| {name} | {close:.2}% | | | | |");
    }
    let [vary, switch, dead, mean] = judged.working().map(|share| 100.0 * share);
    format!("| {name} | {close:.2}% | {vary:.0}% | {switch:.0}% | {dead:.0}% | {mean:.1}% |")
}

/// The most positions that a training's own report judges on, about.
const REPORTED: usize = 400_000;

/// Prints what [`judge`] does, for one network and the games kept aside.
fn report(net: &Weights, records: &[Record], threads: usize) {
    let kept = |record: &&Record| fit::aside(record) && record.flags & flag::LEAF == 0;
    let every = records
        .iter()
        .filter(kept)
        .count()
        .div_ceil(REPORTED)
        .max(1) as u32;
    // Whole searches, whose games are compared with each other.
    let some = |record: &&Record| kept(record) && (record.start / fit::ASIDE).is_multiple_of(every);
    let some: Vec<Record> = records.iter().filter(some).copied().collect();
    let mut judged = Judged::default();
    judged.read(net, &some, threads);
    println!("\n{}", heads());
    println!("| all | this one {}", judged.whole().quality());
    (0..PHASES.len()).for_each(|at| println!("{}", row("this one", &judged, at)));
    println!("\n{UNIT_HEADS}\n{}\n", unit_row("this one", &judged));
}

/// Scratch: the file of the same name in the folder `SEEN`, if it is given.
fn again(path: &std::path::Path) -> PathBuf {
    match std::env::var_os("SEEN") {
        Some(seen) => PathBuf::from(seen).join(path.file_name().unwrap_or_default()),
        None => path.to_path_buf(),
    }
}

fn judge(args: &Judge) -> Result<(), String> {
    if let Some(share) = std::env::var("FORMULA").ok().and_then(|share| share.parse().ok()) {
        ice_and_fire_trainer::record::FORMULA.store(share, std::sync::atomic::Ordering::Relaxed);
    }
    let threads = args.threads.unwrap_or_else(processors);
    let nets = (args.networks.iter())
        .map(|name| match name.strip_suffix(":no-cuts") {
            Some(path) => Ok((path, Weights::load(path.as_ref())?, true)),
            None => Ok((name.as_str(), Weights::load(name.as_ref())?, false)),
        })
        .collect::<Result<Vec<_>, String>>()?;
    // Scratch: LESS="51,52;53,54" judges each network again without these boards.
    let mut nets = nets;
    for part in std::env::var("LESS")
        .unwrap_or_default()
        .split(';')
        .filter(|p| !p.is_empty())
    {
        for (name, net, hidden) in nets.clone().into_iter().filter(|n| !n.0.contains('~')) {
            let mut net = net;
            for plane in part.split(',') {
                net.without(plane.parse().expect("a board"));
            }
            nets.push((format!("{name}~{part}").leak(), net, hidden));
        }
    }
    let groups = 1 + usize::from(args.learnt);
    // By group, aside then learnt: the searches' own scores, then each network.
    let mut judged = vec![vec![Judged::default(); 1 + nets.len()]; groups];
    // A file at a time: only a small part of it stays.
    for path in files(&args.data)? {
        let all = fit::read_as(&[path], 1.0, None, again)?;
        let (mut aside, mut learnt): (Vec<Record>, Vec<Record>) = all
            .into_iter()
            .filter(|record| record.flags & flag::LEAF == 0)
            .partition(fit::aside);
        let every = (learnt.len() / aside.len().max(1)).max(1);
        learnt = learnt.into_iter().step_by(every).collect();
        for (records, judged) in [&mut aside, &mut learnt].into_iter().zip(&mut judged) {
            let (search, others) = judged.split_first_mut().expect("the searches at least");
            let odds: Vec<f32> = records.iter().map(searched).collect();
            search.add(records, &odds);
            for hidden in [false, true] {
                if hidden {
                    hide_cuts(records);
                }
                for ((_, net, _), judged) in (nets.iter().zip(&mut *others))
                    .filter(|((_, _, no_cuts), _)| *no_cuts == hidden)
                {
                    judged.read(net, records, threads);
                }
            }
        }
    }
    let names = || std::iter::once("the formula").chain(nets.iter().map(|net| net.0));
    println!("{}", heads());
    for (judged, of) in judged.iter().zip(["all", "all, learnt from"]) {
        for (name, judged) in names().zip(judged) {
            println!("| {of} | {name} {}", judged.whole().quality());
        }
    }
    for at in 0..PHASES.len() {
        for (name, judged) in names().zip(&judged[0]) {
            println!("{}", row(name, judged, at));
        }
    }
    println!("\n{UNIT_HEADS}");
    for (name, judged) in names().zip(&judged[0]) {
        println!("{}", unit_row(name, judged));
    }
    Ok(())
}

/// About how many positions say what the rows of a network multiply.
const SOME: usize = 12_000;

fn pack(args: Pack) -> Result<(), String> {
    let records = fit::read_as(&files(&args.data)?, 1.0, None, again)?;
    // A bitboard that is empty in all of them would seem to multiply nothing, and its
    // weights would all be rounded to 0 (E229).
    let mut met = [false; inputs::PLANES];
    for record in &records {
        for (met, board) in met.iter_mut().zip(inputs::planes(record)) {
            *met |= !inputs::is_empty(board);
        }
    }
    if let Some(plane) = met.iter().position(|met| !met) {
        return Err(format!(
            "no position has the bitboard {plane}: is SEEN set?"
        ));
    }
    let some: Vec<_> = records
        .iter()
        .step_by((records.len() / SOME).max(1))
        .copied()
        .collect();
    let mut all = pack::Writer::default();
    for name in &args.networks {
        let mut parts = name.split(':');
        let path = parts.next().unwrap_or_default();
        let step = match parts.next() {
            Some("exact") => 0.0,
            Some(step) => step.parse().map_err(|_| format!("{name}: bad step"))?,
            None => args.step,
        };
        let net = Weights::load(path.as_ref())?;
        let count = match parts.next() {
            Some(count) => count.parse().map_err(|_| format!("{name}: bad count"))?,
            None => net.units / 2,
        };
        let mut some = some.clone();
        let mut parts_hidden = false;
        match parts.next() {
            Some("no-cuts") => {
                parts_hidden = true;
                hide_cuts(&mut some);
            }
            None => (),
            Some(_) => return Err(format!("{name}: only no-cuts follows the pairs")),
        }
        let plan = if step == 0.0 {
            pack::plan_rounded(&net, &some)
        } else {
            pack::plan(&net, step, count, &some)
        };
        let rounded = plan.write(&mut all)?;
        let blur = pack::blur(&net, &rounded, &some);
        if let Ok(dir) = std::env::var("ROUNDED") {
            let file = std::path::Path::new(path).file_name().unwrap_or_default();
            rounded.save(&PathBuf::from(dir).join(file))?;
        }
        if let Ok(check) = std::env::var("CHECK") {
            let of = |path: &std::path::Path| {
                PathBuf::from(&check).join(path.file_name().unwrap_or_default())
            };
            let mut seen = fit::read_as(&files(&args.data)?, 1.0, None, of)?;
            seen.truncate(20_000);
            if parts_hidden {
                hide_cuts(&mut seen);
            }
            println!(
                "on the positions of {check}: {:.2} points off",
                pack::blur(&net, &rounded, &seen)
            );
            for plane in [1, 5, 16, 18, 45, 51, 52, 53, 54, 55, 57, 59, 65, 71, 75, 78] {
                let width = net.units / 2;
                let rows = plane * 8 * width..(plane + 1) * 8 * width;
                let size = |net: &Weights| {
                    let sum: f32 = net.values[rows.clone()].iter().map(|x| x * x).sum();
                    sum.sqrt()
                };
                print!("{plane}: {:.2}/{:.2} ", size(&rounded), size(&net));
            }
            println!();
        }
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
        Command::Judge(args) => judge(&args),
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
