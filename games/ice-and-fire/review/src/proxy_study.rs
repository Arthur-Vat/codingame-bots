//! `opening-study`: the report of a self-play study of alternative openings
//! (`opening-proxy`): the plan bot against itself on the same maps, one side's
//! opening replaced by an alternative before the bot's handover.
//!
//! The directory holds, for each alternative A, `A.jsonl` (the lines of
//! `arena match --out`, A being the first bot) and `records-A/` (the games'
//! records). The same arena seed for every alternative gives the same maps
//! and seats pair by pair, so a game is identified by its map seed and A's
//! seat. The report (`README.md` in the directory) gives, per alternative,
//! the result, the games won or lost against what `pass` (the control) did
//! on the same game, and how well the approach measures at the handover turn
//! (`approach::differences`, the z-scored score as in `codingame-approach`)
//! agree with the results within a map and seat.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use cg_arena::summary::Summary;
use cg_arena::tournament::GameRecord;
use ice_and_fire_opening::middle;

use crate::approach::{differences, MEASURES};
use crate::proxy::HANDOVER_TURN;
use crate::replay::map_records;

/// The alternative that is the control.
const CONTROL: &str = "pass";

/// A game: the map's seed and the seat of the alternative.
pub type Key = (u64, usize);

/// A game's result for the alternative: 1 won, 0.5 drawn, 0 lost.
#[derive(Clone, Copy, Debug)]
pub struct Played {
    pub score: f64,
}

/// One alternative's games and approach measures.
pub struct Alternative {
    pub name: String,
    pub summary: Summary,
    pub games: BTreeMap<Key, Played>,
    /// The differences at our side's handover turn, by game.
    pub measures: BTreeMap<Key, [i64; 5]>,
    /// Games with no handover turn of ours (over before it).
    pub no_handover: usize,
}

/// The lines of an `--out` file.
fn read_lines(path: &Path, name: &str) -> Result<(Summary, BTreeMap<Key, Played>), String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut summary = Summary::new([name.to_string(), "opponent".to_string()]);
    let mut games = BTreeMap::new();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let record: GameRecord =
            serde_json::from_str(line).map_err(|e| format!("{}: {e}", path.display()))?;
        summary.add(&record);
        let seat = usize::from(record.swapped);
        let score = match record.game.winner {
            Some(w) if w == seat => 1.0,
            Some(_) => 0.0,
            None => 0.5,
        };
        games.insert((record.game.seed, seat), Played { score });
    }
    Ok((summary, games))
}

/// The differences at the first turn of `seat` from which the plan bot's
/// opening is over: its handover turn, or the middle game
/// (`proxy::Proxy::answer`).
fn handover(game: &crate::replay::Game, seat: usize) -> Option<[i64; 5]> {
    game.steps
        .iter()
        .filter(|s| s.state.to_act() == seat)
        .find(|s| s.state.game_turn() >= HANDOVER_TURN || middle::reached(&s.state))
        .map(|s| differences(&s.state, seat))
}

