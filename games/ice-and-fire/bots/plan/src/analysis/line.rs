//! `line`: the deep teacher plays both sides for a few turns. From each
//! position of a bank, the player to move (P) and its opponent (O) alternate,
//! each playing the choice `teach` makes (no played plan), P, O, P, O, P for
//! three turns of P; the line shows the land P takes.
//!
//! ```text
//! line --positions FILE [--turns 3] [--tries 600] [--width 4] [--leaf-tries 600] [--out FILE]
//! ```
//!
//! One JSON object a line:
//!
//! ```text
//! {"name":..,"turn":N,"half":[{"side":"P","commands":..,"deep":N,"taken":[[x,y]],
//!  "lost":[[x,y]],"cut":N,"mines":[[x,y]],"trains":[[level,x,y]],"gold_after":N},..],
//!  "region":[[x,y]],"mines":[[x,y]],"trains":[[level,x,y]],
//!  "max_cut":{"P":N,"O":N},"ended":null,"ms":N}
//! ```
//!
//! `taken` are the cells neutral or the other side's at the start of the
//! half-turn that are the mover's active land after its commands; `lost` the
//! other side's active cells the commands removed (`cut` counts them);
//! `gold_after` is before the turn ends. `deep` is `null` when the position
//! was lethal and the search played the win. `region` is the cells neutral at
//! the root that are P's active land at the end. The searches run as `teach`
//! does: fixed tries, no clock, the opening over, so a line repeats and only
//! `ms` varies. A game that ends stops the line (`ended`: `"P won"`,
//! `"O won"` or `"draw"`).

use std::fmt::Write as _;
use std::time::Instant;

use ice_and_fire_engine::{Bits, Command, Outcome};

use super::judge::TRIES;
use super::teach::{commands_text, head, WIDTH};
use super::{read_bank, ready, Position};
use crate::actions::xy;
use crate::search::judge::{set_teach, take_taught, Teach};
use crate::search::{think, Limit};

/// The turns of P when `--turns` is not given.
pub const TURNS: usize = 3;

/// The settings of a run: the turns of P, the tries of the root searches,
/// the width and the tries of the leaf searches.
pub type Settings = (usize, u64, usize, u64);

/// `[x, y]` of each cell.
fn cells_text(cells: Bits) -> String {
    let cells: Vec<(u8, u8)> = cells.iter().map(xy).collect();
    pairs_text(&cells)
}

fn pairs_text(pairs: &[(u8, u8)]) -> String {
    let parts: Vec<String> = pairs.iter().map(|(x, y)| format!("[{x},{y}]")).collect();
    format!("[{}]", parts.join(","))
}

fn trains_text(trains: &[(u8, u8, u8)]) -> String {
    let parts: Vec<String> = trains
        .iter()
        .map(|(l, x, y)| format!("[{l},{x},{y}]"))
        .collect();
    format!("[{}]", parts.join(","))
}

