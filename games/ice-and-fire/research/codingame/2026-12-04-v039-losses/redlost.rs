//! Which of our units the enemy removes early in the game, and what we did
//! with them just before: a row for each of our units alive after one of our
//! plies of game turns 7 to 11, with what became of it in the enemy's next
//! ply (taken, cut off, or kept).
//!
//! Kept beside the note as a source file: copy it to
//! `games/ice-and-fire/arena/examples/` to run it.
//!
//! ```sh
//! cargo run --release -p ice-and-fire-arena --example redlost -- ME OUT.csv RECORD.json...
//! ```
//!
//! The records are CodinGame games converted by `ice-and-fire-review
//! codingame`; ME is our nickname. Only the games in which we are red (seat 0)
//! are read. Columns:
//!
//! - `game`, `won` (1 if we won), `turn` (the game turn of our ply);
//! - `id`, `level`, `trained` (the game turn it was trained), `new` (trained in
//!   this ply), `moved` (it stepped in this ply);
//! - `hq` (Manhattan distance from our HQ), `enemy` (steps through cells that
//!   are not void from the enemy's active land), `front` (next to an enemy
//!   cell), `joint` (its cell's loss would cut other active cells of ours off);
//! - `fate`: `kept`, `taken` (the enemy moved or trained onto it), `cut` (it
//!   died at the start of our next turn, cut off), or `ended`;
//! - `our_trains`, `our_moves` (in our ply), `their_trains`, `their_moves`,
//!   `their_spent` (in the enemy's next ply, gold spent on trainings);
//! - `cells_us`, `cells_them` after our ply.

use std::collections::HashMap;
use std::fs;
use std::io::Write;

use cg_arena::record::Record;
use ice_and_fire_engine::{Bits, Command, League, State, CELLS, HQ};
use ice_and_fire_referee::map::generate;

const SIZE: usize = 12;

/// The command parser of the review crate, copied.
fn parse(part: &str) -> Option<Command> {
    let words: Vec<&str> = part.split(' ').collect();
    let n = |i: usize| -> Option<u32> { words.get(i)?.parse().ok() };
    match *words.first()? {
        "WAIT" => Some(Command::Wait),
        "MOVE" if words.len() == 4 => Some(Command::Move {
            id: n(1)?,
            x: u8::try_from(n(2)?).ok()?,
            y: u8::try_from(n(3)?).ok()?,
        }),
        "TRAIN" if words.len() == 4 => Some(Command::Train {
            level: u8::try_from(n(1)?).ok()?,
            x: u8::try_from(n(2)?).ok()?,
            y: u8::try_from(n(3)?).ok()?,
        }),
        "BUILD" if words.len() == 4 => {
            let (x, y) = (u8::try_from(n(2)?).ok()?, u8::try_from(n(3)?).ok()?);
            match words[1] {
                "MINE" => Some(Command::BuildMine { x, y }),
                "TOWER" => Some(Command::BuildTower { x, y }),
                _ => None,
            }
        }
        _ => None,
    }
}

fn flood(own: Bits, hq: usize) -> Bits {
    if !own.test(hq) {
        return Bits::EMPTY;
    }
    let mut region = Bits::cell(hq);
    loop {
        let next = (region | region.neighbours()) & own;
        if next == region {
            return region;
        }
        region = next;
    }
}

/// Steps from `from` through `valid` cells, `u8::MAX` where unreachable.
fn steps(valid: Bits, from: Bits) -> [u8; CELLS] {
    let mut d = [u8::MAX; CELLS];
    let mut frontier = from & valid;
    let mut seen = frontier;
    let mut k = 0u8;
    while frontier != Bits::EMPTY {
        for c in frontier.iter() {
            d[c] = k;
        }
        let next = (frontier.neighbours() & valid).and_not(seen);
        seen |= next;
        frontier = next;
        k = k.saturating_add(1);
    }
    d
}

fn units_by_id(state: &State, seat: usize) -> HashMap<u32, (usize, u8)> {
    let mut out = HashMap::new();
    for c in state.units(seat).iter() {
        if let (Some(id), Some(level)) = (state.unit_id(c), state.unit_level(c)) {
            out.insert(id, (c, level));
        }
    }
    out
}

