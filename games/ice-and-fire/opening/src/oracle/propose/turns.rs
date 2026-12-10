//! The turns a side can play in the opening proposals: the oracle's moves
//! and trainings, with the enemy's land frozen (never entered), mines, and
//! the owner's rule for the unit nearest the centre (R10).

use ice_and_fire_engine::{Bits, Command, State, SIZE};

use super::measures::Centre;
use crate::oracle::search::xy;

/// What R10 asks of a turn from a position (our reading of the owner's rule,
/// see [`toward_centre`]).
#[derive(Default)]
pub(super) struct Required {
    /// The unit nearest the centre set, when it must move: its cell, its id
    /// and the neighbours strictly nearer the centre it may enter.
    pub unit: Option<(usize, u32, Bits)>,
    /// With no unit, the cells the first training may be on.
    pub first_train: Option<Bits>,
}

/// The cells `me` may train a level-1 unit on: next to its active land,
/// enterable, not its own, not the frozen enemy's.
pub(super) fn trainable(state: &State, me: usize, frozen: Bits) -> Bits {
    (state.near_active(me) & state.enterable(me, 1) & state.map().valid)
        .and_not(state.owned(me))
        .and_not(frozen)
}

/// The cells a unit of `level` standing on `cell` may step to.
fn steppable(state: &State, me: usize, frozen: Bits, cell: usize, level: u8) -> Bits {
    (Bits::cell(cell).neighbours() & state.enterable(me, level) & state.map().valid).and_not(frozen)
}

/// What R10 asks of `me`'s turn from `state`, with `frozen` the cells it
/// may not enter.
pub(super) fn required(state: &State, me: usize, frozen: Bits, centre: &Centre) -> Required {
    let nearest = state
        .units(me)
        .iter()
        .map(|c| (centre.dist[c], state.unit_id(c).unwrap_or(0), c))
        .min();
    let Some((dist, id, cell)) = nearest else {
        let cells = trainable(state, me, frozen);
        let least = cells.iter().map(|c| centre.dist[c]).min();
        let first_train = least.map(|least| {
            let mut ok = Bits::EMPTY;
            for c in cells.iter().filter(|&c| centre.dist[c] == least) {
                ok.set(c);
            }
            ok
        });
        return Required {
            unit: None,
            first_train,
        };
    };
    if dist == 0 {
        return Required::default();
    }
    let level = state.unit_level(cell).unwrap_or(1);
    let mut nearer = Bits::EMPTY;
    for c in steppable(state, me, frozen, cell, level).iter() {
        if centre.dist[c] < dist {
            nearer.set(c);
        }
    }
    Required {
        unit: (!nearer.is_empty()).then_some((cell, id, nearer)),
        first_train: None,
    }
}

/// Whether `me`'s `turn` from `state` keeps the owner's rule for the opening
/// ("towards the center first, for the closest unit, during the full
/// opening"; R10 of the area bank). This is our reading of it, to be
/// confirmed at gate 2: with the enemy's land frozen, if `me` has units, the
/// unit nearest the centre set (steps over non-void cells, ties by the lowest
/// unit id) must, unless it is on a centre cell, move to a neighbour strictly
/// nearer the centre set when it may enter one; with no unit (game turn 1),
/// the turn's first training must be on a trainable cell nearest the centre
/// set. A turn with no training, then, keeps the rule.
pub fn toward_centre(state: &State, me: usize, turn: &[Command]) -> bool {
    let centre = Centre::new(state.map());
    let need = required(state, me, state.owned(1 - me), &centre);
    let cell = |x: u8, y: u8| {
        (usize::from(x) < SIZE && usize::from(y) < SIZE)
            .then(|| usize::from(y) * SIZE + usize::from(x))
    };
    if let Some((_, id, nearer)) = need.unit {
        let moved = turn.iter().any(|c| match *c {
            Command::Move { id: i, x, y } => i == id && cell(x, y).is_some_and(|c| nearer.test(c)),
            _ => false,
        });
        if !moved {
            return false;
        }
    }
    if let Some(ok) = need.first_train {
        let first = turn.iter().find_map(|c| match *c {
            Command::Train { x, y, .. } => Some(cell(x, y)),
            _ => None,
        });
        if let Some(first) = first {
            return first.is_some_and(|c| ok.test(c));
        }
    }
    true
}

/// How a turn is generated.
pub(super) struct Rules<'a> {
    pub me: usize,
    /// The cells `me` never enters: the enemy's land.
    pub frozen: Bits,
    /// R10 applies, with this centre; the units move nearest the centre
    /// first.
    pub centre: Option<&'a Centre>,
    /// `BUILD MINE` on free spots of the active land.
    pub mines: bool,
    /// Moves that take no cell are tried.
    pub waste: bool,
    /// A unit may stay even when it could take a cell.
    pub stay: bool,
}

