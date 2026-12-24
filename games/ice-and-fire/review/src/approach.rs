//! `codingame-approach`: how far our opening's choice is from the best of
//! many alternative openings on the same map, by the measures that predicted
//! the result at the turns where the opening hands over to the search.
//!
//! A study of v037's CodinGame games found that the land share up to turn 8
//! barely predicts the result, but the approach does: the steps from a side's
//! nearest active cell to the enemy HQ (`reach`), the own cells the enemy can
//! take or cut with 30 gold (`exposed30`), the units with no enemy cell
//! within 2 steps (`inner_units`), the units on frontier cells
//! (`frontier_units`) and the active `cells`, ours minus the opponent's.
//!
//! For each of our games (read as `codingame-early` reads them) the real
//! game is replayed into our engine, and each **alternative** plays our side
//! from turn 1 while the opponent replays its real commands turn by turn, up
//! to the start of our ply of the compared turn: the same game turn for every
//! alternative of a game, the real game's middle-game turn for us
//! ([`ice_and_fire_opening::middle::reached`] at the start of our ply), or 7
//! if it had none, capped at 9.
//!
//! The alternatives:
//!
//! - `real`: our recorded commands;
//! - `bot-sym`, the bot's own opening as `bots/plan` builds it
//!   (`Planner::Solo` over the 27 weight sets of `solo::SETS`, with the bot's
//!   overrides, `SYMMETRIC_TIES` on), and `bot-asym`, the same with the ties
//!   off; the bot does not choose among the portfolio, its beam chooses a
//!   weight set every turn;
//! - `pfNN-sym` and `pfNN-asym`: the portfolio's set NN
//!   ([`ice_and_fire_opening::portfolio::PORTFOLIO`]) played every turn with
//!   the payback rule, `Params::symmetric` on and off.
//!
//! The approximations: the opponent's commands are replayed as recorded, not
//! chosen in answer to our moves. A unit id differs between alternatives
//! (ids are shared by the sides), so a recorded move is carried out on the
//! unit that the opponent trained at that point of the recording (the same
//! training order); a command the engine refuses, or whose unit does not
//! exist, is skipped and counted. The alternatives keep playing the opening
//! to the compared turn, whatever `middle::reached` says for them, and the
//! bot's opening plans without a deadline (beams of width 32), not within
//! CodinGame's turn time. The bot's constants are copied from
//! `bots/plan/src/main.rs`.
//!
//! An **approach score** combines the five differences (ours minus theirs):
//! each is turned into a z-score over all alternatives of all games, signed
//! so that higher is better (`reach`, `exposed30` and `frontier_units`
//! negated), and the five are averaged.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use ice_and_fire_engine::{Command, Outcome, State};
use ice_and_fire_opening::econ::{Buy, Params};
use ice_and_fire_opening::middle;
use ice_and_fire_opening::plan::Step;
use ice_and_fire_opening::planned::{Planned, Planner};
use ice_and_fire_opening::portfolio::PORTFOLIO;
use ice_and_fire_opening::solo::{self, Objective, Order};

use crate::profiles::{prepare, read_index, Request as Base};
use crate::replay::{replay, Game, Step as Ply};
use crate::trace::{board, metrics, side_metrics, Flow};

/// What `codingame-approach` is asked.
pub struct Request {
    pub data: PathBuf,
    pub me: String,
    pub kinds: Vec<String>,
    pub release: Option<String>,
    pub jobs: usize,
    pub out: PathBuf,
}

/// The measures, in the columns' order, and the sign that makes a higher
/// value better.
pub const MEASURES: [(&str, f64); 5] = [
    ("reach", -1.0),
    ("exposed30", -1.0),
    ("inner_units", 1.0),
    ("frontier_units", -1.0),
    ("cells", 1.0),
];

/// The compared turn when the real game had no middle game, and the cap.
pub const DEFAULT_TURN: u32 = 7;
pub const CAP_TURN: u32 = 9;

/// The opponent whose games are split from the others'.
const ZASMU: &str = "zasmu";

/// Where an alternative's commands come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// Our recorded commands.
    Real,
    /// The bot's opening, the ties symmetric or not.
    Bot(bool),
    /// A portfolio set, the ties symmetric or not.
    Portfolio(usize, bool),
}

/// An alternative opening for our side.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Alternative {
    pub name: String,
    pub source: Source,
}

