//! Structural tower changes (E139): the towers of a finished plan that guard
//! nothing are dropped ([`prune`], [`PRUNE`]), and the tower offers of
//! `actions::generate` avoid cells the enemy can break by training a level 3
//! onto them (`actions::BREAK_AWARE`, [`keep_unbreakable`]).

use ice_and_fire_engine::state::BUILD_COST;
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

/// Whether every tower the search may play avoids breakable cells (E139b),
/// whichever source offered it (the tower offers, step-and-guard,
/// fall-back, the towers on or behind a contested cell, the blockers of the
/// replies): see [`unbreak`]. Off: the actions as offered.
pub const BREAK_ALL: bool = false;

/// With [`BREAK_ALL`]: whether an action whose breakable tower has no
/// unbreakable replacement is also offered with a cover tower beside it.
pub const BREAK_COVER: bool = false;

/// The best unbreakable cell to put the tower of `commands[at]` on instead,
/// among its cell's free neighbours of `spare`: the one that leaves fewest
/// of our cells threatened, if that is no more than `limit`, with the
/// commands so changed. `None` if none does.
fn best_swap(
    state: &State,
    commands: &[Command],
    at: usize,
    spare: Bits,
    limit: i64,
) -> Option<(i64, Vec<Command>)> {
    let me = state.to_act();
    let Command::BuildTower { x, y } = commands[at] else {
        return None;
    };
    let mut best: Option<(i64, Vec<Command>)> = None;
    for other in (Bits::cell(cell_of(x, y)).neighbours() & spare).iter() {
        let (ox, oy) = crate::actions::xy(other);
        let mut changed = commands.to_vec();
        changed[at] = Command::BuildTower { x: ox, y: oy };
        if changed[..at].contains(&changed[at]) || changed[at + 1..].contains(&changed[at]) {
            continue;
        }
        let Some(after) = replay(state, &changed) else {
            continue;
        };
        let value = threatened(&after, me);
        if value <= limit && best.as_ref().is_none_or(|(v, _)| value < *v) {
            best = Some((value, changed));
        }
    }
    best
}

/// E139b: in `actions`, the actions of the player to act in `state`, each
/// tower on a breakable cell ([`breakable`]) moves to the free unbreakable
/// neighbour that leaves no more of our cells threatened after the action
/// (the fewest if several); when none does and [`BREAK_COVER`] is on, the
/// action is also offered with a second tower on the best free unbreakable
/// neighbour, if the gold allows it. Actions that become the same as
/// another are dropped.
pub fn unbreak(state: &State, actions: &mut Vec<crate::actions::Action>) {
    use crate::actions::Action;
    let me = state.to_act();
    let weak = breakable(state, me);
    let spare = (state.empty_cells() & state.active(me))
        .and_not(state.map().spots)
        .and_not(weak);
    if (weak & spare.neighbours()).is_empty() {
        return;
    }
    let mut added = Vec::new();
    let mut any = false;
    for action in actions.iter_mut() {
        let mut commands = action.commands().to_vec();
        let mut changed = false;
        for at in 0..commands.len() {
            let Command::BuildTower { x, y } = commands[at] else {
                continue;
            };
            if !weak.test(cell_of(x, y)) {
                continue;
            }
            let Some(after) = replay(state, &commands) else {
                break;
            };
            let limit = threatened(&after, me);
            if let Some((_, swapped)) = best_swap(state, &commands, at, spare, limit) {
                commands = swapped;
                changed = true;
            } else if BREAK_COVER && after.gold(me) >= BUILD_COST {
                let mut covered = commands.clone();
                covered.push(Command::BuildTower { x, y });
                let last = covered.len() - 1;
                if let Some((_, with_cover)) = best_swap(state, &covered, last, spare, i64::MAX) {
                    added.push(Action::Many(with_cover));
                }
            }
        }
        if changed {
            any = true;
            *action = match commands.as_slice() {
                [one] => Action::One(*one),
                _ => Action::Many(commands),
            };
        }
    }
    if !any && added.is_empty() {
        return;
    }
    actions.extend(added);
    let mut seen: Vec<Vec<Command>> = Vec::with_capacity(actions.len());
    actions.retain(|action| {
        let key = action.commands().to_vec();
        if seen.contains(&key) {
            false
        } else {
            seen.push(key);
            true
        }
    });
}
