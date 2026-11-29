//! A static evaluation of a state.
//!
//! The weights are placeholders, to be tuned by later experiments (with the
//! SPRT, one change at a time); they are not fitted to anything yet.

use ice_and_fire_engine::{Bits, Outcome, State, HQ};

use crate::chain::{cost_to, cost_to_moving_within, cost_to_within, reach_and_cost, UNREACHABLE};

/// Score of a won or lost game.
pub const WIN: i64 = 1_000_000;

/// The lowest pressure term of one side.
const MAX_PRESSURE: i64 = 200;

/// What a side has, in five parts: gold, 3 × income, 4 × active cells, units
/// on active cells (by training cost) and 10 × its active towers. Their sum
/// is what the evaluation counts for the side; the plan bot weighs the parts
/// one by one (E116).
pub fn side_parts(state: &State, seat: usize) -> [i64; 5] {
    let active = state.active(seat);
    let units = unit_cost(state, state.units(seat) & active);
    [
        state.gold(seat),
        3 * state.income(seat),
        4 * i64::from(active.count()),
        units,
        10 * i64::from((state.towers() & active).count()),
    ]
}

/// The training cost of the units on `cells`: 10 a level.
pub fn unit_cost(state: &State, cells: Bits) -> i64 {
    (1..=3u8)
        .map(|level| {
            10 * i64::from(level) * i64::from((cells & state.units_of_level(level)).count())
        })
        .sum()
}

/// What a side has: the sum of [`side_parts`].
fn side(state: &State, seat: usize) -> i64 {
    side_parts(state, seat).iter().sum()
}

/// What `seat`'s gold and income leave once it has paid for its cheapest
/// chain of trainings to the enemy HQ: negative when it cannot pay,
/// `i64::MIN` when no chain reaches the HQ.
pub fn margin(state: &State, seat: usize) -> i64 {
    from_cost(state, seat, cost_to(state, seat, false, HQ[1 - seat]))
}

/// [`margin`] where the units of `seat` on the cells `movers` step first
/// ([`crate::chain::cost_to_moving`]), except that a margin below
/// `-MAX_PRESSURE` is `i64::MIN`, as when no chain reaches the HQ: the chain
/// is searched only up to the cost that gives `-MAX_PRESSURE` (E124).
/// [`pressure`] and a margin's every other use in the plan bot (its
/// standing threat counts only a margin of 0 or more) are the same for both.
pub fn margin_moving(state: &State, seat: usize, movers: Bits) -> i64 {
    let limit = state.gold(seat) + state.income(seat) + MAX_PRESSURE;
    from_cost(
        state,
        seat,
        cost_to_moving_within(state, seat, movers, HQ[1 - seat], limit),
    )
}

/// [`margin_moving`]`(state, seat, movers)` and the cells, other than its
/// active cells, that `seat` can take for its gold and income
/// ([`crate::chain::reach_within_moving`] with that budget and `movers`),
/// from one search (E124).
pub fn margin_and_reach(state: &State, seat: usize, movers: Bits) -> (i64, Bits) {
    let budget = state.gold(seat) + state.income(seat);
    let (reach, cost) = reach_and_cost(
        state,
        seat,
        movers,
        budget,
        HQ[1 - seat],
        budget + MAX_PRESSURE,
    );
    (from_cost(state, seat, cost), reach)
}

/// The margin of `seat` whose chain to the enemy HQ costs `cost`.
fn from_cost(state: &State, seat: usize, cost: i64) -> i64 {
    if cost == UNREACHABLE {
        return i64::MIN;
    }
    state.gold(seat) + state.income(seat) - cost
}

/// The pressure term of a side whose [`margin`] is `margin`: 0 when it pays
/// for the chain to the enemy HQ, else minus the shortfall, at least
/// `-MAX_PRESSURE`.
pub fn pressure(margin: i64) -> i64 {
    margin.clamp(-MAX_PRESSURE, 0)
}

/// A static score of `state` for `seat`, higher is better for it.
///
/// A finished game is [`WIN`], `-WIN` or 0. Else the score is the difference
/// of what each side has (gold, 3 × income, 4 × active cells, the cost of its
/// units on active cells, 10 × its active towers), minus `WIN / 2` when the
/// seat is to act and the opponent, after its start of turn, could pay for a
/// chain of trainings (or a step of a unit) that takes the seat's HQ, plus
/// the difference of the sides' pressure (how far each is from affording the
/// chain to the other's HQ, at most 200). Without the threat term the score
/// of one seat is the other's negated.
pub fn evaluate(state: &State, seat: usize) -> i64 {
    evaluate_with_margins(state, seat).0
}

/// [`evaluate`], and the [`margin`] of `seat` and of the other seat, as the
/// pressure term found them (both 0 for a finished game): a margin below
/// `-MAX_PRESSURE` is `i64::MIN`, as [`margin_moving`] gives it.
pub fn evaluate_with_margins(state: &State, seat: usize) -> (i64, [i64; 2]) {
    evaluate_with_movers(state, seat, [Bits::EMPTY; 2])
}

/// [`evaluate_with_margins`] where the margins count the moves of the units
/// on `movers[0]` (of `seat`) and `movers[1]` (of the other seat), as
/// [`margin_moving`] does.
pub fn evaluate_with_movers(state: &State, seat: usize, movers: [Bits; 2]) -> (i64, [i64; 2]) {
    let other = 1 - seat;
    evaluate_with(state, seat, || {
        [
            margin_moving(state, seat, movers[0]),
            margin_moving(state, other, movers[1]),
        ]
    })
}

/// [`evaluate_with_movers`] whose margins, of `seat` then of the other seat,
/// `margins` gives; it is called only when the game is not over (E124).
pub fn evaluate_with(
    state: &State,
    seat: usize,
    margins: impl FnOnce() -> [i64; 2],
) -> (i64, [i64; 2]) {
    let other = 1 - seat;
    match state.outcome() {
        Some(Outcome::Win(winner)) => return (if winner == seat { WIN } else { -WIN }, [0, 0]),
        Some(Outcome::Draw) => return (0, [0, 0]),
        None => {}
    }
    let mut score = side(state, seat) - side(state, other);
    if seat == state.to_act() {
        let mut next = state.clone();
        next.end_turn();
        // E124: only whether the chain fits the gold matters, so its search
        // stops at that cost.
        if next.outcome().is_none()
            && cost_to_within(&next, other, true, HQ[seat], next.gold(other)) != UNREACHABLE
        {
            score -= WIN / 2;
        }
    }
    let margins = margins();
    (score + pressure(margins[0]) - pressure(margins[1]), margins)
}

#[cfg(test)]
mod tests;
