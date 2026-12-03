//! `codingame-test-day`: the result of a test day (ADR 0067), read from its
//! batch in the data directory: a candidate and the release played against
//! the same opponent on the same maps, both seating us first. Prints
//! Markdown.
//!
//! Each game of the batch that has a log is converted, checked and replayed
//! as `codingame` does (`profiles::prepare`); one that cannot be, or was
//! never played, is counted and left out. From our seat, seat 0 (test games
//! always seat us first), a game gives:
//!
//! - `win`: 1 for a win, 0.5 for a draw, 0 for a loss;
//! - `land`: our active cells ("owned and joined to the HQ", as the trace's
//!   `cells` column) minus the opponent's at the start of the first ply of
//!   game turn `T`, or in the final position if the game ended before.
//!
//! Per bot: the games, wins, draws and losses, the win rate (draws count
//! half) with its 95% Wilson interval, and the mean land with its standard
//! deviation. Then, over the maps both bots played (a map is an opponent and
//! the batch's map options, the n-th time that pair is played by each bot):
//! the mean of the candidate's minus the release's land and win, each with a
//! 95% percentile interval from resampling those maps with replacement
//! (seeded, so a rerun gives the same interval). Exact copies are not
//! removed: a candidate game equal to its release game counts. The pairing
//! assumes the batch's maps are distinct, as a test day's are (ADR 0063's
//! seeds, then fresh maps): with a map repeated, a game left out would shift
//! the later occurrences of that map.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use cg_core::rng::Rng;
use ice_and_fire_engine::Outcome;
use serde_json::Value;

use crate::profiles::{prepare, Entry};
use crate::replay::{replay, Game};
use cg_review::profile::GameMeta;

/// The z of a 95% interval.
const Z: f64 = 1.96;

/// Our seat in a test game.
const SEAT: usize = 0;

/// Who played a game of the batch.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Bot {
    Release,
    Candidate,
}

/// One game of the batch, read and replayed.
#[derive(Clone, Debug, PartialEq)]
pub struct Played {
    pub bot: Bot,
    pub opponent: String,
    pub options: String,
    pub win: f64,
    pub land: f64,
}

/// Our result of a game: 1, 0.5 or 0, or `None` if the log does not say.
pub fn win_of(game: &Game) -> Option<f64> {
    let winner = match game.end.outcome() {
        Some(Outcome::Win(w)) => Some(w),
        Some(Outcome::Draw) => return Some(0.5),
        None => game.record.winner,
    }?;
    Some(if winner == SEAT { 1.0 } else { 0.0 })
}

/// Our active cells minus the opponent's at the start of the first ply of
/// game turn `turn`, or in the final position if the game ended before.
pub fn land_at(game: &Game, turn: u32) -> f64 {
    let state = game
        .steps
        .iter()
        .find(|step| step.state.game_turn() == turn)
        .map_or(&game.end, |step| &step.state);
    f64::from(state.active(SEAT).count()) - f64::from(state.active(1 - SEAT).count())
}

