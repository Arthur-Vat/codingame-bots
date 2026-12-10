//! Opening proposals for the positions of a bank (the area bank's opening
//! theme), one JSON line a position.
//!
//! ```text
//! cargo run --release -p ice-and-fire-opening --features analysis \
//!     --example propose -- --bank FILE [--horizon 6] [--limit 20000] [--jobs N]
//! ```
//!
//! The bank is text, one block a position (the format of
//! `games/ice-and-fire/review/src/bank.rs`, which is a binary's module, so
//! this is a small reader of its own):
//!
//! ```text
//! position GAME PLY TURN
//! <the initial input>
//! turn
//! <the turn's input>
//! [played ANSWER] [reply ANSWER]
//! end
//! ```
//!
//! A line is
//!
//! ```text
//! {"pid":"GAME-PLY","game":..,"ply":..,"game_turn":..,"seat":..,"skipped":null|"reason",
//!  "proposals":[{"objectives":["B"],"turn":"MOVE 1 2 1;TRAIN 1 1 1","plan":[..],"facts":{..},
//!  "others":[..]}],"unsolved":[..],"enemy_plan":{"plan":[..],"facts":{..}}}
//! ```
//!
//! `proposals` are the first turns of the best plans for the objectives A
//! (most cells), B (centre and mines) and C (share), see
//! `ice_and_fire_opening::oracle::propose`; positions after game turn 5 are
//! skipped, with the reason.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use ice_and_fire_engine::{League, State};
use ice_and_fire_opening::oracle::propose::{propose, HORIZON, LIMIT};

/// The last game turn proposals are made for.
const LAST_TURN: u32 = 5;

struct Block {
    game: String,
    ply: usize,
    game_turn: u32,
    initial: String,
    turn: String,
}

/// Reads the blocks of a bank; the `played` and `reply` lines are ignored.
fn read_bank(text: &str) -> Result<Vec<Block>, String> {
    let mut blocks = Vec::new();
    let mut lines = text.lines().enumerate();
    while let Some((at, line)) = lines.next() {
        if line.trim().is_empty() {
            continue;
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        let bad = || format!("line {}: expected `position GAME PLY TURN`", at + 1);
        if words.len() != 4 || words[0] != "position" {
            return Err(bad());
        }
        let ply = words[2].parse().map_err(|_| bad())?;
        let game_turn = words[3].parse().map_err(|_| bad())?;
        let (mut initial, mut turn) = (String::new(), String::new());
        let mut in_turn = false;
        let mut closed = false;
        for (_, line) in lines.by_ref() {
            if line == "end" {
                closed = true;
                break;
            }
            if line == "turn" && !in_turn {
                in_turn = true;
            } else if line.starts_with("played ") || line.starts_with("reply ") {
                continue;
            } else {
                let body = if in_turn { &mut turn } else { &mut initial };
                body.push_str(line);
                body.push('\n');
            }
        }
        if !closed {
            return Err(format!("{}: no `end` line", words[1]));
        }
        blocks.push(Block {
            game: words[1].to_string(),
            ply,
            game_turn,
            initial,
            turn,
        });
    }
    Ok(blocks)
}

/// `text` escaped for a JSON string (without the quotes).
fn json_text(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// The JSON line of one position.
fn line(block: &Block, horizon: u32, limit: u64) -> String {
    let game = json_text(&block.game);
    let head = format!(
        "\"pid\":\"{game}-{}\",\"game\":\"{game}\",\"ply\":{},\"game_turn\":{}",
        block.ply, block.ply, block.game_turn
    );
    let skipped = |seat: Option<usize>, why: &str| {
        let seat = seat.map_or("null".to_string(), |s| s.to_string());
        let why = json_text(why);
        format!("{{{head},\"seat\":{seat},\"skipped\":\"{why}\",\"proposals\":[]}}")
    };
    if block.game_turn > LAST_TURN {
        return skipped(None, &format!("after game turn {LAST_TURN}"));
    }
    let state = match State::read(&block.initial, &block.turn, League::Bronze, block.game_turn) {
        Ok(state) => state,
        Err(e) => return skipped(None, &format!("unreadable: {e}")),
    };
    let me = state.to_act();
    let proposals = propose(&state, me, horizon, limit);
    format!(
        "{{{head},\"seat\":{me},\"skipped\":null,{}}}",
        proposals.json_members()
    )
}

fn main() {
    let mut bank = None;
    let (mut horizon, mut limit) = (HORIZON, LIMIT);
    let mut jobs = 1;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = |name: &str| {
            args.next()
                .unwrap_or_else(|| panic!("{name} needs a value"))
        };
        match arg.as_str() {
            "--bank" => bank = Some(value("--bank")),
            "--horizon" => horizon = value("--horizon").parse().expect("a number of turns"),
            "--limit" => limit = value("--limit").parse().expect("a node limit"),
            "--jobs" => jobs = value("--jobs").parse::<usize>().expect("a count").max(1),
            other => panic!("unknown argument {other}; see the docs of the example"),
        }
    }
    let path = bank.expect("--bank FILE");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let blocks = read_bank(&text).unwrap_or_else(|e| panic!("{path}: {e}"));

    let next = AtomicUsize::new(0);
    let lines: Mutex<Vec<Option<String>>> = Mutex::new(vec![None; blocks.len()]);
    std::thread::scope(|scope| {
        for _ in 0..jobs {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(block) = blocks.get(i) else { break };
                let out = line(block, horizon, limit);
                lines.lock().expect("no panic holds the lock")[i] = Some(out);
            });
        }
    });
    for out in lines.into_inner().expect("no panic holds the lock") {
        println!("{}", out.unwrap_or_default());
    }
}
