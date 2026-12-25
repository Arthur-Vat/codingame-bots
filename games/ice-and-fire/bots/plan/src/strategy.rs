//! What a side may fight for in the middle game: objectives with their
//! values, the race to them, and the roles of our units kept between turns
//! (`research/codingame/2026-11-20-frontline-plan.md`, steps 2 and 3).
//! Analysis only ([`crate::analysis::frontline`]): the strategic turn that
//! used them in the search (E077) never gained, and was removed at E222.

pub mod objectives;
pub mod race;
pub mod roles;
#[cfg(test)]
mod tests;
