//! `teacher`: on each position of a bank, the evaluation's terms and what
//! the deep teacher (E118) makes of the position, for fitting the weights of
//! the evaluation to the teacher's values (E155).
//!
//! ```text
//! teacher --positions BANK [--every K] [--part K/N] [--tries N] [--leaf-tries N] [--width N]
//!         [--rows roots|candidates] [--weights W1,...,W17]
//! ```
//!
//! The teacher is the turn's search from the position with the deep step
//! (E118): today's search with `--tries` tries (default 3,000, about a turn
//! at CodinGame's limit), then its `--width` best plans (default 8) and
//! today's choice searched again after each of their replies (the memory's
//! and their own) by a whole turn search of ours from the start of our next
//! turn, `--leaf-tries` tries each (default 1,500). It runs as the
//! analysis builds do, with no clock and no strategic guide, from the
//! position itself, as the deep step's own leaf searches do: the steps of
//! the bot's turn before its search (E141's mines) are not played. The same
//! bank and arguments give the same rows on any machine.
//!
//! One CSV row for every K-th position (default 1) whose index modulo N is K
//! with `--part K/N` (default 0/1), after a header, for the side to act:
//!
//! - `name`, `ply`, `seat`, `turn`: the position, as `terms` gives them;
//! - `threat`: the opponent could take the HQ (the evaluation counts
//!   `-WIN / 2`, which no weight touches), `eval` the bot's evaluation,
//!   `fixed` the part no weight touches, then the 17 terms in the order of
//!   `crate::eval::WEIGHTS`, ours less theirs, as `terms` gives them;
//! - `today`: the final score of the plan today's search chose (its worst
//!   modeled reply); `today_deep`: that plan's deep score (its worst leaf);
//!   `deep`: the best deep score among the candidates, the teacher's value
//!   of the position; `differs`: 1 if the teacher plays another plan than
//!   today's; `candidates` and `leaves`: the deep step's. A position won at
//!   once (a lethal chain) has no deep step: its three scores are the win's
//!   and its candidates and leaves 0.
//!
//! - `plan`: the answer line of the plan the teacher plays.
//!
//! With `--width 0`, no deep step runs: the three scores are today's, the
//! candidates and leaves 0, and `plan` is today's choice, the plan the bot's
//! own search plays with these weights (E155's check of agreement with the
//! teacher). The deep step's "today's choice" is the plan with the best final
//! score, before E152's near-tie rule, which only the bot's own choice
//! applies: the two can differ, by at most that rule's margin.
//!
//! With `--rows candidates`, one row for each candidate of the deep step that
//! has replies, for fitting the weights to the teacher's order of them: the
//! position's `name`, `ply`, `seat` and `turn`; `candidate`, its rank among
//! the deep step's candidates; `today` and `teacher`, 1 if it is today's or
//! the teacher's choice; `score`, its final score (its worst modeled reply,
//! the evaluation after it plus E145's credit); `deep`, its deep score; then
//! `threat`, `eval`, `fixed` and the 17 terms of its worst leaf, the state
//! after the reply its final score takes, from the side to act at the root;
//! and its `plan`.
//!
//! With `--weights`, today's search evaluates with these 17 weights in place
//! of the bot's (`crate::eval::WEIGHTS`), while the deep step's leaf
//! searches keep the bot's: `today_deep` is then the teacher's value of the
//! plan a search with these weights chooses (E155's gate). The leaves are
//! the states after that search's replies, so its reply model differs too.
//! The columns of the position's evaluation are the bot's weights' in every
//! case.
//!
//! The scores are from the side to act, on the evaluation's scale. A
//! position that cannot be read, or whose opening does not end, is reported
//! on stderr and left out; so is a finished game.

use std::fmt::Write as _;
use std::io::Write;
use std::time::Instant;

use super::terms::{fixed, raw, NAMES};
use super::{read_bank, ready, Position};
use crate::eval::{eval, eval_with, TERMS};
use crate::search::judge::{
    clear_deepened, set_leaf_tries, set_root_weights, take_candidates, take_deepened,
};
use crate::search::{think_in, Limit};
use ice_and_fire_engine::{answer_line, State};
use ice_and_fire_tactics::eval::WIN;

