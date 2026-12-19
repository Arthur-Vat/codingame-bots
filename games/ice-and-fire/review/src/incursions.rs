//! The incursions of each side of the CodinGame games
//! (`codingame-incursions`), as CSV: one row a side and game turn. Asked by
//! the owner on 2026-12-19: units (or a chain of cells) inside the
//! opponent's land that the opponent cannot punish, with several moves
//! open, look strong in zasmu's games, with level-2 units in particular.
//!
//! The row of side `y` is measured at the start of the opponent's ply
//! (`x`, the side to act), right after `y` played: what `x` can do to `y`'s
//! units now. For each unit of `y` on its active cells:
//!
//! - `contact`: it has a neighbour owned by `x`;
//! - `killable`: `x` can enter its cell this turn: by moving a unit of its
//!   own next to it that beats it, or by training one that beats it on its
//!   cell, next to `x`'s active cells after one step of its movers, or
//!   after one more level-1 training when its gold pays for both;
//! - `cuttable`: one capture that `x` can make this turn (a move of one of
//!   its units, or a training next to its active cells within its gold)
//!   leaves the unit's cell cut off from `y`'s HQ;
//! - `safe`: neither killable nor cuttable;
//! - `into`: the cells of `x` next to it that it may enter at `y`'s next
//!   turn as things stand (its degrees of freedom in the enemy's land);
//! - `threat`: the most active cells of `x` that one such step would cut off
//!   from `x`'s HQ.
//!
//! The columns count, among `y`'s units: `contact` (by level), the safe ones
//! in contact (by level), those also with one and two cells to enter or
//! more, the summed and largest threat of the safe ones in contact, and the
//! killable and cuttable ones in contact. `salient` counts `y`'s active
//! cells with two neighbours of `x` or more (a chain into the enemy's land),
//! `salient_safe` those no single capture of `x` cuts off.

use std::fmt::Write as _;

use ice_and_fire_engine::{Bits, Outcome, State, HQ};

use crate::profiles::{prepare, read_index, Request};
use crate::replay::{replay, Game};
use crate::trace::best_cut_within;

/// The CSV header of `codingame-incursions`.
pub const HEADER: &str = "game_id,kind,seat,player,opponent,won,turn,active,enemy_active,gold,enemy_gold,units,l1,l2,l3,contact,contact_l1,contact_l2,contact_l3,safe,safe_l1,safe_l2,safe_l3,safe_into1,safe_into2,safe_threat,safe_threat_max,killable,cuttable,salient,salient_safe,x_cut5,x_cut5_cost,x_cut7,x_took\n";

/// The cells of `region` connected to `start` within it.
fn flood(region: Bits, start: usize) -> Bits {
    if !region.test(start) {
        return Bits::EMPTY;
    }
    let mut reached = Bits::cell(start);
    loop {
        let next = (reached | reached.neighbours()) & region;
        if next == reached {
            return reached;
        }
        reached = next;
    }
}

/// The cheapest level of a unit of `seat` that may enter `cell`, if any.
fn cheapest_entry(state: &State, seat: usize, cell: usize) -> Option<u8> {
    (1..=3u8).find(|&level| state.enterable(seat, level).test(cell))
}

/// What `x` can reach this turn: the cells its movers step into, and the
/// cells it can capture once (a step or a training within its gold).
struct Reach {
    /// `x`'s active cells and the cells its movers can step into.
    stepped: Bits,
    /// The cells `x` can capture with one action this turn.
    capturable: Bits,
}

fn reach_of(state: &State, x: usize) -> Reach {
    let active = state.active(x);
    let movers = state.units(x) & active;
    let gold = state.gold(x);
    let mut stepped = active;
    let mut capturable = Bits::EMPTY;
    for m in movers.iter() {
        let level = state.unit_level(m).unwrap_or(1);
        let into = Bits::around(m) & state.enterable(x, level);
        stepped |= into;
        capturable |= into;
    }
    let near = active.neighbours() & state.map().valid;
    for level in 1..=3u8 {
        if gold >= 10 * i64::from(level) {
            capturable |= near & state.enterable(x, level);
        }
    }
    Reach {
        stepped,
        capturable,
    }
}

/// Whether `x` can enter `cell` (holding a unit of `y`) this turn.
fn killable(state: &State, x: usize, cell: usize, reach: &Reach) -> bool {
    let active = state.active(x);
    let movers = state.units(x) & active & Bits::around(cell);
    for m in movers.iter() {
        let level = state.unit_level(m).unwrap_or(1);
        if state.enterable(x, level).test(cell) {
            return true;
        }
    }
    let Some(level) = cheapest_entry(state, x, cell) else {
        return false;
    };
    let cost = 10 * i64::from(level);
    let gold = state.gold(x);
    if gold >= cost && (reach.stepped | reach.stepped.neighbours()).test(cell) {
        return true;
    }
    if gold >= cost + 10 {
        let wider = reach.stepped
            | (reach.stepped.neighbours() & state.enterable(x, 1) & state.map().valid);
        if wider.neighbours().test(cell) {
            return true;
        }
    }
    false
}

