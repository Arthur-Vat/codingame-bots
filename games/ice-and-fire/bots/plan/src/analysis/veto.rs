//! `veto` (a study, analysis build only): on each position of a bank that
//! carries a `played` line, the plan played and the search's best scored
//! plans, each with the most cells a cut of the opponent's next turn removes
//! from it, as the search's own cut finder and a wider one find them.
//!
//! One line a position:
//!
//! ```text
//! NAME<TAB>PLY<TAB>TURN<TAB>played=SCORE:NARROW:WIDE<TAB>alts=SCORE:NARROW:WIDE:CHOSEN:SAME,...<TAB>wide_us=MICROSECONDS
//! ```
//!
//! `SAME` is 1 when the alternative has the played plan's commands (in any
//! order); `wide_us` the time the wider finder took on all of them.

use std::fmt::Write as _;
use std::time::Instant;

use ice_and_fire_engine::{Command, State};
use ice_and_fire_tactics::cut::cuts;

use super::judge::{commands_of, TRIES};
use super::{read_bank, ready, Position};
use crate::eval::eval;
use crate::search::judge::{set_played, take};
use crate::search::{think, Limit};

/// The search's cut finder for replies: up to 5 trainings, its 3 best.
const NARROW: (usize, usize) = (5, 3);
/// The wider finder: up to 8 trainings, its 20 best.
const WIDE: (usize, usize) = (8, 20);

/// The most cells a cut of the opponent's next turn removes after our turn
/// ends at `end`, with the finder `(length, limit)`.
fn most_cut(end: &State, (length, limit): (usize, usize)) -> i64 {
    let mut start = end.clone();
    start.end_turn();
    if start.outcome().is_some() {
        return 0;
    }
    let gold = start.gold(start.to_act());
    cuts(&start, length, gold, limit)
        .iter()
        .map(|c| c.cells)
        .max()
        .unwrap_or(0)
}

fn same(a: &[Command], b: &[Command]) -> bool {
    let words = |c: &[Command]| {
        let mut w: Vec<String> = c
            .iter()
            .filter(|c| **c != Command::Wait)
            .map(Command::to_text)
            .collect();
        w.sort();
        w
    };
    words(a) == words(b)
}

/// The line of `position`, judged with `tries` tries.
pub fn veto(position: &Position, tries: u64) -> Result<String, String> {
    let played = position
        .played
        .as_deref()
        .ok_or_else(|| format!("{} {}: no `played` line", position.name, position.ply))?;
    let played = commands_of(played);
    let (state, mut opening) = ready(position)?;
    set_played(Some(played.clone()));
    let limit = Limit {
        soft: None,
        hard: None,
        max_evals: tries,
        deep: None,
    };
    think(&state, limit, &mut opening);
    let judged = take().ok_or_else(|| {
        format!(
            "{} {}: the search stopped before its final choice",
            position.name, position.ply
        )
    })?;
    let (Some(score), Some(end)) = (judged.played, judged.played_end) else {
        return Err(format!(
            "{} {}: the played plan was not scored",
            position.name, position.ply
        ));
    };
    let started = Instant::now();
    let played_wide = most_cut(&end, WIDE);
    let mut alts = Vec::new();
    for (commands, s, alt_end, chosen) in &judged.alternatives {
        let wide = most_cut(alt_end, WIDE);
        alts.push((
            *s,
            most_cut(alt_end, NARROW),
            wide,
            *chosen,
            same(commands, &played),
        ));
    }
    let wide_us = started.elapsed().as_micros();
    let mut line = format!(
        "{}\t{}\t{}\tplayed={}:{}:{}\talts=",
        position.name,
        position.ply,
        position.game_turn,
        score,
        most_cut(&end, NARROW),
        played_wide
    );
    for (i, (s, n, w, c, m)) in alts.iter().enumerate() {
        let sep = if i == 0 { "" } else { "," };
        let _ = write!(line, "{sep}{s}:{n}:{w}:{}:{}", u8::from(*c), u8::from(*m));
    }
    let _ = write!(line, "\twide_us={wide_us}");
    Ok(line)
}

/// The reply-weights study's line of `position`: the evaluation after the
/// opponent's real reply (`actual`) and after no reply (`pass`), then each
/// reply the search modeled for the played plan as KIND:MEMORY:VALUE.
pub fn kinds(position: &Position, tries: u64) -> Result<String, String> {
    let played = position
        .played
        .as_deref()
        .ok_or_else(|| format!("{} {}: no `played` line", position.name, position.ply))?;
    let reply = position
        .reply
        .as_deref()
        .ok_or_else(|| format!("{} {}: no `reply` line", position.name, position.ply))?;
    let (state, mut opening) = ready(position)?;
    let me = state.to_act();
    set_played(Some(commands_of(played)));
    let limit = Limit {
        soft: None,
        hard: None,
        max_evals: tries,
        deep: None,
    };
    think(&state, limit, &mut opening);
    let judged = take().ok_or_else(|| {
        format!(
            "{} {}: the search stopped before its final choice",
            position.name, position.ply
        )
    })?;
    let Some(end) = judged.played_end else {
        return Err(format!(
            "{} {}: the played plan was not scored",
            position.name, position.ply
        ));
    };
    let after = |reply: &[Command]| {
        let mut next = end.clone();
        next.end_turn();
        for &command in reply {
            next.apply(command);
        }
        next.end_turn();
        eval(&next, me)
    };
    let actual = after(&commands_of(reply));
    let pass = after(&[]);
    let mut line = format!(
        "{}\t{}\t{}\tactual={}\tpass={}\treplies=",
        position.name, position.ply, position.game_turn, actual, pass
    );
    for (i, ((_, value), (kind, memory))) in judged.modeled.iter().zip(&judged.kinds).enumerate() {
        let sep = if i == 0 { "" } else { "," };
        let _ = write!(line, "{sep}{kind}:{}:{value}", u8::from(*memory));
    }
    Ok(line)
}

/// Runs `veto` with its arguments (after the word `veto`): `--positions
/// FILE`, `--tries N`, `--turns FROM-TO` (game turns kept, all by default).
pub fn run(args: &[String]) -> Result<String, String> {
    let mut positions = None;
    let mut tries = TRIES;
    let mut turns = (0u32, u32::MAX);
    let mut by_kind = false;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .cloned()
                .ok_or_else(|| format!("{arg} needs a value"))
        };
        match arg.as_str() {
            "--positions" => positions = Some(value()?),
            "--tries" => tries = value()?.parse().map_err(|_| "bad --tries")?,
            "--kinds" => by_kind = true,
            "--turns" => {
                let v = value()?;
                let (a, b) = v.split_once('-').ok_or("bad --turns")?;
                turns = (
                    a.parse().map_err(|_| "bad --turns")?,
                    b.parse().map_err(|_| "bad --turns")?,
                );
            }
            other => return Err(format!("unknown argument {other}")),
        }
    }
    let path = positions.ok_or("veto needs --positions FILE")?;
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    let bank = read_bank(&text)?;
    let mut out = String::new();
    for position in &bank {
        if position.game_turn < turns.0 || position.game_turn > turns.1 {
            continue;
        }
        let judged = if by_kind {
            kinds(position, tries)
        } else {
            veto(position, tries)
        };
        match judged {
            Ok(line) => {
                let _ = writeln!(out, "{line}");
            }
            Err(err) => eprintln!("left out: {err}"),
        }
    }
    Ok(out)
}