/// The alternatives, in the order of the rows: `real` first, the bot's own
/// choice second.
pub fn alternatives() -> Vec<Alternative> {
    let tag = |symmetric: bool| if symmetric { "sym" } else { "asym" };
    let mut out = vec![
        Alternative {
            name: "real".to_string(),
            source: Source::Real,
        },
        Alternative {
            name: "bot-sym".to_string(),
            source: Source::Bot(true),
        },
        Alternative {
            name: "bot-asym".to_string(),
            source: Source::Bot(false),
        },
    ];
    for index in 0..PORTFOLIO.len() {
        for symmetric in [true, false] {
            out.push(Alternative {
                name: format!("pf{:02}-{}", index + 1, tag(symmetric)),
                source: Source::Portfolio(index, symmetric),
            });
        }
    }
    out
}

/// The bot's opening objective, as `bots/plan/src/main.rs` writes it.
const OBJECTIVE: Objective = Objective {
    cells: 3,
    income: 1,
    gold: 1,
    cut: 2,
    joints: 2,
    tips: 2,
    reach: 6,
    voronoi: 1,
    chokes: 0,
    assign: false,
    order: Order::Frontier { cap: 8 },
};

/// The plan bot's opening as it was from E095 until E189; v050 has none (E221).
pub fn bot_opening(symmetric: bool) -> Planned {
    let planner = Planner::Solo {
        turns: 9,
        width: 32,
        objective: OBJECTIVE,
        replan_from: 0,
    };
    let sets = solo::SETS
        .iter()
        .map(|&params| Params {
            safe_spot: u8::MAX,
            crowd: 2,
            horizon: 18,
            after_contact: 0,
            symmetric,
            ..params
        })
        .collect();
    Planned::new(planner, sets, Params::V003)
}

/// Replays recorded plies of one seat into another game: the ids of the
/// units it trained there, by the ids they had in the recording.
#[derive(Default)]
struct Replayer {
    ids: HashMap<u32, u32>,
}

impl Replayer {
    /// Plays the recorded `ply` into `state` (the seat to act is the
    /// ply's) and ends the turn; returns the commands refused.
    fn play(&mut self, state: &mut State, ply: &Ply) -> u32 {
        let mut real = ply.state.clone();
        let mut refused = 0;
        for &command in &ply.commands {
            let recorded_id = real.next_unit_id();
            if !real.apply(command) {
                // Not carried out in the recording either: not a command.
                continue;
            }
            let alt = match command {
                Command::Move { id, x, y } => {
                    self.ids.get(&id).map(|&id| Command::Move { id, x, y })
                }
                other => Some(other),
            };
            let id = state.next_unit_id();
            let done = alt.is_some_and(|c| state.apply(c));
            if done && matches!(command, Command::Train { .. }) {
                self.ids.insert(recorded_id, id);
            }
            if !done {
                refused += 1;
            }
            if state.outcome().is_some() {
                return refused;
            }
        }
        state.end_turn();
        refused
    }
}

/// The commands an alternative plays for the side to act in `state`: the
/// bot's opening keeps its plan in `planned` between turns (`None` makes it
/// on the first call) and thinks until `deadline` (`None`: its widest beam);
/// a portfolio set is played with the payback rule. `Source::Real` has no
/// commands here.
pub fn alternative_commands(
    state: &State,
    source: Source,
    planned: &mut Option<Planned>,
    deadline: Option<std::time::Instant>,
) -> Vec<Command> {
    match source {
        Source::Real => Vec::new(),
        Source::Bot(symmetric) => planned
            .get_or_insert_with(|| bot_opening(symmetric))
            .turn(state, deadline),
        Source::Portfolio(index, symmetric) => {
            let params = Params {
                symmetric,
                ..PORTFOLIO[index]
            };
            let step = Step {
                weights: 0,
                buy: Buy::Payback,
            };
            solo::commands(state, &[params], step)
        }
    }
}

/// The game turn at which the alternatives are compared.
pub fn compared_turn(game: &Game, seat: usize) -> u32 {
    let ours: Vec<&Ply> = game
        .steps
        .iter()
        .filter(|s| s.state.to_act() == seat)
        .collect();
    let wanted = ours
        .iter()
        .find(|s| middle::reached(&s.state))
        .map_or(DEFAULT_TURN, |s| s.state.game_turn())
        .min(CAP_TURN);
    // A game over before then: its last ply of ours.
    ours.iter()
        .map(|s| s.state.game_turn())
        .filter(|&t| t <= wanted)
        .max()
        .unwrap_or(1)
}

