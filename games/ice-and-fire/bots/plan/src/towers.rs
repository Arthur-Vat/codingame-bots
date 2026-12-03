//! Structural tower changes (E139): the towers of a finished plan that guard
//! nothing are dropped ([`prune`], [`PRUNE`]), and the tower offers of
//! `actions::generate` avoid cells the enemy can break by training a level 3
//! onto them (`actions::BREAK_AWARE`, [`keep_unbreakable`]).

use ice_and_fire_engine::{Bits, Command, State, HQ, SIZE};
use ice_and_fire_tactics::chain::cost_to;
use ice_and_fire_tactics::cut::cuts;

use crate::actions::CUT_LENGTH;
use crate::eval::threatened;

/// Whether the plan found is pruned of the towers that guard nothing (E139):
/// a tower stays only if it lowers what the enemy can take at its next turn,
/// lowers its best cut, raises its chain to our HQ while that chain is
/// affordable, or covers a breakable tower of ours. Off: the plan as found.
pub const PRUNE: bool = false;

/// The cells of `seat`'s side that the enemy can train a level 3 onto at its
/// next turn: those next to an active cell of the enemy (a tower there
/// falls to it, RULES.md "Capture").
pub fn breakable(state: &State, seat: usize) -> Bits {
    state.active(1 - seat).neighbours()
}

/// The cell of a tower command.
fn cell_of(x: u8, y: u8) -> usize {
    usize::from(y) * SIZE + usize::from(x)
}

/// The state after `commands` on a copy of `state`, or `None` if one is
/// refused.
fn replay(state: &State, commands: &[Command]) -> Option<State> {
    let mut after = state.clone();
    for &command in commands {
        if !after.apply(command) {
            return None;
        }
    }
    Some(after)
}

/// Cells of the first cut the enemy has after `end_turn` on `end` (0 if none).
fn enemy_cut(end: &State, enemy: usize) -> i64 {
    let mut next = end.clone();
    next.end_turn();
    cuts(&next, CUT_LENGTH, next.gold(enemy), 1)
        .first()
        .map_or(0, |cut| cut.cells)
}

/// Whether the tower on `cell` matters in `with` compared to `without`, the
/// end states of the plan with and without it, for the side `me`.
fn relevant(with: &State, without: &State, cell: usize, me: usize) -> bool {
    let enemy = 1 - me;
    if threatened(with, me) < threatened(without, me) {
        return true;
    }
    if enemy_cut(with, enemy) < enemy_cut(without, enemy) {
        return true;
    }
    let budget = without.gold(enemy) + 2 * without.income(enemy).max(0);
    let chain = cost_to(without, enemy, false, HQ[me]);
    if chain <= budget && cost_to(with, enemy, false, HQ[me]) > chain {
        return true;
    }
    let weak = breakable(with, me);
    let towers = with.towers() & with.active(me);
    let zone = Bits::cell(cell) | Bits::cell(cell).neighbours();
    (towers & weak & zone).iter().any(|other| other != cell)
}

/// `commands`, a plan for the player to act in `state`, without the towers
/// that are not [`relevant`], tried in order, each on the list that is left.
pub fn prune(state: &State, commands: &[Command]) -> Vec<Command> {
    let me = state.to_act();
    let mut list = commands.to_vec();
    let mut at = 0;
    while at < list.len() {
        let Command::BuildTower { x, y } = list[at] else {
            at += 1;
            continue;
        };
        let mut reduced = list.clone();
        reduced.remove(at);
        let (Some(with), Some(without)) = (replay(state, &list), replay(state, &reduced)) else {
            at += 1;
            continue;
        };
        if relevant(&with, &without, cell_of(x, y), me) {
            at += 1;
        } else {
            list = reduced;
        }
    }
    list
}

/// Rule (a) of the break-aware offers: of the candidate towers, `(cell,
/// threatened after it)`, drops each breakable one when some unbreakable
/// candidate leaves no more cells threatened. The order is kept.
pub fn keep_unbreakable(candidates: &[(usize, i64)], breakable: Bits) -> Vec<usize> {
    candidates
        .iter()
        .filter(|&&(cell, value)| {
            !breakable.test(cell)
                || !candidates
                    .iter()
                    .any(|&(other, v)| !breakable.test(other) && v <= value)
        })
        .map(|&(cell, _)| cell)
        .collect()
}