fn line_of(record: &Record, i: usize, seat: usize) -> Vec<Command> {
    record.turns[i]
        .iter()
        .find(|x| x.seat == seat)
        .and_then(|x| x.lines.first())
        .map(|l| l.split(';').filter_map(|p| parse(p.trim())).collect())
        .unwrap_or_default()
}

fn count(commands: &[Command]) -> (usize, usize, i64) {
    let mut t = 0;
    let mut m = 0;
    let mut spent = 0;
    for c in commands {
        match c {
            Command::Train { level, .. } => {
                t += 1;
                spent += 10 * i64::from(*level);
            }
            Command::Move { .. } => m += 1,
            _ => {}
        }
    }
    (t, m, spent)
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (me, out_path, paths) = (&args[0], &args[1], &args[2..]);
    let mut out = fs::File::create(out_path).map_err(|e| e.to_string())?;
    writeln!(out, "game,won,turn,id,level,trained,new,moved,hq,enemy,front,joint,fate,our_trains,our_moves,their_trains,their_moves,their_spent,cells_us,cells_them").map_err(|e| e.to_string())?;
    for path in paths {
        let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let record: Record = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        if record.players.first().map(|p| &p.name) != Some(me) {
            continue;
        }
        let game = record.origin.as_ref().map_or(0, |o| o.game_id);
        let won = u8::from(record.winner == Some(0));
        let map = generate(record.seed, ice_and_fire_referee::League::Bronze);
        let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
        let valid = state.map().valid;
        let mut trained_at: HashMap<u32, u32> = HashMap::new();
        for c in state.units(0).iter() {
            if let Some(id) = state.unit_id(c) {
                trained_at.insert(id, 0);
            }
        }
        let mut i = 0;
        while i < record.turns.len() && state.outcome().is_none() {
            let seat = state.to_act();
            let turn = state.game_turn();
            let commands = line_of(&record, i, seat);
            if seat != 0 || !(7..=11).contains(&turn) {
                state.play_turn(&commands);
                if seat == 0 {
                    for id in units_by_id(&state, 0).keys() {
                        trained_at.entry(*id).or_insert(turn);
                    }
                }
                i += 1;
                continue;
            }
            // Our ply of a game turn 7 to 11.
            let before = units_by_id(&state, 0);
            state.play_turn(&commands);
            i += 1;
            let ours = units_by_id(&state, 0);
            for id in ours.keys() {
                trained_at.entry(*id).or_insert(turn);
            }
            let (our_trains, our_moves, _) = count(&commands);
            let after_us = state.clone();
            let active = after_us.active(0);
            let enemy_land = after_us.owned(1);
            let enemy_steps = steps(valid, after_us.active(1));
            let joints: Vec<bool> = (0..CELLS)
                .map(|c| {
                    active.test(c)
                        && c != HQ[0]
                        && flood(active.and_not(Bits::cell(c)), HQ[0]).count() + 1 < active.count()
                })
                .collect();
            // The enemy's next ply (its play_turn also starts our turn, when
            // our cut-off units die).
            let (their, ended) = if i < record.turns.len() && state.outcome().is_none() {
                let theirs = line_of(&record, i, 1);
                state.play_turn(&theirs);
                i += 1;
                (count(&theirs), false)
            } else {
                ((0, 0, 0), true)
            };
            let survivors = units_by_id(&state, 0);
            for (id, (cell, level)) in &ours {
                let fate = if ended {
                    "ended"
                } else if survivors.contains_key(id) {
                    "kept"
                } else if state.owned(1).test(*cell) {
                    "taken"
                } else {
                    "cut"
                };
                let (x, y) = (cell % SIZE, cell / SIZE);
                let moved = before.get(id).is_some_and(|(c, _)| c != cell);
                writeln!(
                    out,
                    "{game},{won},{turn},{id},{level},{},{},{},{},{},{},{},{fate},{our_trains},{our_moves},{},{},{},{},{}",
                    trained_at.get(id).copied().unwrap_or(turn),
                    u8::from(!before.contains_key(id)),
                    u8::from(moved),
                    x + y,
                    enemy_steps[*cell],
                    u8::from((Bits::cell(*cell).neighbours() & enemy_land) != Bits::EMPTY),
                    u8::from(joints[*cell]),
                    their.0,
                    their.1,
                    their.2,
                    active.count(),
                    after_us.active(1).count(),
                )
                .map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}