/// Today's tries when `--tries` is not given.
pub const TRIES: u64 = 3_000;
/// Each leaf's tries when `--leaf-tries` is not given.
pub const LEAF_TRIES: u64 = 1_500;
/// The candidates when `--width` is not given (E118's d8).
pub const WIDTH: usize = 8;

/// The teacher's settings.
#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub tries: u64,
    pub leaf_tries: u64,
    /// The deep step's candidates; 0 for none (today's choice alone).
    pub width: usize,
    /// One row a candidate rather than one a position.
    pub candidates: bool,
    /// The weights of today's search in place of the bot's, if any; the
    /// teacher's leaves keep the bot's.
    pub weights: Option<[i64; TERMS]>,
}

/// The columns of a state's evaluation: `threat`, `eval`, `fixed` and the
/// terms, for the side `seat`.
fn evaluation(state: &State, seat: usize) -> String {
    let terms = raw(state, seat);
    let rest = fixed(state, seat);
    let sum: i64 = terms.iter().sum::<i64>() + rest;
    // As `terms` reads it: the terms add up to the evaluation at weights of
    // 100, but for the threat.
    let threat = eval_with(state, seat, &[100; TERMS]) - sum == -WIN / 2;
    let mut out = format!("{},{},{rest}", u8::from(threat), eval(state, seat));
    for term in terms {
        let _ = write!(out, ",{term}");
    }
    out
}

/// The header of the candidates' rows.
pub fn candidates_header() -> String {
    let mut out =
        String::from("name,ply,seat,turn,candidate,today,teacher,score,deep,threat,eval,fixed");
    for name in NAMES {
        out.push(',');
        out.push_str(name);
    }
    out.push_str(",plan");
    out
}

/// The header of the rows.
pub fn header() -> String {
    let mut out = String::from("name,ply,seat,turn,threat,eval,fixed");
    for name in NAMES {
        out.push(',');
        out.push_str(name);
    }
    out.push_str(",today,today_deep,deep,differs,candidates,leaves,plan");
    out
}

/// The rows of `position` (one, or one a candidate), or why it is left out.
pub fn rows(position: &Position, settings: Settings) -> Result<Vec<String>, String> {
    let (state, mut opening) = ready(position)?;
    if state.outcome().is_some() {
        return Err(format!("{}: the game is over", position.name));
    }
    let seat = state.to_act();
    let limit = Limit {
        soft: None,
        hard: None,
        deep: None,
        max_evals: settings.tries,
    };
    let width = (settings.width > 0).then_some(settings.width);
    set_leaf_tries(Some(settings.leaf_tries));
    set_root_weights(settings.weights);
    clear_deepened();
    let thought = think_in(&state, limit, &mut opening, None, (width, None));
    set_root_weights(None);
    set_leaf_tries(None);
    let found = take_deepened();
    let candidates = take_candidates();
    let at = format!(
        "{},{},{seat},{}",
        position.name, position.ply, position.game_turn
    );
    if settings.candidates {
        let mut out = Vec::new();
        for (rank, c) in candidates.iter().enumerate() {
            let Some(worst) = &c.worst else {
                continue;
            };
            out.push(format!(
                "{at},{rank},{},{},{},{},{},{}",
                u8::from(c.today),
                u8::from(c.teacher),
                c.score,
                c.deep,
                evaluation(worst, seat),
                answer_line(&c.commands)
            ));
        }
        return Ok(out);
    }
    let mut out = format!("{at},{}", evaluation(&state, seat));
    match found {
        Some(d) => {
            let _ = write!(
                out,
                ",{},{},{},{},{},{}",
                d.today,
                d.today_deep,
                d.deep,
                u8::from(d.differs),
                d.candidates,
                d.leaves
            );
        }
        None => {
            let Some(score) = thought.score else {
                return Err(format!("{}: the search chose no plan", position.name));
            };
            let _ = write!(out, ",{score},{score},{score},0,0,0");
        }
    }
    let _ = write!(out, ",{}", answer_line(&thought.commands));
    Ok(vec![out])
}