/// The games left out, by reason: how many, and the first detail.
#[derive(Default, Debug)]
pub struct LeftOut(pub BTreeMap<&'static str, (usize, String)>);

impl LeftOut {
    fn add(&mut self, why: &'static str, detail: String) {
        let slot = self.0.entry(why).or_insert((0, detail));
        slot.0 += 1;
    }

    pub fn total(&self) -> usize {
        self.0.values().map(|(n, _)| n).sum()
    }
}

const NOT_PLAYED: &str = "never played (no game_id)";
const NO_LOG: &str = "no log in the data directory";
const UNREADABLE: &str = "log unreadable, or our engine disagrees with CodinGame";
const NO_RESULT: &str = "no result in the log";

/// The games of the batch file `batch`, read from `data/logs`, and those
/// left out.
pub fn read_games(data: &Path, batch: &Value, turn: u32) -> Result<(Vec<Played>, LeftOut), String> {
    let games = batch["games"].as_array().ok_or("the batch has no games")?;
    let mut played = Vec::new();
    let mut left = LeftOut::default();
    for game in games {
        let bot = match game["bot"].as_str() {
            None | Some("release") => Bot::Release,
            Some("candidate") => Bot::Candidate,
            Some(other) => return Err(format!("a game of the batch has the bot {other:?}")),
        };
        let Some(id) = game["game_id"].as_u64() else {
            left.add(NOT_PLAYED, String::new());
            continue;
        };
        let entry = Entry {
            meta: GameMeta {
                game_id: id,
                kind: "test".to_string(),
                our_seat: Some(SEAT),
                ..GameMeta::default()
            },
            names: Vec::new(),
        };
        let record = match prepare(data, &entry, "") {
            Ok((_, record)) => record,
            Err(e) if e.why.starts_with("no log at") => {
                left.add(NO_LOG, e.why);
                continue;
            }
            Err(e) => {
                left.add(UNREADABLE, format!("game {id}: {}", e.why));
                continue;
            }
        };
        let replayed = replay(&id.to_string(), record);
        let Some(win) = win_of(&replayed) else {
            left.add(NO_RESULT, format!("game {id}"));
            continue;
        };
        played.push(Played {
            bot,
            opponent: game["opponent"].as_str().unwrap_or("").to_string(),
            options: game["game_options"].as_str().unwrap_or("").to_string(),
            win,
            land: land_at(&replayed, turn),
        });
    }
    Ok((played, left))
}

/// The mean and the sample standard deviation (0 for fewer than 2 values).
pub fn mean_sd(values: &[f64]) -> (f64, f64) {
    let n = values.len() as f64;
    if values.is_empty() {
        return (f64::NAN, f64::NAN);
    }
    let mean = values.iter().sum::<f64>() / n;
    if values.len() < 2 {
        return (mean, 0.0);
    }
    let var = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1.0);
    (mean, var.sqrt())
}

/// The 95% Wilson interval of a rate of `score` out of `n`.
pub fn wilson(score: f64, n: usize) -> (f64, f64) {
    if n == 0 {
        return (f64::NAN, f64::NAN);
    }
    let n = n as f64;
    let p = score / n;
    let denom = 1.0 + Z * Z / n;
    let centre = (p + Z * Z / (2.0 * n)) / denom;
    let half = Z * (p * (1.0 - p) / n + Z * Z / (4.0 * n * n)).sqrt() / denom;
    ((centre - half).max(0.0), (centre + half).min(1.0))
}

/// One map both bots played: the candidate's minus the release's land and
/// win.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pair {
    pub land: f64,
    pub win: f64,
}

/// The maps both bots played. A map is an opponent and map options; if the
/// batch plays one several times, the n-th game of each bot pair up.
pub fn pairs(played: &[Played]) -> Vec<Pair> {
    type Key = (String, String, usize);
    let mut seen: BTreeMap<(Bot, String, String), usize> = BTreeMap::new();
    let mut maps: BTreeMap<Key, [Option<&Played>; 2]> = BTreeMap::new();
    for game in played {
        let nth = seen
            .entry((game.bot, game.opponent.clone(), game.options.clone()))
            .or_insert(0);
        let key = (game.opponent.clone(), game.options.clone(), *nth);
        *nth += 1;
        maps.entry(key).or_default()[game.bot as usize] = Some(game);
    }
    maps.values()
        .filter_map(|slots| match slots {
            [Some(release), Some(candidate)] => Some(Pair {
                land: candidate.land - release.land,
                win: candidate.win - release.win,
            }),
            _ => None,
        })
        .collect()
}

/// The 95% percentile interval of the mean of `values`, from `resamples`
/// draws of as many values with replacement, seeded by `seed`.
pub fn percentile_interval(values: &[f64], resamples: usize, seed: u64) -> (f64, f64) {
    if values.is_empty() || resamples == 0 {
        return (f64::NAN, f64::NAN);
    }
    let mut rng = Rng::new(seed);
    let n = values.len();
    let mut means: Vec<f64> = (0..resamples)
        .map(|_| {
            let sum: f64 = (0..n).map(|_| values[rng.below(n as u64) as usize]).sum();
            sum / n as f64
        })
        .collect();
    means.sort_by(f64::total_cmp);
    let low = ((resamples as f64) * 0.025).floor() as usize;
    let high = (((resamples as f64) * 0.975).ceil() as usize).clamp(1, resamples) - 1;
    (means[low.min(resamples - 1)], means[high])
}

fn count_of(played: &[Played], bot: Bot) -> Vec<&Played> {
    played.iter().filter(|g| g.bot == bot).collect()
}

