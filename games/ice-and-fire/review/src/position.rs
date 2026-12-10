//! Position files: a bank block turned into plain text that a model reads to
//! judge the position. Colours are absolute (red is seat 0, HQ at (0, 0)),
//! whoever is to move; the `played` line of a block is never read.

use ice_and_fire_engine::{League, State, HQ, SIZE};

use crate::trace::{board, metrics, side_metrics, Flow};

const NAMES: [&str; 2] = ["red", "blue"];

/// One block of a bank file, as [`blocks`] cuts it.
#[derive(Debug, PartialEq, Eq)]
pub struct Block {
    pub game: String,
    pub ply: usize,
    pub game_turn: u32,
    pub initial: String,
    pub turn: String,
}

/// The blocks of a bank file's text; the `played` and `reply` lines are
/// dropped.
pub fn blocks(text: &str) -> Result<Vec<Block>, String> {
    let mut out = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        if line.trim().is_empty() {
            continue;
        }
        let head: Vec<&str> = line.split_whitespace().collect();
        let [position, game, ply, game_turn] = head[..] else {
            return Err(format!("not a block header: {line:?}"));
        };
        if position != "position" {
            return Err(format!("not a block header: {line:?}"));
        }
        let number = |s: &str| format!("{s:?} is not a number in {line:?}");
        let ply = ply.parse().map_err(|_| number(ply))?;
        let game_turn = game_turn.parse().map_err(|_| number(game_turn))?;
        let (mut initial, mut turn, mut in_turn) = (String::new(), String::new(), false);
        loop {
            let Some(body) = lines.next() else {
                return Err(format!("the block of {line:?} has no end"));
            };
            if body == "end" {
                break;
            }
            if body == "turn" && !in_turn {
                in_turn = true;
            } else if body.starts_with("played ") || body.starts_with("reply ") {
                // Never shown to a model.
            } else {
                let part = if in_turn { &mut turn } else { &mut initial };
                part.push_str(body);
                part.push('\n');
            }
        }
        out.push(Block {
            game: game.to_string(),
            ply,
            game_turn,
            initial,
            turn,
        });
    }
    Ok(out)
}

fn coordinates(cell: usize) -> String {
    format!("({}, {})", cell % SIZE, cell / SIZE)
}

/// `seat`'s metrics by the trace's definitions, found by key.
fn column(state: &State, seat: usize) -> impl Fn(&str) -> i64 {
    let values = side_metrics(state, seat, &Flow::default());
    let keys: Vec<String> = metrics().into_iter().map(|m| m.key).collect();
    move |key| {
        let at = keys.iter().position(|k| k == key).expect("a known metric");
        values[at]
    }
}

/// The position file of `block`, with `area` in its header.
pub fn render(block: &Block, area: &str) -> Result<String, String> {
    let state = State::read(&block.initial, &block.turn, League::Bronze, block.game_turn)
        .map_err(|e| format!("{} {}: {e}", block.game, block.ply))?;
    let mover = state.to_act();
    let other = 1 - mover;
    let mut out = format!(
        "POSITION game {} ply {} game turn {}\nTO MOVE: {} (HQ at {}); opponent: {} (HQ at {})\nAREA: {area}\n\n",
        block.game,
        block.ply,
        block.game_turn,
        NAMES[mover],
        coordinates(HQ[mover]),
        NAMES[other],
        coordinates(HQ[other]),
    );

    let cols = [column(&state, 0), column(&state, 1)];
    let both = |key: &str| [cols[0](key), cols[1](key)];
    let rows: Vec<(&str, [i64; 2])> = vec![
        ("gold", [state.gold(0), state.gold(1)]),
        ("income", both("income")),
        ("gross income", both("gross_income")),
        ("upkeep", both("upkeep")),
        ("active cells", both("cells")),
        ("inactive cells", both("cut_off")),
        ("level-1 units", both("level1")),
        ("level-2 units", both("level2")),
        ("level-3 units", both("level3")),
        ("mines", both("mines")),
        ("towers", both("towers")),
        ("free mine spots", both("free_spots")),
        ("voronoi", both("voronoi")),
    ];
    let width = rows.iter().map(|r| r.0.len()).max().unwrap_or(0);
    out.push_str(&format!("{:<width$}  {:>6}  {:>6}\n", "", "red", "blue"));
    for (name, [red, blue]) in rows {
        out.push_str(&format!("{name:<width$}  {red:>6}  {blue:>6}\n"));
    }

    out.push_str("\nBOARD\n");
    for line in board(&state) {
        out.push_str(line.trim_end());
        out.push('\n');
    }

    out.push_str("\nUNITS\n");
    for (seat, name) in NAMES.iter().enumerate() {
        let mut cells: Vec<(u32, usize)> = state
            .units(seat)
            .iter()
            .map(|cell| (state.unit_id(cell).expect("a unit"), cell))
            .collect();
        cells.sort_unstable();
        for (id, cell) in cells {
            let level = state.unit_level(cell).expect("a unit");
            let turn = if seat != mover {
                "not its turn"
            } else if state.movable_units().test(cell) {
                "can move"
            } else {
                "cannot move"
            };
            out.push_str(&format!(
                "{} id {id} level {level} at {}, {turn}\n",
                name,
                coordinates(cell)
            ));
        }
    }

    out.push_str("\nBUILDINGS\n");
    for seat in 0..2 {
        let own = state.owned(seat);
        out.push_str(&format!(
            "{} HQ at {}, active\n",
            NAMES[seat],
            coordinates(HQ[seat])
        ));
        for (kind, cells) in [("mine", state.mines()), ("tower", state.towers())] {
            for cell in (cells & own).iter() {
                let status = if state.active(seat).test(cell) {
                    "active"
                } else {
                    "inactive"
                };
                out.push_str(&format!(
                    "{} {kind} at {}, {status}\n",
                    NAMES[seat],
                    coordinates(cell)
                ));
            }
        }
    }

    out.push_str("\nMINE SPOTS\n");
    for cell in state.map().spots.iter() {
        let owner = (0..2).find(|&s| state.owned(s).test(cell));
        let text = match owner {
            None => "neutral".to_string(),
            Some(s) if state.mines().test(cell) => format!("{} mine", NAMES[s]),
            Some(s) => format!(
                "free, on {} {} land{}",
                NAMES[s],
                if state.active(s).test(cell) {
                    "active"
                } else {
                    "inactive"
                },
                if state.unit_level(cell).is_some() {
                    ", a unit on it"
                } else {
                    ""
                }
            ),
        };
        out.push_str(&format!("{}: {text}\n", coordinates(cell)));
    }
    Ok(out)
}

/// The position files of a bank's text: the file name and text of each.
/// Two blocks of the same game and ply would share a file name, so they are refused.
pub fn files(bank: &str, area: &str) -> Result<Vec<(String, String)>, String> {
    let mut names = std::collections::HashSet::new();
    blocks(bank)?
        .iter()
        .map(|b| {
            let name = format!("{}-{}.txt", b.game, b.ply);
            if !names.insert(name.clone()) {
                return Err(format!("game {} ply {} appears twice", b.game, b.ply));
            }
            Ok((name, render(b, area)?))
        })
        .collect()
}

#[cfg(test)]
mod tests;