/// Reads `K/N` with K below N.
fn part(text: &str) -> Result<(usize, usize), String> {
    let bad = || format!("bad --part {text}: expected K/N with K below N");
    let (k, n) = text.split_once('/').ok_or_else(bad)?;
    let (k, n): (usize, usize) = (k.parse().map_err(|_| bad())?, n.parse().map_err(|_| bad())?);
    if n == 0 || k >= n {
        return Err(bad());
    }
    Ok((k, n))
}

/// The weights of `--weights`: 17 numbers separated by commas.
fn weights(text: &str) -> Result<[i64; TERMS], String> {
    let values: Vec<i64> = text
        .split(',')
        .map(|v| {
            v.trim()
                .parse()
                .map_err(|_| format!("bad --weights value {v}"))
        })
        .collect::<Result<_, _>>()?;
    values
        .try_into()
        .map_err(|_| format!("--weights needs {TERMS} values"))
}

/// Runs `teacher` with its arguments (after the word `teacher`), writing
/// each row to `out` as soon as it is labelled, so that a run stopped early
/// keeps the rows it wrote.
pub fn run_into(args: &[String], out: &mut dyn Write) -> Result<(), String> {
    let mut positions = None;
    let mut every = 1usize;
    let mut share = (0, 1);
    let mut settings = Settings {
        tries: TRIES,
        leaf_tries: LEAF_TRIES,
        width: WIDTH,
        candidates: false,
        weights: None,
    };
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .cloned()
                .ok_or_else(|| format!("{arg} needs a value"))
        };
        match arg.as_str() {
            "--positions" => positions = Some(value()?),
            "--every" => every = value()?.parse().map_err(|_| "bad --every")?,
            "--part" => share = part(&value()?)?,
            "--tries" => settings.tries = value()?.parse().map_err(|_| "bad --tries")?,
            "--leaf-tries" => {
                settings.leaf_tries = value()?.parse().map_err(|_| "bad --leaf-tries")?;
            }
            "--width" => settings.width = value()?.parse().map_err(|_| "bad --width")?,
            "--rows" => {
                settings.candidates = match value()?.as_str() {
                    "roots" => false,
                    "candidates" => true,
                    _ => return Err("--rows must be roots or candidates".into()),
                };
            }
            "--weights" => settings.weights = Some(weights(&value()?)?),
            other => return Err(format!("unknown argument {other}")),
        }
    }
    if every == 0 || settings.tries == 0 || settings.leaf_tries == 0 {
        return Err("--every, --tries and --leaf-tries must be at least 1".into());
    }
    if settings.candidates && settings.width == 0 {
        return Err("--rows candidates needs a deep step: --width at least 1".into());
    }
    let path = positions.ok_or("teacher needs --positions FILE")?;
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    let bank = read_bank(&text)?;
    let (k, n) = share;
    let chosen: Vec<&Position> = bank
        .iter()
        .step_by(every)
        .enumerate()
        .filter(|(i, _)| i % n == k)
        .map(|(_, p)| p)
        .collect();
    let written = |e: std::io::Error| format!("writing the rows: {e}");
    let header = if settings.candidates {
        candidates_header()
    } else {
        header()
    };
    writeln!(out, "{header}").map_err(written)?;
    let started = Instant::now();
    for (done, position) in chosen.iter().enumerate() {
        match rows(position, settings) {
            Ok(lines) => {
                for line in lines {
                    writeln!(out, "{line}").map_err(written)?;
                }
                out.flush().map_err(written)?;
            }
            Err(err) => eprintln!("left out: {err}"),
        }
        if (done + 1) % 50 == 0 {
            eprintln!(
                "{} of {} positions, {:.1} s",
                done + 1,
                chosen.len(),
                started.elapsed().as_secs_f64()
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
