//! `teach`: the area bank's teacher labels. On each position of a bank, the
//! plan E118's deep teacher chooses, the deep score of three plans (the
//! teacher's, today's search's, the played one), and the teacher's key
//! moves: each command of its plan with how much its deep score drops when
//! that command is removed.
//!
//! ```text
//! teach --positions FILE [--tries 600] [--width 4] [--leaf-tries 600] [--out FILE]
//! ```
//!
//! One JSON object a line (see `search::judge::teach` for the labels). The
//! root search and each leaf search run a fixed number of tries with no
//! clock, so a label repeats on any machine; only `ms` varies. The
//! candidates are the `width` best plans by final score, today's choice and
//! the played plan; a leaf is a state after one reply of the memory or of
//! the plan's own replies. Every plan scored, the candidates' included, has
//! its own replies searched without a clock, so all share the same leaves.
//! Only the root's search answers: leaf searches never take the request.

use std::fmt::Write as _;
use std::time::Instant;

use ice_and_fire_engine::{answer_line, Command};

use super::judge::{commands_of, TRIES};
use super::{read_bank, ready, Position};
use crate::search::judge::{set_teach, take_taught, Rated, Teach, CUT_CELLS};
use crate::search::{think, Limit};

/// The width when `--width` is not given.
pub const WIDTH: usize = 4;

/// The first part of an output line: the whole name line and the turn.
pub(super) fn head(position: &Position) -> String {
    format!(
        "{{\"name\":{},\"turn\":{}",
        quote(&format!(
            "{} {} {}",
            position.name, position.ply, position.game_turn
        )),
        position.game_turn
    )
}

/// A JSON string.
pub(super) fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub(super) fn commands_text(commands: &[Command]) -> String {
    quote(&answer_line(commands))
}

fn rated(r: &Rated) -> String {
    format!(
        "{{\"commands\":{},\"deep\":{},\"final\":{},\"cut\":{},\"opp_cut\":{}}}",
        commands_text(&r.commands),
        r.deep,
        r.final_score,
        r.cut,
        r.opp_cut
    )
}

/// The output line of one position.
pub fn teach(position: &Position, (tries, width, leaf_tries): (u64, usize, u64)) -> String {
    let started = Instant::now();
    let head = head(position);
    let (state, mut opening) = match ready(position) {
        Ok(ready) => ready,
        Err(err) => {
            eprintln!("left out: {err}");
            return format!("{head},\"skipped\":\"opening\"}}");
        }
    };
    set_teach(Some(Teach {
        width,
        leaf_tries,
        played: position.played.as_deref().map(commands_of),
    }));
    let limit = Limit {
        soft: None,
        hard: None,
        max_evals: tries,
        deep: None,
    };
    let _ = think(&state, limit, &mut opening);
    let Some(t) = take_taught() else {
        return format!("{head},\"skipped\":\"lethal\"}}");
    };
    debug_assert_eq!((t.turn, t.me), (state.game_turn(), state.to_act()));
    let mut out = format!("{head},\"teacher\":{}", rated(&t.teacher));
    let _ = write!(out, ",\"today\":{}", rated(&t.today));
    if let Some(played) = &t.played {
        let _ = write!(out, ",\"played\":{}", rated(played));
    }
    let _ = write!(out, ",\"regret_today\":{}", t.teacher.deep - t.today.deep);
    if let Some(played) = &t.played {
        let _ = write!(out, ",\"regret_played\":{}", t.teacher.deep - played.deep);
    }
    if let Some(no_cut) = &t.no_cut {
        let _ = write!(
            out,
            ",\"no_cut\":{{\"commands\":{},\"deep\":{},\"cut\":{}}}",
            commands_text(&no_cut.commands),
            no_cut.deep,
            no_cut.cut
        );
        if t.teacher.cut >= CUT_CELLS {
            let _ = write!(out, ",\"swing_cut\":{}", t.teacher.deep - no_cut.deep);
        }
    }
    let key: Vec<String> = t
        .key
        .iter()
        .map(|(command, drop)| {
            format!(
                "{{\"command\":{},\"drop\":{drop}}}",
                quote(&command.to_text())
            )
        })
        .collect();
    let _ = write!(
        out,
        ",\"key\":[{}],\"cut_open\":{},\"leaves\":{},\"ms\":{}}}",
        key.join(","),
        t.cut_open,
        t.leaves,
        started.elapsed().as_millis()
    );
    out
}

/// Runs `teach` with its arguments (after the word `teach`).
pub fn run(args: &[String]) -> Result<String, String> {
    let mut positions = None;
    let mut out_file = None;
    let (mut tries, mut width, mut leaf_tries) = (TRIES, WIDTH, TRIES);
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .cloned()
                .ok_or_else(|| format!("{arg} needs a value"))
        };
        match arg.as_str() {
            "--positions" => positions = Some(value()?),
            "--out" => out_file = Some(value()?),
            "--tries" => tries = value()?.parse().map_err(|_| "bad --tries")?,
            "--width" => width = value()?.parse().map_err(|_| "bad --width")?,
            "--leaf-tries" => leaf_tries = value()?.parse().map_err(|_| "bad --leaf-tries")?,
            other => return Err(format!("unknown argument {other}")),
        }
    }
    let path = positions.ok_or("teach needs --positions FILE")?;
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    let bank = read_bank(&text)?;
    let mut out = String::new();
    for (i, position) in bank.iter().enumerate() {
        if i % 50 == 0 && i > 0 {
            eprintln!("teach: {i}/{}", bank.len());
        }
        let _ = writeln!(out, "{}", teach(position, (tries, width, leaf_tries)));
    }
    match out_file {
        Some(file) => {
            std::fs::write(&file, out).map_err(|e| format!("{file}: {e}"))?;
            Ok(String::new())
        }
        None => Ok(out),
    }
}

#[cfg(test)]
mod tests;
