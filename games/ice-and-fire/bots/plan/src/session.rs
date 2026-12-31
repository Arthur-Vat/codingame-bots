//! The speed test's loop (ADR 0083), in place of `bots/plan/src/session.rs`:
//! the plan bot searches eight fixed positions, 500 tries each, and tells how
//! many tries it makes a millisecond. `guides/codingame.md` says how the
//! frozen file is made from it.
//!
//! - **On a machine of ours,** with `CG_WORKLOAD_MS` set to a number of
//!   milliseconds: ten stretches of at least that long, each of whole rounds of
//!   the eight positions, and one line of stdout for each, its tries a
//!   millisecond (`scripts/lib/evaluation.sh` reads them).
//! - **In a game, on CodinGame:** the same rounds for 500 ms on the first turn,
//!   then one position a turn. Each turn prints `speed <turn> <position>
//!   <tries> <microseconds>` to stderr, and answers `WAIT`.

use std::io::{BufRead, Write};
use std::time::Instant;

use ice_and_fire_engine::text::{cell, number};
use ice_and_fire_engine::{answer_line, Bits, State};

use crate::search::{think_from, Limit, Next};

/// Searches `state` from nothing: the tries made and the time they took, ms.
fn work(state: &State) -> (u64, f64) {
    let start = Instant::now();
    let limit = Limit {
        soft: None,
        hard: None,
        max_evals: 500,
    };
    let thought = think_from(state, limit, &mut Next::new());
    // Never true: it keeps the answer from being optimized away.
    if thought.climbs > 1_000_000 {
        eprintln!("{}", answer_line(&thought.commands));
    }
    (thought.evals, start.elapsed().as_secs_f64() * 1e3)
}

/// Whole rounds of the positions until `ms` have passed: tries and time.
fn rounds(fixed: &[State], ms: f64) -> (u64, f64) {
    let mut sum = (0, 0.0);
    while sum.1 < ms {
        for state in fixed {
            let (tries, took) = work(state);
            sum = (sum.0 + tries, sum.1 + took);
        }
    }
    sum
}

pub fn play(input: impl BufRead, mut output: impl Write) {
    let mut words = WORK.split_whitespace().map(str::to_string);
    let mut fixed = Vec::new();
    while let Some(turn) = words.next() {
        let mut spots = Bits::EMPTY;
        for _ in 0..number(&mut words) {
            spots.set(cell(&mut words));
        }
        fixed.push(State::trusted(spots, turn.parse().unwrap_or(1), &mut words));
    }
    if let Some(ms) = std::env::var("CG_WORKLOAD_MS")
        .ok()
        .and_then(|ms| ms.parse().ok())
    {
        for _ in 0..10 {
            let (tries, took) = rounds(&fixed, ms);
            println!("{:.2}", tries as f64 / took);
        }
        return;
    }
    // A turn's input: gold and incomes, the map, the buildings, the units.
    let mut lines = input.lines().map_while(Result::ok);
    let mut skip = |more: usize| -> Option<usize> {
        let mut last = lines.next()?;
        for _ in 0..more {
            last = lines.next()?;
        }
        Some(last.trim().parse().unwrap_or(0))
    };
    let mut before = skip(0).unwrap_or(0);
    let mut turn = 0;
    while skip(before).is_some() {
        turn += 1;
        let index = turn % fixed.len();
        let (tries, ms) = if turn == 1 {
            rounds(&fixed, 500.0)
        } else {
            work(&fixed[index])
        };
        eprintln!("speed {turn} {index} {tries} {:.0}", ms * 1e3);
        let _ = writeln!(output, "WAIT");
        let _ = output.flush();
        // Three more numbers, 12 rows and the count of the buildings.
        let Some(buildings) = skip(15) else { return };
        let Some(units) = skip(buildings) else { return };
        before = units;
    }
}

