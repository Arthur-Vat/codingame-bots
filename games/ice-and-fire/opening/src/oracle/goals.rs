//! What a plan reaches, the goals the plans are best for, and playing
//! openings and plans through the engine.

use ice_and_fire_early::zones::Zones;
use ice_and_fire_engine::{Bits, Command, State, HQ};

use super::search::{central, weighed, Plan, CENTRAL};
use crate::econ::distances;
use crate::solo;

/// What a plan reaches.
#[derive(Clone, Copy, Debug, Default)]
pub struct Reached {
    pub cells: i64,
    pub chokes: i64,
    /// Our cells within 2 steps of even between the HQs.
    pub middle: i64,
    /// The central weight of our cells for each top of [`CENTRAL`].
    pub central: [i64; 3],
}

pub fn reached(state: &State, me: usize, chokes: Bits, band: Bits) -> Reached {
    let owned = state.owned(me);
    Reached {
        cells: i64::from(state.active(me).count()),
        chokes: i64::from((owned & chokes).count()),
        middle: i64::from((owned & band).count()),
        central: CENTRAL.map(|top| weighed(&central(state, i64::from(top)), owned)),
    }
}

/// An opening played for `t` turns by `me`, the other passing: the state at
/// the start of each turn, the first included, and its plan.
pub fn play(
    state: &State,
    t: u32,
    mut turn: impl FnMut(&State) -> Vec<Command>,
) -> (Vec<State>, Plan) {
    let mut s = state.clone();
    let mut states = vec![s.clone()];
    let mut plan = Vec::new();
    for _ in 0..t {
        if s.outcome().is_none() {
            let commands = turn(&s);
            s = solo::advance(&s, &commands);
            plan.push(commands);
        } else {
            plan.push(Vec::new());
        }
        states.push(s.clone());
    }
    (states, plan)
}

/// The state after `plan` from `state`, the other side passing.
pub fn replay(state: &State, plan: &[Vec<Command>]) -> State {
    let mut s = state.clone();
    for commands in plan {
        if s.outcome().is_some() {
            break;
        }
        s = solo::advance(&s, commands);
    }
    s
}

/// What a plan is the best one found for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Goal {
    /// The most active cells.
    Cells,
    /// The most middle chokes within `margin` cells of the most cells.
    Chokes,
    /// The most cells of the middle band within `margin` cells of the most.
    Middle,
    /// The most central weight (E073: the linear weights with this top) at
    /// the most cells.
    Central(u8),
}

impl Goal {
    pub fn name(self) -> String {
        match self {
            Goal::Cells => "cells".to_string(),
            Goal::Chokes => "chokes".to_string(),
            Goal::Middle => "middle".to_string(),
            Goal::Central(top) => format!("central{top}"),
        }
    }

    pub fn parse(text: &str) -> Option<Goal> {
        [Goal::Cells, Goal::Chokes, Goal::Middle]
            .into_iter()
            .chain(CENTRAL.map(Goal::Central))
            .find(|g| g.name() == text)
    }

    /// The goal's value of what a plan reaches.
    pub fn of(self, r: &Reached) -> i64 {
        match self {
            Goal::Cells => r.cells,
            Goal::Chokes => r.chokes,
            Goal::Middle => r.middle,
            Goal::Central(top) => CENTRAL
                .iter()
                .position(|&t| t == top)
                .map_or(0, |i| r.central[i]),
        }
    }
}

/// The best plan found for one goal of one start and horizon.
#[derive(Clone, Debug)]
pub struct Best {
    pub goal: Goal,
    pub margin: u8,
    pub value: i64,
    pub cells: i64,
    /// Whether no plan does better: the search ended without its limit.
    pub proven: bool,
    pub plan: Plan,
}

/// The middle chokes and the middle band of `state`'s map for `me`.
pub fn zones_of(state: &State, me: usize) -> (Bits, Bits) {
    let chokes = Zones::of(state).middle_chokes();
    let ours = distances(state, Bits::cell(HQ[me]));
    let theirs = distances(state, Bits::cell(HQ[1 - me]));
    let mut band = Bits::EMPTY;
    for c in state.map().valid.iter() {
        if ours[c] != u8::MAX && theirs[c] != u8::MAX && ours[c].abs_diff(theirs[c]) <= 2 {
            band.set(c);
        }
    }
    (chokes, band)
}
