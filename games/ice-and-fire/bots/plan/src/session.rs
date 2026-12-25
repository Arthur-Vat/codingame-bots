//! The bot's loop: reads the game's input and answers each turn with the plan
//! that the search finds. It trusts the input ([`State::trusted`]).

use std::io::{BufRead, Write};
use std::iter::once;
use std::time::Instant;

use ice_and_fire_engine::text::{cell, number};
use ice_and_fire_engine::{answer_line, Bits, State};

use crate::search::{think, Limit};

/// Plays turns of a Bronze game until the input ends. `limit` gives the
/// search's limits from the instant the turn's first line arrived and the
/// number of the turn (1 first). Prints a debug line per turn to stderr (debug output
/// goes there only).
pub fn play(limit: &dyn Fn(Instant, u32) -> Limit, input: impl BufRead, mut output: impl Write) {
    // A line is read only once the words of those before are used.
    let mut words = input.lines().map_while(Result::ok).flat_map(|line| {
        let words = line.split_whitespace().map(str::to_string);
        words.collect::<Vec<_>>()
    });
    let mut spots = Bits::EMPTY;
    for _ in 0..number(&mut words) {
        spots.set(cell(&mut words));
    }
    let mut turn = 0;
    while let Some(first) = words.next() {
        let start = Instant::now();
        turn += 1;
        let state = State::trusted(spots, turn, &mut once(first).chain(&mut words));
        let thought = think(&state, limit(start, turn));
        eprintln!(
            "turn {turn}: climbs {} tries {} memory {} checks {} forced {} {:?}",
            thought.climbs,
            thought.evals,
            thought.memory,
            thought.checks,
            thought.forced,
            start.elapsed()
        );
        let _ = writeln!(output, "{}", answer_line(&thought.commands));
        let _ = output.flush();
    }
}