/// What an alternative came to: the state at the start of our ply of the
/// compared turn (or where the game ended) and the opponent's commands
/// refused.
pub fn play_alternative(game: &Game, seat: usize, turn: u32, source: Source) -> (State, u32) {
    let mut state = game.steps[0].state.clone();
    let opponent: Vec<&Ply> = game
        .steps
        .iter()
        .filter(|s| s.state.to_act() == 1 - seat)
        .collect();
    let ours: Vec<&Ply> = game
        .steps
        .iter()
        .filter(|s| s.state.to_act() == seat)
        .collect();
    let (mut theirs, mut mine) = (Replayer::default(), Replayer::default());
    let mut planned = None;
    let (mut their_ply, mut our_ply, mut refused) = (0, 0, 0);
    while state.outcome().is_none() {
        if state.to_act() == seat {
            if state.game_turn() >= turn {
                break;
            }
            match source {
                Source::Real => {
                    if let Some(ply) = ours.get(our_ply) {
                        mine.play(&mut state, ply);
                    } else {
                        state.play_turn(&[]);
                    }
                }
                Source::Bot(_) | Source::Portfolio(..) => {
                    let commands = alternative_commands(&state, source, &mut planned, None);
                    state.play_turn(&commands);
                }
            }
            our_ply += 1;
        } else {
            if let Some(ply) = opponent.get(their_ply) {
                refused += theirs.play(&mut state, ply);
            } else {
                state.play_turn(&[]);
            }
            their_ply += 1;
        }
    }
    (state, refused)
}

/// The five differences, ours minus the opponent's, of `state`.
pub fn differences(state: &State, seat: usize) -> [i64; 5] {
    let keys: Vec<String> = metrics().into_iter().map(|m| m.key).collect();
    let at = |name: &str| keys.iter().position(|k| k == name).expect("a known metric");
    let side = |s: usize| side_metrics(state, s, &Flow::default());
    let (ours, theirs) = (side(seat), side(1 - seat));
    MEASURES.map(|(name, _)| ours[at(name)] - theirs[at(name)])
}

/// One alternative's row.
pub struct Row {
    pub name: String,
    pub diffs: [i64; 5],
    pub score: f64,
    pub refused: u32,
    pub state: State,
}

/// One game's alternatives.
pub struct GameResult {
    pub game_id: String,
    pub opponent: String,
    pub seat: usize,
    pub won: Option<bool>,
    pub turn: u32,
    pub rows: Vec<Row>,
}

/// Plays every alternative of `game`, our side being `seat`.
pub fn study(game: &Game, seat: usize, opponent: &str, won: Option<bool>) -> GameResult {
    let turn = compared_turn(game, seat);
    let rows = alternatives()
        .into_iter()
        .map(|alt| {
            let (state, refused) = play_alternative(game, seat, turn, alt.source);
            Row {
                name: alt.name,
                diffs: differences(&state, seat),
                score: 0.0,
                refused,
                state,
            }
        })
        .collect();
    GameResult {
        game_id: game.name.clone(),
        opponent: opponent.to_string(),
        seat,
        won,
        turn,
        rows,
    }
}

/// Sets every row's score: the mean of the signed z-scores of its
/// differences over all rows of all games.
pub fn score(games: &mut [GameResult]) {
    let mut z = [(0.0, 1.0); 5];
    for (k, entry) in z.iter_mut().enumerate() {
        let values: Vec<f64> = games
            .iter()
            .flat_map(|g| g.rows.iter().map(move |r| r.diffs[k] as f64))
            .collect();
        if values.is_empty() {
            continue;
        }
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        let var = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / values.len() as f64;
        *entry = (mean, if var > 0.0 { var.sqrt() } else { f64::INFINITY });
    }
    for game in games {
        for row in &mut game.rows {
            row.score = (0..5)
                .map(|k| MEASURES[k].1 * (row.diffs[k] as f64 - z[k].0) / z[k].1)
                .sum::<f64>()
                / 5.0;
        }
    }
}

/// The CSV of the rows.
pub fn csv(games: &[GameResult]) -> String {
    let mut out = String::from("game_id,opponent,seat,won,turn,alternative");
    for (name, _) in MEASURES {
        let _ = write!(out, ",{name}");
    }
    out.push_str(",score,opponent_refused\n");
    for game in games {
        for row in &game.rows {
            let won = match game.won {
                Some(true) => "1",
                Some(false) => "0",
                None => "",
            };
            let _ = write!(
                out,
                "{},{},{},{won},{},{}",
                game.game_id, game.opponent, game.seat, game.turn, row.name
            );
            for d in row.diffs {
                let _ = write!(out, ",{d}");
            }
            let _ = writeln!(out, ",{:.4},{}", row.score, row.refused);
        }
    }
    out
}

