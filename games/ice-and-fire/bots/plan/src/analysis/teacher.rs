//! `teacher`: on each position of a bank, the evaluation's terms and what
//! the deep teacher (E118) makes of the position, for fitting the weights of
//! the evaluation to the teacher's values (E155).
//!
//! ```text
//! teacher --positions BANK [--every K] [--part K/N] [--tries N] [--leaf-tries N] [--width N]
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
//! The scores are from the side to act, on the evaluation's scale. A
//! position that cannot be read, or whose opening does not end, is reported
//! on stderr and left out; so is a finished game.

use std::fmt::Write as _;
use std::io::Write;
use std::time::Instant;

use super::terms::{fixed, raw, NAMES};
use super::{read_bank, ready, Position};
use crate::eval::{eval, eval_with, TERMS};
use crate::search::judge::{clear_deepened, set_leaf_tries, take_deepened};
use crate::search::{think_in, Limit};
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
    pub width: usize,
}

/// The header of the rows.
pub fn header() -> String {
    let mut out = String::from("name,ply,seat,turn,threat,eval,fixed");
    for name in NAMES {
        out.push(',');
        out.push_str(name);
    }
    out.push_str(",today,today_deep,deep,differs,candidates,leaves");
    out
}

/// The row of `position`, or why it is left out.
pub fn row(position: &Position, settings: Settings) -> Result<String, String> {
    let (state, mut opening) = ready(position)?;
    if state.outcome().is_some() {
        return Err(format!("{}: the game is over", position.name));
    }
    let seat = state.to_act();
    let terms = raw(&state, seat);
    let rest = fixed(&state, seat);
    let sum: i64 = terms.iter().sum::<i64>() + rest;
    // As `terms` reads it: the terms add up to the evaluation at weights of
    // 100, but for the threat.
    let threat = eval_with(&state, seat, &[100; TERMS]) - sum == -WIN / 2;
    let limit = Limit {
        soft: None,
        hard: None,
        deep: None,
        max_evals: settings.tries,
    };
    set_leaf_tries(Some(settings.leaf_tries));
    clear_deepened();
    let thought = think_in(
        &state,
        limit,
        &mut opening,
        None,
        (Some(settings.width), None),
    );
    set_leaf_tries(None);
    let found = take_deepened();
    let mut out = format!(
        "{},{},{seat},{},{},{},{rest}",
        position.name,
        position.ply,
        position.game_turn,
        u8::from(threat),
        eval(&state, seat)
    );
    for term in terms {
        let _ = write!(out, ",{term}");
    }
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
    Ok(out)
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
            other => return Err(format!("unknown argument {other}")),
        }
    }
    if every == 0 || settings.tries == 0 || settings.leaf_tries == 0 || settings.width == 0 {
        return Err("--every, --tries, --leaf-tries and --width must be at least 1".into());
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
    writeln!(out, "{}", header()).map_err(written)?;
    let started = Instant::now();
    for (done, position) in chosen.iter().enumerate() {
        match row(position, settings) {
            Ok(line) => {
                writeln!(out, "{line}").map_err(written)?;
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