/// Every turn of `me` from `state` under `rules` (moves, mines, trainings),
/// each passed to `out` as the state after it, before the turn ends, with
/// its commands. Mines come after the moves and before the trainings, in
/// this one order: they and the trainings spend the same gold in any order,
/// and a mine's spot is an own cell, which no training takes.
pub(super) fn turns(state: &State, rules: &Rules, out: &mut dyn FnMut(State, &[Command])) {
    let need = rules
        .centre
        .map(|c| required(state, rules.me, rules.frozen, c))
        .unwrap_or_default();
    let mut units: Vec<usize> = state.movable_units().iter().collect();
    if let Some(c) = rules.centre {
        units.sort_by_key(|&u| (c.dist[u], state.unit_id(u).unwrap_or(0)));
    }
    let mut after_moves = Vec::new();
    moves(
        state.clone(),
        rules,
        &need,
        &units,
        Vec::new(),
        &mut after_moves,
    );
    for (s, commands) in after_moves {
        let spots: Vec<usize> = if rules.mines {
            (s.active(rules.me) & s.map().spots & s.empty_cells())
                .iter()
                .collect()
        } else {
            Vec::new()
        };
        let most = if rules.mines {
            s.gold(rules.me) / 15
        } else {
            0
        };
        mines(s, rules, &need, &spots, most, commands, out);
    }
}

fn moves(
    state: State,
    rules: &Rules,
    need: &Required,
    units: &[usize],
    commands: Vec<Command>,
    out: &mut Vec<(State, Vec<Command>)>,
) {
    let Some((&from, rest)) = units.split_first() else {
        out.push((state, commands));
        return;
    };
    let Some((id, level)) = state.unit_at(from) else {
        moves(state, rules, need, rest, commands, out);
        return;
    };
    let me = rules.me;
    let enter = steppable(&state, me, rules.frozen, from, level);
    let forced = need.unit.filter(|u| u.0 == from).map(|u| u.2);
    // A unit on a free spot of the active land may step aside to an own cell
    // even when moves that take no cell are not tried (the last turn), so
    // that a mine can be built on the spot it leaves.
    let frees = rules.mines
        && state.gold(me) >= 15
        && (state.map().spots & state.active(me)).test(from)
        && !state.mines().test(from);
    let mut took = false;
    for to in enter.iter() {
        if forced.is_some_and(|nearer| !nearer.test(to)) {
            continue;
        }
        let capture = !state.owned(me).test(to);
        if !capture && !rules.waste && forced.is_none() && !frees {
            continue;
        }
        let mut next = state.clone();
        let (x, y) = xy(to);
        let command = Command::Move { id, x, y };
        if next.apply(command) {
            took |= capture;
            let mut more = commands.clone();
            more.push(command);
            moves(next, rules, need, rest, more, out);
        }
    }
    if forced.is_none() && (rules.waste || rules.stay || !took) {
        moves(state, rules, need, rest, commands, out);
    }
}

/// Every set of mines on `spots` that the gold allows (at most `most`), in
/// increasing cell order, then the trainings that follow.
fn mines(
    state: State,
    rules: &Rules,
    need: &Required,
    spots: &[usize],
    most: i64,
    commands: Vec<Command>,
    out: &mut dyn FnMut(State, &[Command]),
) {
    if most > 0 {
        for (i, &cell) in spots.iter().enumerate() {
            let mut next = state.clone();
            let (x, y) = xy(cell);
            let command = Command::BuildMine { x, y };
            if next.apply(command) {
                let mut more = commands.clone();
                more.push(command);
                mines(next, rules, need, &spots[i + 1..], most - 1, more, out);
            }
        }
    }
    trainings(
        state,
        rules,
        need.first_train,
        None,
        Bits::EMPTY,
        commands,
        out,
    );
}

/// The level-1 trainings that may follow: any set of trainable cells, each
/// set once (a cell is picked after a higher one only when that one made it
/// trainable). With `first` the first training is on one of its cells, and
/// the others follow in the same order from there.
fn trainings(
    state: State,
    rules: &Rules,
    first: Option<Bits>,
    last: Option<usize>,
    before: Bits,
    commands: Vec<Command>,
    out: &mut dyn FnMut(State, &[Command]),
) {
    out(state.clone(), &commands);
    let me = rules.me;
    if state.gold(me) < 10 {
        return;
    }
    let all = trainable(&state, me, rules.frozen);
    let mut cells = all;
    if let Some(ok) = first {
        cells &= ok;
    }
    for cell in cells.iter() {
        let new = !before.test(cell);
        if last.is_some_and(|l| cell < l) && !new {
            continue;
        }
        let mut next = state.clone();
        let (x, y) = xy(cell);
        let command = Command::Train { level: 1, x, y };
        if next.apply(command) {
            let mut more = commands.clone();
            more.push(command);
            let after = if first.is_some() { None } else { Some(cell) };
            trainings(next, rules, None, after, all, more, out);
        }
    }
}