fn signed(row: &Row, k: usize) -> f64 {
    MEASURES[k].1 * row.diffs[k] as f64
}

/// How one alternative ranks in a group of games.
#[derive(Default)]
struct Stats {
    games: usize,
    ranks: Vec<usize>,
    best: usize,
    score_gap: f64,
    gaps: [f64; 5],
}

fn stats(games: &[&GameResult], subject: usize) -> Stats {
    let mut s = Stats::default();
    for game in games {
        let mine = &game.rows[subject];
        let rank = 1 + game
            .rows
            .iter()
            .filter(|r| r.score > mine.score + 1e-9)
            .count();
        let top = game.rows.iter().map(|r| r.score).fold(f64::MIN, f64::max);
        s.games += 1;
        s.ranks.push(rank);
        s.best += usize::from(rank == 1);
        s.score_gap += top - mine.score;
        for k in 0..5 {
            let best = game
                .rows
                .iter()
                .map(|r| signed(r, k))
                .fold(f64::MIN, f64::max);
            s.gaps[k] += best - signed(mine, k);
        }
    }
    s
}

fn table(out: &mut String, groups: &[(&str, Vec<&GameResult>)], subject: usize) {
    out.push_str("| group | games | median rank | share best | score gap |");
    for (name, _) in MEASURES {
        let _ = write!(out, " {name} gap |");
    }
    out.push_str("\n|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|\n");
    for (name, games) in groups {
        let mut s = stats(games, subject);
        if s.games == 0 {
            let _ = writeln!(out, "| {name} | 0 | | | | | | | | |");
            continue;
        }
        s.ranks.sort_unstable();
        let n = s.games as f64;
        let _ = write!(
            out,
            "| {name} | {} | {} | {:.0}% | {:.2} |",
            s.games,
            s.ranks[s.ranks.len() / 2],
            100.0 * s.best as f64 / n,
            s.score_gap / n
        );
        for gap in s.gaps {
            let _ = write!(out, " {:.2} |", gap / n);
        }
        out.push('\n');
    }
}

