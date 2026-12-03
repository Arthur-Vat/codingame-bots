//! Towers that avoid cells the enemy can break by training a level 3 onto
//! them (E139b): [`unbreak`], under [`BREAK_ALL`] and [`BREAK_COVER`].

use ice_and_fire_engine::state::BUILD_COST;
use ice_and_fire_engine::{Bits, Command, State, SIZE};

use crate::actions::{xy, Action};
use crate::eval::threatened;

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
        let (ox, oy) = xy(other);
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
pub fn unbreak(state: &State, actions: &mut Vec<Action>) {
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
