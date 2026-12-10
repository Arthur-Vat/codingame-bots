//! The plan text format and the line writers of the output files.

use ice_and_fire_engine::{answer_line, Command};

use super::goals::Best;
use super::search::Plan;

/// The columns of `--plans`, tab-separated: the start, the horizon, the goal
/// and its margin, the value found, the plan's cells, whether no plan does
/// better, and the plan: each turn's answer as CodinGame reads it, the turns
/// separated by ` | `.
pub const PLANS_HEADER: &str = "seed\tseat\tturns\tgoal\tmargin\tvalue\tcells\tproven\tplan";

pub fn plan_text(plan: &[Vec<Command>]) -> String {
    plan.iter()
        .map(|commands| answer_line(commands))
        .collect::<Vec<_>>()
        .join(" | ")
}

/// One command as CodinGame writes it (`MOVE 3 4 5`, `TRAIN 1 2 3`, `BUILD
/// MINE 1 2`, `BUILD TOWER 1 2`, `WAIT`).
pub fn parse_command(text: &str) -> Option<Command> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let n = |i: usize| words.get(i).and_then(|w| w.parse::<u32>().ok());
    let b = |i: usize| words.get(i).and_then(|w| w.parse::<u8>().ok());
    match words.as_slice() {
        ["MOVE", _, _, _] => Some(Command::Move {
            id: n(1)?,
            x: b(2)?,
            y: b(3)?,
        }),
        ["TRAIN", _, _, _] => Some(Command::Train {
            level: b(1)?,
            x: b(2)?,
            y: b(3)?,
        }),
        ["BUILD", "MINE", _, _] => Some(Command::BuildMine { x: b(2)?, y: b(3)? }),
        ["BUILD", "TOWER", _, _] => Some(Command::BuildTower { x: b(2)?, y: b(3)? }),
        ["WAIT"] => Some(Command::Wait),
        _ => None,
    }
}

/// A plan written by [`plan_text`].
pub fn parse_plan(text: &str) -> Option<Plan> {
    if text.trim().is_empty() {
        return Some(Vec::new());
    }
    text.split(" | ")
        .map(|turn| {
            turn.split(';')
                .map(parse_command)
                .filter(|c| *c != Some(Command::Wait))
                .collect::<Option<Vec<Command>>>()
        })
        .collect()
}

pub fn plans_line(seed: u64, seat: usize, turns: u32, b: &Best) -> String {
    format!(
        "{seed}\t{seat}\t{turns}\t{}\t{}\t{}\t{}\t{}\t{}\n",
        b.goal.name(),
        b.margin,
        b.value,
        b.cells,
        b.proven,
        plan_text(&b.plan)
    )
}
