//! An opening played by a plan of the first turn (E004): the plan is made on
//! the first turn with its long time and replayed while our side of the
//! board is as the plan predicted (the opponent played as the model, or its
//! moves did not touch us), then the default step up to the predicted middle
//! game; otherwise, and after that, a new plan is made within the turn's
//! time.
//!
//! With [`Planner::Solo`] (E010) the plan is [`crate::solo::plan`]'s, our
//! side alone for a few turns, and it is made again whenever it runs out
//! before the middle game.

use std::time::Instant;

use ice_and_fire_engine::{Command, State};

use crate::assign;
use crate::econ::{Buy, Params};
use crate::plan::{self, side_key, Context, Step};
use crate::rollout::{choose, CAP};
use crate::score::Settings;
use crate::solo::{self, Objective};

/// Which planner makes the plans.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Planner {
    /// [`plan::beam`] with this width on the first turn and the replan width
    /// later.
    Beam { width: usize, replan: usize },
    /// S2: the weight set whose rollout scores best, played with the payback
    /// rule ([`crate::rollout::choose`]).
    Choose,
    /// E010: [`solo::plan`] over `turns` of our turns, the opponent passing,
    /// with [`solo::SETS`] as the weight sets (`sets` must hold them), the
    /// `objective`, and beams up to `width` when there is no deadline; again
    /// for `turns` turns whenever the plan runs out or our side differs from
    /// it, and every turn from game turn `replan_from` (E073: the plan
    /// then starts from the real position, the enemy's cells as they are;
    /// 0: never). The opening ends only at the middle game.
    Solo {
        turns: usize,
        width: usize,
        objective: Objective,
        replan_from: u32,
    },
    /// E072: [`assign::turn`] every turn, no plan kept; the opening ends
    /// only at the middle game. Played only when
    /// [`assign::JOINT_ASSIGNMENT`] is set.
    Assign(assign::Settings),
}

/// E133: whom the opening picks the tie order for, by
/// [`crate::ties::mirrored_is_better`], when it makes its first plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TiePick {
    /// No pick: the weight sets' ties stay as they are.
    Off,
    /// Blue (seat 1) only.
    Blue,
    /// Either seat.
    Both,
}

/// The opening's memory between turns.
pub struct Planned {
    pub planner: Planner,
    /// The weight sets of the steps; the first is the default.
    pub sets: Vec<Params>,
    /// The opponent's model.
    pub model: Params,
    plan: Vec<Step>,
    /// Our side's key expected at the start of each turn of the plan.
    expected: Vec<u64>,
    played: usize,
    /// Plans made so far, the first included.
    pub plans: u32,
    /// E133: whom the tie order is picked for.
    pub tie_pick: TiePick,
    /// Whether the middle game has begun: the opening is then over for good.
    over: bool,
}

impl Planned {
    pub fn new(planner: Planner, sets: Vec<Params>, model: Params) -> Planned {
        Planned {
            planner,
            sets,
            model,
            plan: Vec::new(),
            expected: Vec::new(),
            played: 0,
            plans: 0,
            tie_pick: TiePick::Off,
            over: false,
        }
    }

    /// This opening with the tie order picked as `tie_pick` says (E133).
    pub fn with_tie_pick(mut self, tie_pick: TiePick) -> Planned {
        self.tie_pick = tie_pick;
        self
    }

    /// Whether the opening still plays in `state`, at our start of turn. It
    /// ends for good at the middle game: when we can pay a chain of trainings
    /// to an enemy cell ([`crate::middle::reached`]), or when the plan's
    /// prediction, on track to its end, has reached the middle game (at the
    /// enemy's start of turn, which we do not see).
    pub fn playing(&mut self, state: &State) -> bool {
        let solo = matches!(self.planner, Planner::Solo { .. } | Planner::Assign(_));
        let predicted = !solo && self.plans > 0 && self.played >= self.expected.len();
        if !self.over && (predicted || crate::middle::reached(state)) {
            self.over = true;
        }
        !self.over
    }

    /// Ends the opening for good, as the middle game does (E067).
    pub fn end(&mut self) {
        self.over = true;
    }

    /// The commands of our turn in `state`: the plan's next step, after a new
    /// plan if needed, searched until `deadline`.
    pub fn turn(&mut self, state: &State, deadline: Option<Instant>) -> Vec<Command> {
        if self.plans == 0 && matches!(self.planner, Planner::Solo { .. }) {
            let me = state.to_act();
            let applies = match self.tie_pick {
                TiePick::Off => false,
                TiePick::Blue => me == 1,
                TiePick::Both => true,
            };
            if applies {
                let mirrored = crate::ties::mirrored_is_better(state, me);
                for params in self.sets.iter_mut() {
                    if me == 1 {
                        params.symmetric = mirrored;
                    } else {
                        params.mirror_red = mirrored;
                    }
                }
            }
        }
        let ctx = Context {
            sets: &self.sets,
            model: self.model,
            rest: Step {
                weights: 0,
                buy: Buy::Payback,
            },
            deadline,
            settings: Settings::DEFAULT,
        };
        // Read through the switch, so that the bundler can drop the branch.
        if assign::JOINT_ASSIGNMENT {
            if let Planner::Assign(settings) = self.planner {
                self.plans += 1;
                self.played += 1;
                return assign::turn(state, &settings);
            }
        }
        let me = state.to_act();
        let on_track = self.expected.get(self.played) == Some(&side_key(state, me));
        let every_turn = matches!(
            self.planner,
            Planner::Solo { replan_from, .. } if replan_from > 0 && state.game_turn() >= replan_from
        );
        if !on_track || every_turn {
            let first = self.plans == 0;
            self.plan = match self.planner {
                Planner::Beam { width, replan } => {
                    plan::beam(state, &ctx, if first { width } else { replan })
                }
                Planner::Choose => {
                    let sets = &self.sets;
                    let weights = choose(state, sets, &self.model, ctx.settings, deadline);
                    let step = Step {
                        weights: weights as u8,
                        buy: Buy::Payback,
                    };
                    vec![step; CAP as usize]
                }
                Planner::Solo {
                    turns,
                    width,
                    objective,
                    ..
                } => {
                    let objective = &objective;
                    let rest = solo::REST;
                    let mut steps =
                        solo::plan(state, &self.sets, rest, turns, width, deadline, objective);
                    // The plan was rated with `rest` after its steps.
                    steps.resize(turns, rest);
                    steps
                }
                Planner::Assign(_) => Vec::new(),
            };
            self.expected = match self.planner {
                Planner::Solo { .. } => solo_keys(state, &self.sets, &self.plan),
                _ => plan::predicted_keys(state, &self.plan, &ctx),
            };
            self.played = 0;
            self.plans += 1;
        }
        let step = self.plan.get(self.played).copied().unwrap_or(ctx.rest);
        self.played += 1;
        ctx.commands(state, step)
    }
}

/// Our side's key at the start of each turn of the solo `plan` from
/// `state`, the opponent passing.
fn solo_keys(state: &State, sets: &[Params], plan: &[Step]) -> Vec<u64> {
    let me = state.to_act();
    let mut keys = Vec::with_capacity(plan.len());
    let mut sim = state.clone();
    for &step in plan {
        if sim.outcome().is_some() {
            break;
        }
        keys.push(side_key(&sim, me));
        sim = solo::advance(&sim, &solo::commands(&sim, sets, step));
    }
    keys
}

#[cfg(test)]
mod tests;