/// Each position: its turn, the mine spots, then the input of that turn.
const WORK: &str = "\
    19 6 1 0 5 4 7 5 4 6 6 7 10 11 22 21 40 21 XXX######### XXXX.####### XXXXX..##### ###.XX....## ####XXX...## ####XXX...## ##..XXXX#### ##..XOOO#### ##...OOOO### #####OOOOOO. #######OOOOO #########OOO 6 0 0 11 11 0 1 10 11 0 2 6 8 0 2 7 7 1 0 0 0 1 1 1 0 9 0 3 1 7 8 0 4 1 5 8 0 5 1 6 7 0 11 1 5 7 1 1 1 0 1 1 2 1 4 7 1 7 1 5 6 1 8 1 6 6 1 10 2 7 6 \
    28 12 1 0 7 2 6 3 2 4 9 4 1 5 10 6 2 7 9 7 5 8 4 9 10 11 38 27 7 27 OOO#..##...# OOOOOOOxO... OOOOOOOxO... #..OOOOOO..# #..OOOOXOX.# #..OOXXXXX## ##.XXXXXXX.# #..XXXXXXX.# #..XXXXXXX.# ......X.XXX. ........XXXX #...##..#XXX 5 0 0 0 0 0 1 1 0 0 2 4 4 1 0 11 11 1 2 7 5 15 0 12 1 6 4 0 13 1 1 2 0 25 1 3 5 0 26 1 4 5 0 31 2 7 3 0 32 1 8 4 1 14 1 5 5 1 15 1 5 7 1 16 1 3 8 1 22 2 4 6 1 23 1 3 6 1 24 1 6 8 1 27 1 7 4 1 33 1 9 5 1 34 1 9 4 \
    15 10 1 0 1 2 7 2 0 5 1 5 10 6 11 6 4 9 10 9 10 11 28 20 18 27 XXXX.###...# XX.XX....... XXXXXXX..... XXXXXXX..... ......X..... ........OO.. ......OOOO.. ......OOOO.. ......OOOOO. ......OOOOO. .........OOO #...###..OOO 4 0 0 11 11 1 0 0 0 1 1 1 0 1 1 1 2 10 0 3 1 6 8 0 4 1 6 9 0 6 1 6 7 0 7 1 6 6 0 8 1 9 5 0 9 1 8 5 1 1 1 6 2 1 2 1 6 3 1 5 1 2 3 1 10 1 6 4 \
    16 12 1 0 7 3 3 5 4 5 8 5 9 5 2 6 3 6 7 6 8 6 4 8 10 11 33 20 8 22 OOO######### OOOO......## OOOOOOO....# ####.OOO...# ##..#OO....# ##...OO....# #...XXXX..## #...XXX#..## #...XXXX#### #....XXXXXX. ##..XXXXXXXX #########XXX 4 0 0 0 0 0 1 1 0 1 0 11 11 1 2 6 6 11 0 1 1 0 1 0 2 1 5 4 0 7 1 7 3 0 8 1 6 5 0 11 1 5 5 1 3 1 5 8 1 4 1 4 10 1 5 1 4 8 1 6 1 7 6 1 9 1 4 7 1 10 1 4 6 \
    31 10 1 0 2 0 1 1 4 5 8 5 3 6 7 6 10 10 9 11 10 11 69 31 35 23 XXX######### XXXXXX###### XXXXXXO##### ###XXOOO...# ##XXXOxOO... ##XXXXOxOO.# #..XXOOOO.## ...OOOOOO.## #..OOOOOO### #####OOOOOO. ######OOOOOO #########OOO 10 0 0 11 11 0 1 10 11 0 2 5 3 0 2 6 6 0 2 8 7 1 0 0 0 1 1 1 0 1 1 2 0 1 2 4 2 1 2 4 4 19 0 3 1 7 6 0 4 1 3 7 0 5 1 5 8 0 8 1 4 7 0 14 1 6 5 0 23 1 9 5 0 28 1 8 4 0 29 1 7 4 0 30 2 7 3 0 31 1 6 3 0 32 1 6 2 1 1 1 2 1 1 17 1 3 3 1 21 1 5 1 1 22 1 2 5 1 24 1 4 6 1 25 1 3 6 1 26 2 5 5 1 27 1 3 5 \
    14 6 1 0 2 5 4 5 7 6 9 6 10 11 29 20 3 24 OOOO......## OO.OO......# OOOOOO.....# OO.OOOO....# ............ ............ .....XX..... .....XXX.... #....XXXX... #....XXXXX.. #....XXXXXXX ##......XXXX 4 0 0 0 0 0 1 1 0 1 0 11 11 1 1 10 11 9 0 1 1 5 2 0 2 1 5 3 0 5 1 1 3 0 9 1 6 3 1 3 1 5 9 1 4 1 5 10 1 6 1 5 8 1 7 1 5 7 1 8 1 5 6 \
    27 8 1 0 10 1 9 3 7 4 4 7 2 8 1 10 10 11 61 31 4 14 XXX######### XXX.#####..# XXXX.###OO.# XXXXXXOOOO.# XXXXXOOOOO.. XXXXXOOOOO.. XXXXXOOOOOO. ..XOXXOOOOO. #.OOOOOOOOO. #...###..OO. #..#####.OOO #########OOO 5 0 0 11 11 0 2 6 7 1 0 0 0 1 1 1 0 1 2 4 4 13 0 6 1 5 5 0 7 1 9 3 0 8 1 9 2 0 10 1 7 4 0 16 2 5 6 0 17 1 5 4 0 18 1 6 3 0 29 2 5 8 1 5 1 2 7 1 21 1 5 3 1 22 1 3 5 1 25 3 3 6 1 30 1 4 7 \
    14 12 1 0 4 0 9 0 2 4 7 5 8 5 3 6 4 6 9 7 2 11 7 11 10 11 28 15 8 19 OO.#......## OOOO.......# OOOOO......# ##OOOO....## ##OOOOX..### ###...X..### ###...X..### ###...XX..## ##...XXXX.## #....XXXXXX. #....XXXXXXX ##......#XXX 2 0 0 0 0 1 0 11 11 10 0 1 1 3 4 0 4 1 2 4 0 6 1 4 4 0 8 1 5 4 1 2 1 5 9 1 3 1 5 10 1 5 1 5 8 1 7 1 6 6 1 9 1 6 5 1 10 1 6 4 \
";