fn load_alternative(dir: &Path, name: &str, jobs: usize) -> Result<Alternative, String> {
    let (summary, games) = read_lines(&dir.join(format!("{name}.jsonl")), name)?;
    let records = dir.join(format!("records-{name}"));
    let mut paths: Vec<PathBuf> = fs::read_dir(&records)
        .map_err(|e| format!("{}: {e}", records.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    paths.sort();
    let found = map_records(&paths, jobs, |game| {
        let seat = game.record.players.iter().position(|p| p.name == name)?;
        Some(((game.record.seed, seat), handover(game, seat)))
    })?;
    let mut measures = BTreeMap::new();
    let mut no_handover = 0;
    for (key, diffs) in found.into_iter().flatten() {
        match diffs {
            Some(d) => {
                measures.insert(key, d);
            }
            None => no_handover += 1,
        }
    }
    Ok(Alternative {
        name: name.to_string(),
        summary,
        games,
        measures,
        no_handover,
    })
}

/// The 95% Wilson interval of `score` points in `n` games.
pub fn wilson(score: f64, n: f64) -> (f64, f64) {
    if n <= 0.0 {
        return (0.0, 1.0);
    }
    let p = score / n;
    let z = 1.96_f64;
    let denom = 1.0 + z * z / n;
    let centre = (p + z * z / (2.0 * n)) / denom;
    let half = z * (p * (1.0 - p) / n + z * z / (4.0 * n * n)).sqrt() / denom;
    ((centre - half).max(0.0), (centre + half).min(1.0))
}

/// Games better for `a` than for `b` and the reverse, in the games both
/// played, by seat: `[[a better, b better]; 2]`, a win against a loss only.
pub fn paired(a: &BTreeMap<Key, Played>, b: &BTreeMap<Key, Played>) -> [[usize; 2]; 2] {
    let mut out = [[0; 2]; 2];
    for (key, x) in a {
        let Some(y) = b.get(key) else { continue };
        if x.score == 1.0 && y.score == 0.0 {
            out[key.1][0] += 1;
        } else if x.score == 0.0 && y.score == 1.0 {
            out[key.1][1] += 1;
        }
    }
    out
}

/// A game of the study: its result and its measures, the z-scored score last.
pub struct Sample {
    pub key: Key,
    pub won: bool,
    pub values: [f64; 6],
}

/// The samples of the games won or lost, with every measure signed so that
/// higher is better and the z-scored score (the mean of the five z-scores)
/// last.
pub fn samples(alternatives: &[Alternative]) -> Vec<Sample> {
    let mut rows: Vec<(Key, bool, [i64; 5])> = Vec::new();
    for alt in alternatives {
        for (key, diffs) in &alt.measures {
            if let Some(played) = alt.games.get(key) {
                if played.score != 0.5 {
                    rows.push((*key, played.score == 1.0, *diffs));
                }
            }
        }
    }
    let n = rows.len().max(1) as f64;
    let mut z = [(0.0, 1.0); 5];
    for (k, entry) in z.iter_mut().enumerate() {
        let mean = rows.iter().map(|r| r.2[k] as f64).sum::<f64>() / n;
        let var = rows
            .iter()
            .map(|r| (r.2[k] as f64 - mean).powi(2))
            .sum::<f64>()
            / n;
        *entry = (mean, if var > 0.0 { var.sqrt() } else { f64::INFINITY });
    }
    rows.into_iter()
        .map(|(key, won, diffs)| {
            let mut values = [0.0; 6];
            for k in 0..5 {
                values[k] = MEASURES[k].1 * diffs[k] as f64;
                values[5] += MEASURES[k].1 * (diffs[k] as f64 - z[k].0) / z[k].1 / 5.0;
            }
            Sample { key, won, values }
        })
        .collect()
}

/// Per measure (the five, then the score): of the pairs of games on the same
/// map and seat with different results (one won, one lost) and different
/// values, the pairs in which the game with the better value is the won one,
/// and all such pairs.
pub fn discordant(samples: &[Sample]) -> [(usize, usize); 6] {
    let mut groups: BTreeMap<Key, Vec<&Sample>> = BTreeMap::new();
    for s in samples {
        groups.entry(s.key).or_default().push(s);
    }
    let mut out = [(0, 0); 6];
    for group in groups.values() {
        for (i, a) in group.iter().enumerate() {
            for b in &group[i + 1..] {
                if a.won == b.won {
                    continue;
                }
                let (won, lost) = if a.won { (a, b) } else { (b, a) };
                for (k, entry) in out.iter_mut().enumerate() {
                    if won.values[k] == lost.values[k] {
                        continue;
                    }
                    entry.1 += 1;
                    if won.values[k] > lost.values[k] {
                        entry.0 += 1;
                    }
                }
            }
        }
    }
    out
}

/// The report.
pub fn report(alternatives: &[Alternative]) -> String {
    let mut out = String::from("# Opening study: alternatives against the plan bot\n\n");
    out.push_str("Each alternative A plays the plan bot's side through `opening-proxy`: before the handover (game turn 7, or the middle game) its opening replaces the bot's, then the bot plays; its opponent is the plan bot unchanged. The same maps and seats for every alternative, pair by pair.\n\n");
    out.push_str("## Results\n\n| alternative | games | win rate | 95% interval | Elo | 95% Elo interval | A timeouts | A other faults | opponent timeouts | opponent other faults |\n|---|---:|---:|---|---:|---|---:|---:|---:|---:|\n");
    for alt in alternatives {
        let s = &alt.summary;
        let n = f64::from(s.games());
        let points = f64::from(s.wins) + f64::from(s.draws) / 2.0;
        let (low, high) = wilson(points, n);
        let elo = s.elo().map_or(("n/a".to_string(), "n/a".to_string()), |e| {
            (
                format!("{:+.0}", e.elo),
                format!("{:+.0} to {:+.0}", e.low, e.high),
            )
        });
        let _ = writeln!(
            out,
            "| {} | {} | {:.1}% | {:.1}% to {:.1}% | {} | {} | {} | {} | {} | {} |",
            alt.name,
            s.games(),
            if n > 0.0 { 100.0 * points / n } else { 0.0 },
            100.0 * low,
            100.0 * high,
            elo.0,
            elo.1,
            s.faults[0].timeouts,
            s.faults[0].crashes + s.faults[0].invalid,
            s.faults[1].timeouts,
            s.faults[1].crashes + s.faults[1].invalid,
        );
    }
    if let Some(control) = alternatives.iter().find(|a| a.name == CONTROL) {
        out.push_str("\n## Against the control, game by game\n\nThe same map and seat of A, `pass` having played them; a win against a loss only; drawn games are left out.\n\n| alternative | A won, pass lost (seat 0) | pass won, A lost (seat 0) | A won, pass lost (seat 1) | pass won, A lost (seat 1) | net |\n|---|---:|---:|---:|---:|---:|\n");
        for alt in alternatives.iter().filter(|a| a.name != CONTROL) {
            let p = paired(&alt.games, &control.games);
            let net = (p[0][0] + p[1][0]) as i64 - (p[0][1] + p[1][1]) as i64;
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {} | {net:+} |",
                alt.name, p[0][0], p[0][1], p[1][0], p[1][1]
            );
        }
    }
    let all = samples(alternatives);
    let missing: usize = alternatives.iter().map(|a| a.no_handover).sum();
    let _ = write!(
        out,
        "\n## Approach measures at the handover\n\n{} games (won or lost) with a handover turn of A's side, {missing} without. The measures are A's minus the opponent's at A's first turn from game turn {HANDOVER_TURN} or the middle game, signed so that higher is better; the score is the mean of the five z-scores over these games. Within a map and seat the games of the alternatives are compared in pairs with different results and different values: the share of those pairs in which the game with the better value is the won one (50% means no signal).\n\n| measure | discordant pairs | better value won | share |\n|---|---:|---:|---:|\n",
        all.len()
    );
    let tally = discordant(&all);
    let names: Vec<&str> = MEASURES
        .iter()
        .map(|m| m.0)
        .chain(std::iter::once("score"))
        .collect();
    for (name, (good, total)) in names.iter().zip(tally) {
        let share = if total > 0 {
            format!("{:.1}%", 100.0 * good as f64 / total as f64)
        } else {
            "n/a".to_string()
        };
        let _ = writeln!(out, "| {name} | {total} | {good} | {share} |");
    }
    out
}

/// Runs the command: reads the alternatives of `dir`, writes `README.md`
/// there and returns it.
pub fn run(dir: &Path, jobs: usize) -> Result<String, String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            name.strip_suffix(".jsonl").map(str::to_string)
        })
        .collect();
    names.sort_by_key(|n| (n != CONTROL, n.clone()));
    let mut alternatives = Vec::new();
    for name in &names {
        alternatives.push(load_alternative(dir, name, jobs)?);
    }
    let text = report(&alternatives);
    fs::write(dir.join("README.md"), &text).map_err(|e| e.to_string())?;
    Ok(text)
}

#[cfg(test)]
mod tests;