/// The active cells of `y` that one capture of `x` this turn cuts off from
/// `y`'s HQ (the captured cell left out).
fn cuttable(state: &State, y: usize, reach: &Reach) -> Bits {
    let region = state.active(y);
    let mut out = Bits::EMPTY;
    for a in (reach.capturable & region).iter() {
        if a == HQ[y] {
            continue;
        }
        let mut without = region;
        without.clear(a);
        let kept = flood(without, HQ[y]);
        out |= without.and_not(kept);
    }
    out
}

/// The most active cells of `x` that `y`'s unit of `level` at `cell` would
/// cut off with one step, and the cells of `x` it may enter.
fn threat_of(state: &State, y: usize, cell: usize, level: u8) -> (u32, u32) {
    let x = 1 - y;
    let into = Bits::around(cell) & state.owned(x) & state.enterable(y, level);
    let active = state.active(x);
    let mut best = 0;
    for n in (into & active).iter() {
        let mut without = active;
        without.clear(n);
        let kept = flood(without, HQ[x]);
        best = best.max(without.and_not(kept).count());
    }
    (best, into.count())
}

/// Appends the rows of `game`, one a side and turn up to game turn `turns`.
fn game_rows(
    out: &mut String,
    game_id: &str,
    kind: &str,
    names: &[String; 2],
    game: &Game,
    recorded_winner: Option<usize>,
    turns: u32,
) {
    let winner = match game.end.outcome() {
        Some(Outcome::Win(w)) => Some(w),
        Some(Outcome::Draw) => None,
        None => recorded_winner,
    };
    for (ply, step) in game.steps.iter().enumerate() {
        let state = &step.state;
        if state.game_turn() > turns {
            break;
        }
        let x = state.to_act();
        let y = 1 - x;
        let reach = reach_of(state, x);
        let cut = cuttable(state, y, &reach);
        let enemy = state.owned(x);
        let mut c = [0u32; 26];
        let units = state.units(y) & state.active(y);
        for u in units.iter() {
            let level = state.unit_level(u).unwrap_or(1);
            let li = usize::from(level);
            c[0] += 1;
            c[li] += 1;
            if (Bits::around(u) & enemy).is_empty() {
                continue;
            }
            c[4] += 1;
            c[4 + li] += 1;
            let kill = killable(state, x, u, &reach);
            let cuts = cut.test(u);
            if kill {
                c[18] += 1;
            }
            if cuts {
                c[19] += 1;
            }
            if kill || cuts {
                continue;
            }
            c[8] += 1;
            c[8 + li] += 1;
            let (threat, into) = threat_of(state, y, u, level);
            if into >= 1 {
                c[12] += 1;
            }
            if into >= 2 {
                c[13] += 1;
            }
            c[14] += threat;
            c[15] = c[15].max(threat);
        }
        let mine = state.active(y);
        for cell in mine.iter() {
            if (Bits::around(cell) & enemy).count() >= 2 {
                c[20] += 1;
                if !cut.test(cell) {
                    c[21] += 1;
                }
            }
        }
        // What `x`, to act, could cut off of `y`'s land with its gold, and
        // the active cells of `y` it took or cut off in this turn.
        let gold = state.gold(x);
        let (cut5, cut5_cost) = best_cut_within(state, x, gold, 5, 8);
        let (cut7, _) = best_cut_within(state, x, gold, 7, 16);
        let after = game.steps.get(ply + 1).map_or(&game.end, |s| &s.state);
        let took = i64::from(state.active(y).count()) - i64::from(after.active(y).count());
        let won = match winner {
            Some(w) if w == y => "1",
            Some(_) => "0",
            None => "",
        };
        let _ = writeln!(
            out,
            "{game_id},{kind},{y},{},{},{won},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            names[y],
            names[x],
            state.game_turn(),
            state.active(y).count(),
            state.active(x).count(),
            state.gold(y),
            state.gold(x),
            c[0],
            c[1],
            c[2],
            c[3],
            c[4],
            c[5],
            c[6],
            c[7],
            c[8],
            c[9],
            c[10],
            c[11],
            c[12],
            c[13],
            c[14],
            c[15],
            c[18],
            c[19],
            c[20],
            c[21]
        );
        // The same row's last columns, on the side to act.
        out.pop();
        let _ = writeln!(out, ",{cut5},{cut5_cost},{cut7},{took}");
    }
}

/// The CSV of `codingame-incursions`: one row a side and game turn up to
/// `turns`, for the games of the request's players (all when none).
pub fn run(request: &Request, turns: u32) -> Result<String, String> {
    let index = request.data.join("index.jsonl");
    let (entries, _) = read_index(&index, request)?;
    let mut out = String::from(HEADER);
    for entry in &entries {
        let Ok((meta, record)) = prepare(&request.data, entry, &request.me) else {
            continue;
        };
        let names = [
            record.players[0].name.clone(),
            record.players[1].name.clone(),
        ];
        if !request.players.is_empty() && !names.iter().any(|n| request.players.contains(n)) {
            continue;
        }
        let winner = record.winner;
        let game_id = meta.game_id.to_string();
        let game = replay(&game_id, record);
        game_rows(&mut out, &game_id, &meta.kind, &names, &game, winner, turns);
    }
    Ok(out)
}