/// The output line of one position.
pub fn line(position: &Position, (turns, tries, width, leaf_tries): Settings) -> String {
    let started = Instant::now();
    let head = head(position);
    let (root, mut opening) = match ready(position) {
        Ok(ready) => ready,
        Err(err) => {
            eprintln!("left out: {err}");
            return format!("{head},\"skipped\":\"opening\"}}");
        }
    };
    let p = root.to_act();
    let limit = Limit {
        soft: None,
        hard: None,
        max_evals: tries,
        deep: None,
    };
    let mut state = root.clone();
    let mut halves = Vec::new();
    let mut all_trains: Vec<(u8, u8, u8)> = Vec::new();
    let mut max_cut = [0u32; 2];
    let mut ended: Option<Outcome> = None;
    'game: for turn in 0..turns {
        for mover_is_p in [true, false] {
            if !mover_is_p && turn + 1 == turns {
                break 'game;
            }
            let mover = state.to_act();
            let other = 1 - mover;
            set_teach(Some(Teach {
                width,
                leaf_tries,
                played: None,
            }));
            let thought = think(&state, limit, &mut opening);
            let (commands, deep) = match take_taught() {
                Some(t) => (t.teacher.commands, Some(t.teacher.deep)),
                None => (thought.commands, None),
            };
            let before = state.clone();
            for &command in &commands {
                state.apply(command);
                if state.outcome().is_some() {
                    break;
                }
            }
            // Neutral or the other side's at the start: not the mover's own.
            let taken = state.active(mover) & !before.owned(mover);
            let lost = before.active(other) & !state.active(other);
            let cut = lost.count();
            let slot = usize::from(mover != p);
            max_cut[slot] = max_cut[slot].max(cut);
            let mut mines = Vec::new();
            let mut trains = Vec::new();
            for &command in &commands {
                match command {
                    Command::BuildMine { x, y } => mines.push((x, y)),
                    Command::Train { level, x, y } => trains.push((level, x, y)),
                    _ => {}
                }
            }
            if mover == p {
                all_trains.extend_from_slice(&trains);
            }
            let deep_text = deep.map_or("null".to_string(), |d| d.to_string());
            let mut half = String::new();
            let _ = write!(
                half,
                "{{\"side\":\"{}\",\"commands\":{},\"deep\":{deep_text},\"taken\":{},\"lost\":{},\"cut\":{cut},\"mines\":{},\"trains\":{},\"gold_after\":{}}}",
                if mover_is_p { "P" } else { "O" },
                commands_text(&commands),
                cells_text(taken),
                cells_text(lost),
                pairs_text(&mines),
                trains_text(&trains),
                state.gold(mover)
            );
            halves.push(half);
            if state.outcome().is_none() {
                state.end_turn();
            }
            if let Some(outcome) = state.outcome() {
                ended = Some(outcome);
                break 'game;
            }
        }
    }
    let neutral = !(root.owned(0) | root.owned(1));
    let region = state.active(p) & neutral;
    let new_mines: Vec<(u8, u8)> = (state.mines() & state.owned(p) & !root.mines())
        .iter()
        .map(xy)
        .collect();
    let ended = match ended {
        Some(Outcome::Win(seat)) if seat == p => "\"P won\"",
        Some(Outcome::Win(_)) => "\"O won\"",
        Some(Outcome::Draw) => "\"draw\"",
        None => "null",
    };
    format!(
        "{head},\"half\":[{}],\"region\":{},\"mines\":{},\"trains\":{},\"max_cut\":{{\"P\":{},\"O\":{}}},\"ended\":{ended},\"ms\":{}}}",
        halves.join(","),
        cells_text(region),
        pairs_text(&new_mines),
        trains_text(&all_trains),
        max_cut[0],
        max_cut[1],
        started.elapsed().as_millis()
    )
}

/// Runs `line` with its arguments (after the word `line`).
pub fn run(args: &[String]) -> Result<String, String> {
    let mut positions = None;
    let mut out_file = None;
    let (mut turns, mut tries, mut width, mut leaf_tries) = (TURNS, TRIES, WIDTH, TRIES);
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
            "--turns" => turns = value()?.parse().map_err(|_| "bad --turns")?,
            "--tries" => tries = value()?.parse().map_err(|_| "bad --tries")?,
            "--width" => width = value()?.parse().map_err(|_| "bad --width")?,
            "--leaf-tries" => leaf_tries = value()?.parse().map_err(|_| "bad --leaf-tries")?,
            other => return Err(format!("unknown argument {other}")),
        }
    }
    let path = positions.ok_or("line needs --positions FILE")?;
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    let bank = read_bank(&text)?;
    let mut out = String::new();
    for (i, position) in bank.iter().enumerate() {
        if i % 20 == 0 && i > 0 {
            eprintln!("line: {i}/{}", bank.len());
        }
        let _ = writeln!(out, "{}", line(position, (turns, tries, width, leaf_tries)));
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
