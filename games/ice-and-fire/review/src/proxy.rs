//! `opening-proxy`: a bot for the arena that plays an alternative opening
//! for the game turns before the plan bot's handover, then the real bot's
//! moves.
//!
//! The proxy starts the real bot as a child, passes it every line of input at
//! once, so that the child's own state stays the game's, and reads the child's
//! one line of each turn. Before the handover it answers with the alternative's
//! commands (`approach::alternative_commands`) instead of the child's line, and
//! from the handover on with the child's line unchanged. The child's own
//! opening plan is then the one it would have made, kept or replanned by its
//! own rule from the real position.
//!
//! Not copied: the bot's lethal check, which plays a winning chain before the
//! opening whatever the turn; the proxy leaves it to the alternative (it
//! matters only before turn 7, where a lethal chain is rare).

use std::io::{BufRead, BufReader, Write};
use std::process::{Command as Process, Stdio};
use std::time::{Duration, Instant};

use ice_and_fire_engine::{answer_line, League, State};
use ice_and_fire_opening::middle;
use ice_and_fire_opening::planned::Planned;
use ice_and_fire_opening::portfolio::PORTFOLIO;
use ice_and_fire_policy::io::turns;

use crate::approach::{alternative_commands, Source};

/// What the proxy plays before the handover.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opening {
    /// The child's line every turn: the control.
    Pass,
    /// An alternative of `codingame-approach`.
    Alternative(Source),
}

/// Reads `pass`, `bot-sym`, `bot-asym` or `pfNN-sym` / `pfNN-asym` (NN from
/// 01 to 16, as `codingame-approach` names them).
pub fn parse_opening(name: &str) -> Result<Opening, String> {
    let bad = || format!("unknown opening {name:?}");
    let symmetric = |tag: &str| match tag {
        "sym" => Ok(true),
        "asym" => Ok(false),
        _ => Err(bad()),
    };
    if name == "pass" {
        return Ok(Opening::Pass);
    }
    let (head, tag) = name.rsplit_once('-').ok_or_else(bad)?;
    let symmetric = symmetric(tag)?;
    if head == "bot" {
        return Ok(Opening::Alternative(Source::Bot(symmetric)));
    }
    let number: usize = head
        .strip_prefix("pf")
        .and_then(|n| n.parse().ok())
        .filter(|n| (1..=PORTFOLIO.len()).contains(n))
        .ok_or_else(bad)?;
    Ok(Opening::Alternative(Source::Portfolio(
        number - 1,
        symmetric,
    )))
}

/// The game turn from which the plan bot's search plays whatever the opening
/// would do: `HANDOVER_TURN` of `bots/plan/src/search.rs` (E067).
pub const HANDOVER_TURN: u32 = 7;

/// The plan bot's time (`bots/plan/src/main.rs`, `limit`): 45 ms a turn, 800
/// ms the first, times `CG_TIME_SCALE` (at most 100); its opening's choice
/// stops 0.6 + 0.4 * 0.4 = 76% of the way (`search::think_in`).
const BUDGET_MS: f64 = 45.0;
const FIRST_BUDGET_MS: f64 = 800.0;
const OPENING_SHARE: f64 = 0.76;

/// The instant the alternative's thinking ends in turn `turn` that started at
/// `start`.
fn deadline(start: Instant, turn: u32) -> Instant {
    let scale = cg_core::time::time_scale().min(100.0);
    let ms = if turn == 1 {
        FIRST_BUDGET_MS
    } else {
        BUDGET_MS
    };
    start + Duration::from_secs_f64(ms / 1000.0 * scale * OPENING_SHARE)
}

/// Where the proxy is in a game.
pub struct Proxy {
    opening: Opening,
    planned: Option<Planned>,
    handed_over: bool,
}

impl Proxy {
    pub fn new(opening: Opening) -> Self {
        Proxy {
            opening,
            planned: None,
            handed_over: false,
        }
    }

    /// The line to answer in `state`, or `None` for the child's. The
    /// handover is the plan bot's rule for leaving its opening, as
    /// `Planned::playing` (the solo planner) and `search::think_in` apply
    /// it: from [`HANDOVER_TURN`], or when the side to act can pay a chain of
    /// trainings to an enemy cell (`middle::reached`); never back.
    pub fn answer(&mut self, state: &State, deadline: Option<Instant>) -> Option<String> {
        if !self.handed_over && (state.game_turn() >= HANDOVER_TURN || middle::reached(state)) {
            self.handed_over = true;
        }
        match self.opening {
            Opening::Alternative(source) if !self.handed_over => Some(answer_line(
                &alternative_commands(state, source, &mut self.planned, deadline),
            )),
            _ => None,
        }
    }
}

/// Plays a game: reads the game's input from `input`, sends it to `child_in`,
/// reads the child's answers from `child_out` and writes the proxy's answers
/// to `output`. `deadline` gives the alternative's time limit.
pub fn play(
    opening: Opening,
    deadline: &dyn Fn(Instant, u32) -> Option<Instant>,
    input: impl BufRead,
    output: impl Write,
    mut child_in: impl Write,
    mut child_out: impl BufRead,
) -> Result<(), String> {
    let mut proxy = Proxy::new(opening);
    let mut first = true;
    turns(input, output, |initial, text, turn, start| {
        let sent = (|| -> Result<String, String> {
            if first {
                child_in
                    .write_all(initial.as_bytes())
                    .map_err(|e| e.to_string())?;
                first = false;
            }
            child_in
                .write_all(text.as_bytes())
                .and_then(|()| child_in.flush())
                .map_err(|e| e.to_string())?;
            let mut line = String::new();
            match child_out.read_line(&mut line) {
                Ok(0) => Err("the child ended".to_string()),
                Ok(_) => Ok(line.trim_end_matches(['\r', '\n']).to_string()),
                Err(e) => Err(e.to_string()),
            }
        })();
        let theirs = sent.unwrap_or_else(|e| {
            eprintln!("opening-proxy: turn {turn}: {e}");
            "WAIT".to_string()
        });
        match State::read(initial, text, League::Bronze, turn) {
            Ok(state) => proxy
                .answer(&state, deadline(start, turn))
                .unwrap_or(theirs),
            Err(err) => {
                eprintln!("opening-proxy: cannot read the input: {err}");
                theirs
            }
        }
    })
}

/// Runs the proxy on stdin and stdout with the child `command` (split on
/// spaces), whose stderr is discarded.
pub fn run(opening: Opening, command: &str) -> Result<(), String> {
    let mut words = command.split_whitespace();
    let program = words.next().ok_or("--child is empty")?;
    let mut child = Process::new(program)
        .args(words)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("cannot start {program}: {e}"))?;
    let child_in = child.stdin.take().ok_or("no child stdin")?;
    let child_out = BufReader::new(child.stdout.take().ok_or("no child stdout")?);
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let result = play(
        opening,
        &|start, turn| Some(deadline(start, turn)),
        stdin.lock(),
        stdout.lock(),
        child_in,
        child_out,
    );
    // The child's stdin is closed (dropped by `play`), so that it ends.
    let _ = child.kill();
    let _ = child.wait();
    result
}

#[cfg(test)]
mod tests;