/// The README.
pub fn readme(games: &[GameResult], left_out: usize) -> String {
    let alts = alternatives();
    let all: Vec<&GameResult> = games.iter().collect();
    let pick = |f: &dyn Fn(&GameResult) -> bool| -> Vec<&GameResult> {
        games.iter().filter(|g| f(g)).collect()
    };
    let groups: Vec<(&str, Vec<&GameResult>)> = vec![
        ("all", all.clone()),
        ("seat 0", pick(&|g| g.seat == 0)),
        ("seat 1", pick(&|g| g.seat == 1)),
        ("won", pick(&|g| g.won == Some(true))),
        ("lost", pick(&|g| g.won == Some(false))),
        ("vs zasmu", pick(&|g| g.opponent == ZASMU)),
        ("vs others", pick(&|g| g.opponent != ZASMU)),
    ];
    let mut out = String::from("# Approach: our opening against alternatives on the same map\n\n");
    let _ = writeln!(
        out,
        "{} games ({left_out} left out: no log, or our engine disagreed with CodinGame), {} alternatives each. \
Compared turn: the real game's middle-game turn for us, 7 if none, at most 9; each game's alternatives are compared at its one turn.\n",
        games.len(),
        alts.len()
    );
    out.push_str("Measures are ours minus the opponent's; the gaps are how much better (in the measure's own unit, signed so that higher is better) the best alternative of the game is than the subject, averaged over the games; the score gap is in z-score units (mean of the five signed z-scores). The rank counts the alternatives scoring strictly higher, plus one; the best share counts ties as best.\n\n");
    let refused: u64 = games
        .iter()
        .flat_map(|g| g.rows.iter())
        .map(|r| u64::from(r.refused))
        .sum();
    let rows = games.iter().map(|g| g.rows.len()).sum::<usize>().max(1);
    let real_refused: u32 = games.iter().map(|g| g.rows[0].refused).sum();
    let _ = writeln!(
        out,
        "Opponent commands refused: {real_refused} over all real-move replays (the engine accepts the recording), {:.2} per alternative on average.\n",
        refused as f64 / rows as f64
    );
    for (title, subject) in [
        ("Our real opening (`real`)", 0),
        (
            "The bot's own choice (`bot-sym`: the bot's opening as built, no portfolio)",
            1,
        ),
    ] {
        let _ = writeln!(out, "## {title}\n");
        table(&mut out, &groups, subject);
        out.push('\n');
    }
    out.push_str("## Alternatives by mean score and by how often they are best\n\n| alternative | mean score | games best | share best |\n|---|---:|---:|---:|\n");
    let mut lines: Vec<(f64, usize, usize)> = (0..alts.len())
        .map(|i| {
            let mean =
                games.iter().map(|g| g.rows[i].score).sum::<f64>() / games.len().max(1) as f64;
            let best = games
                .iter()
                .filter(|g| {
                    let top = g.rows.iter().map(|r| r.score).fold(f64::MIN, f64::max);
                    g.rows[i].score >= top - 1e-9
                })
                .count();
            (mean, best, i)
        })
        .collect();
    lines.sort_by(|a, b| b.1.cmp(&a.1).then(b.0.total_cmp(&a.0)));
    for (mean, best, i) in lines.iter().take(12) {
        let _ = writeln!(
            out,
            "| {} | {mean:.2} | {best} | {:.0}% |",
            alts[*i].name,
            100.0 * *best as f64 / games.len().max(1) as f64
        );
    }
    out.push_str("\n(Ties count for every alternative that reaches the best score.)\n\n## Examples\n\nThe three games where our real opening is furthest from the best alternative by score. Boards use the review's two-character cells.\n\n");
    let mut order: Vec<&GameResult> = games.iter().collect();
    let gap =
        |g: &GameResult| g.rows.iter().map(|r| r.score).fold(f64::MIN, f64::max) - g.rows[0].score;
    order.sort_by(|a, b| gap(b).total_cmp(&gap(a)));
    for game in order.iter().take(3) {
        let best = game
            .rows
            .iter()
            .max_by(|a, b| a.score.total_cmp(&b.score))
            .expect("rows");
        let _ = writeln!(
            out,
            "### Game {} (seat {}, vs {}, {}), turn {}\n",
            game.game_id,
            game.seat,
            game.opponent,
            match game.won {
                Some(true) => "won",
                Some(false) => "lost",
                None => "no winner",
            },
            game.turn
        );
        for row in [&game.rows[0], best] {
            let _ = writeln!(
                out,
                "{} (score {:.2}; {}):\n\n```",
                row.name,
                row.score,
                MEASURES
                    .iter()
                    .zip(row.diffs)
                    .map(|((n, _), d)| format!("{n} {d:+}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            for line in board(&row.state) {
                let _ = writeln!(out, "{line}");
            }
            out.push_str("```\n\n");
        }
    }
    out
}

/// Runs the command: writes `rows.csv` and `README.md` to `request.out`.
pub fn run(request: &Request) -> Result<String, String> {
    let index = request.data.join("index.jsonl");
    let base = Base {
        data: request.data.clone(),
        me: request.me.clone(),
        kinds: request.kinds.clone(),
        batch: None,
        release: request.release.clone(),
        our_seat: None,
        top: 0,
        players: Vec::new(),
        leaderboard: None,
        jobs: request.jobs,
    };
    let (entries, _) = read_index(&index, &base)?;
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, Option<GameResult>)>> = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..request.jobs.clamp(1, 64) {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(entry) = entries.get(i) else { break };
                let result =
                    prepare(&request.data, entry, &request.me)
                        .ok()
                        .and_then(|(meta, record)| {
                            let seat = meta.our_seat?;
                            let opponent = record.players[1 - seat].name.clone();
                            let winner = record.winner;
                            let game = replay(&meta.game_id.to_string(), record);
                            let winner = match game.end.outcome() {
                                Some(Outcome::Win(w)) => Some(w),
                                Some(Outcome::Draw) => None,
                                None => winner,
                            };
                            let won = winner.map(|w| w == seat);
                            game.steps.first()?;
                            Some(study(&game, seat, &opponent, won))
                        });
                if let Ok(mut done) = done.lock() {
                    done.push((i, result));
                }
            });
        }
    });
    let mut done = done.into_inner().map_err(|e| e.to_string())?;
    done.sort_by_key(|(i, _)| *i);
    let total = done.len();
    let mut games: Vec<GameResult> = done.into_iter().filter_map(|(_, g)| g).collect();
    let left_out = total - games.len();
    score(&mut games);
    fs::create_dir_all(&request.out).map_err(|e| e.to_string())?;
    fs::write(request.out.join("rows.csv"), csv(&games)).map_err(|e| e.to_string())?;
    let text = readme(&games, left_out);
    fs::write(request.out.join("README.md"), &text).map_err(|e| e.to_string())?;
    Ok(format!(
        "{} games, {left_out} left out; written to {}",
        games.len(),
        request.out.display()
    ))
}

#[cfg(test)]
mod tests;