/// The Markdown report of `played`.
pub fn report(
    batch: &Value,
    turn: u32,
    resamples: usize,
    seed: u64,
    played: &[Played],
    left: &LeftOut,
) -> String {
    let text = |key: &str| batch[key].as_str().unwrap_or("none").to_string();
    let mut out = String::new();
    let _ = writeln!(out, "# Test day: {}\n", text("name"));
    let _ = writeln!(out, "- Release: {}", text("release"));
    let _ = writeln!(out, "- Candidate: {}", text("candidate"));
    let _ = writeln!(
        out,
        "- Land: our active cells minus the opponent's at the start of game turn {turn} (the final position if the game ended before), seat 0"
    );
    let _ = writeln!(
        out,
        "- Win rate: wins plus half the draws over the games, with its 95% Wilson interval\n"
    );
    let _ = writeln!(
        out,
        "| bot | games | wins | draws | losses | win rate | 95% interval | land mean | land SD |"
    );
    let _ = writeln!(out, "|---|---|---|---|---|---|---|---|---|");
    for (bot, name) in [(Bot::Release, "release"), (Bot::Candidate, "candidate")] {
        let games = count_of(played, bot);
        if games.is_empty() && bot == Bot::Candidate && batch["candidate"].is_null() {
            continue;
        }
        let wins = games.iter().filter(|g| g.win == 1.0).count();
        let draws = games.iter().filter(|g| g.win == 0.5).count();
        let losses = games.len() - wins - draws;
        let score: f64 = games.iter().map(|g| g.win).sum();
        let (low, high) = wilson(score, games.len());
        let lands: Vec<f64> = games.iter().map(|g| g.land).collect();
        let (mean, sd) = mean_sd(&lands);
        let rate = score / games.len() as f64;
        let _ = writeln!(
            out,
            "| {name} | {} | {wins} | {draws} | {losses} | {rate:.3} | {low:.3} to {high:.3} | {mean:.2} | {sd:.2} |",
            games.len()
        );
    }
    let _ = writeln!(out, "\n## Paired by map\n");
    let paired = pairs(played);
    if paired.is_empty() {
        let _ = writeln!(out, "No map was played by both bots.");
    } else {
        let lands: Vec<f64> = paired.iter().map(|p| p.land).collect();
        let wins: Vec<f64> = paired.iter().map(|p| p.win).collect();
        let (land, _) = mean_sd(&lands);
        let (win, _) = mean_sd(&wins);
        let (land_low, land_high) = percentile_interval(&lands, resamples, seed);
        let (win_low, win_high) = percentile_interval(&wins, resamples, seed);
        let _ = writeln!(
            out,
            "{} maps were played by both bots. Candidate minus release, with a 95% percentile interval from {resamples} resamples of the maps (seed {seed}):\n",
            paired.len()
        );
        let _ = writeln!(out, "| measure | mean | 95% interval |");
        let _ = writeln!(out, "|---|---|---|");
        let _ = writeln!(
            out,
            "| land at game turn {turn} | {land:+.2} | {land_low:+.2} to {land_high:+.2} |"
        );
        let _ = writeln!(
            out,
            "| win rate | {win:+.3} | {win_low:+.3} to {win_high:+.3} |"
        );
    }
    let _ = writeln!(
        out,
        "\nExact copies are not removed: a candidate game equal to its release game counts in the paired comparison."
    );
    let _ = writeln!(out, "\n## Games left out: {}\n", left.total());
    if left.0.is_empty() {
        let _ = writeln!(out, "None.");
    }
    for (why, (count, detail)) in &left.0 {
        if detail.is_empty() {
            let _ = writeln!(out, "- {count}: {why}");
        } else {
            let _ = writeln!(out, "- {count}: {why} (first: {detail})");
        }
    }
    out
}

/// The report of the batch `name` of the data directory `data`.
pub fn run(
    data: &Path,
    name: &str,
    turn: u32,
    resamples: usize,
    seed: u64,
) -> Result<String, String> {
    if name.is_empty() || name.contains(['/', '\\']) || name.starts_with('.') {
        return Err(format!("not a batch name: {name:?}"));
    }
    let path = data.join("batches").join(format!("{name}.json"));
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let batch: Value =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let (played, left) = read_games(data, &batch, turn)?;
    Ok(report(&batch, turn, resamples, seed, &played, &left))
}

#[cfg(test)]
mod tests;
