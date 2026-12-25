//! The actions of the search: what can be added to a plan in a state.
//!
//! Single commands: each move of a movable unit to a neighbouring cell it may
//! enter; each training at the lowest level that may enter a cell (so a
//! higher level only where it kills a unit or passes a tower), on cells that
//! are not active cells of ours (E045), whose blockers the search adds
//! (E044); each tower on a border cell that guards something (E026); and a
//! mine on the free spots that the enemy's chains of trainings need the most
//! gold to reach, ties kept (E141).
//!
//! Macro actions: a unit steps off a cell of ours that the enemy can reach at
//! its next turn, and the cell it leaves gets a tower, so that a unit that
//! holds the front can move: into a neutral cell (E070), or onto a cell of
//! ours next to the enemy's land (E076); the best few cuts of the enemy's
//! territory; and the lethal chain of trainings, if there is one.
//!
//! Every action is checked by applying it on a clone, so a list may hold some
//! that the rules refuse. What was tried here and lost (longer rushes,
//! defended centre cells, a wall of towers, no dead ends, chains to mine
//! spots) is in the journal, E045 to E141.

use ice_and_fire_engine::state::BUILD_COST;
use ice_and_fire_engine::{Bits, Command, State, CELLS, HQ, SIZE};
use ice_and_fire_tactics::chain::{chain_to, cost_to, costs_moving};

use crate::cuts::cuts;
use crate::eval::{movers, reach, threatened};

/// Cuts offered as macro actions.
pub const MACRO_CUTS: usize = 4;
/// Longest cut, in trainings: 5 since E014 (4 before).
pub const CUT_LENGTH: usize = 5;
/// Longest cut offered as a macro action, in trainings: [`CUT_LENGTH`] before
/// E220, but at a turn search's first step.
pub const MACRO_LENGTH: usize = 7;

/// One step of a plan: a command, or a short chain of commands that go
/// together.
#[derive(Clone)]
pub enum Action {
    One(Command),
    Many(Vec<Command>),
}

impl Action {
    /// The commands, in the order they are applied.
    pub fn commands(&self) -> &[Command] {
        match self {
            Action::One(command) => std::slice::from_ref(command),
            Action::Many(commands) => commands,
        }
    }
}

pub fn xy(cell: usize) -> (u8, u8) {
    ((cell % SIZE) as u8, (cell / SIZE) as u8)
}

/// The actions for the player to act in `state`, in `out` (cleared first), in
/// a fixed order, with the cut finder's best `limit` cuts of at most `length`
/// trainings.
pub fn generate(state: &State, out: &mut Vec<Action>, (length, limit): (usize, usize)) {
    out.clear();
    if state.outcome().is_some() {
        return;
    }
    let me = state.to_act();
    let enemy = 1 - me;
    let map = state.map();
    let enter = state.enterable_by_level(me);
    let steps =
        |from: usize, level: u8| Bits::cell(from).neighbours() & enter[usize::from(level) - 1];
    for from in state.movable_units().iter() {
        if let Some((id, level)) = state.unit_at(from) {
            for to in steps(from, level).iter() {
                let (x, y) = xy(to);
                out.push(Action::One(Command::Move { id, x, y }));
            }
        }
    }

    let gold = state.gold(me);
    let (ours, theirs) = (state.owned(me), state.owned(enemy));
    // Our inactive cells stay offered: a training there joins them again.
    let near = state.near_active(me);
    let mut cells = near.and_not(state.active(me));
    for level in 1..=3 {
        if gold < 10 * i64::from(level) {
            break;
        }
        let may = enter[usize::from(level) - 1];
        for cell in (cells & may).iter() {
            let (x, y) = xy(cell);
            out.push(Action::One(Command::Train { level, x, y }));
        }
        cells = cells.and_not(may);
    }

    if gold >= BUILD_COST {
        let free = ours & near & state.empty_cells();
        let spots = free & map.spots;
        let mut costs = [0; CELLS];
        if spots.count() > 1 {
            costs = costs_moving(state, enemy, movers(state, enemy));
        }
        let most = spots.iter().map(|cell| costs[cell]).max();
        for cell in spots.iter() {
            if Some(costs[cell]) == most {
                let (x, y) = xy(cell);
                out.push(Action::One(Command::BuildMine { x, y }));
            }
        }

        // A tower guards something when it lowers the cells of ours that the
        // enemy can take at its next turn, or raises the enemy's chain to our
        // HQ while the enemy can pay for it within two of its turns. A tower
        // only makes harder to enter its own cell and the cells next to it
        // (RULES.md, protection), so where the enemy reaches none of them it
        // cannot lower the threats, and the state is not copied unless the HQ
        // may need a guard: the same answer, cheaper.
        let reach = reach(state, enemy);
        let threats = i64::from((reach & state.active(me)).count());
        let chain = cost_to(state, enemy, false, HQ[me]);
        let hq_guard = chain <= state.gold(enemy) + 2 * state.income(enemy).max(0);
        let border = map.valid.and_not(ours).neighbours();
        for cell in (free & border).and_not(map.spots).iter() {
            let zone = Bits::cell(cell) | Bits::cell(cell).neighbours();
            if !hq_guard && (zone & reach).is_empty() {
                continue;
            }
            let (x, y) = xy(cell);
            let tower = Command::BuildTower { x, y };
            let mut after = state.clone();
            if after.apply(tower)
                && (threatened(&after, me) < threats
                    || hq_guard && cost_to(&after, enemy, false, HQ[me]) > chain)
            {
                out.push(Action::One(tower));
            }
        }

        let leaving = (state.movable_units() & reach).and_not(map.spots);
        for (units, onto) in [
            (leaving, map.valid.and_not(ours | theirs)),
            (leaving & state.active(me), ours & theirs.neighbours()),
        ] {
            for from in units.iter() {
                if let Some((id, level)) = state.unit_at(from) {
                    let (x, y) = xy(from);
                    let tower = Command::BuildTower { x, y };
                    for to in (steps(from, level) & onto).iter() {
                        let (x, y) = xy(to);
                        out.push(Action::Many(vec![Command::Move { id, x, y }, tower]));
                    }
                }
            }
        }
    }

    // The best cuts, and the lethal chain. A chain of one training is a single
    // training already.
    let cuts = cuts(state, length, gold, limit).into_iter();
    let lethal = chain_to(state, HQ[enemy], gold).map(|chain| chain.commands);
    for commands in cuts.map(|cut| cut.commands).chain(lethal) {
        if commands.len() > 1 {
            out.push(Action::Many(commands));
        }
    }
}
