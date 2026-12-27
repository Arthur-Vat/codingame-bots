//! Scratch (analysis build only): what a turn's search would gain if it were
//! offered a cut with a tower beside it, or a unit's move and then a cut.

use std::cell::Cell;
use std::collections::HashSet;

use ice_and_fire_engine::state::BUILD_COST;
use ice_and_fire_engine::{Bits, Command, State, SIZE};

use super::judge::fresh;
use super::{key, salt, Limit, Plan, Reply, Search};
use crate::actions::xy;
use crate::cuts::cuts;

/// The best of each kind, before going on, that a beam goes on from.
const KEPT: usize = 2;

thread_local! {
    static BUSY: Cell<bool> = const { Cell::new(false) };
}

fn cell(command: &Command) -> Option<usize> {
    match *command {
        Command::Train { x, y, .. } => Some(usize::from(y) * SIZE + usize::from(x)),
        _ => None,
    }
}

/// The best fresh score of the plans that begin with one of `starts`, the best
/// two of which, against `memory`, a beam goes on from; and the tries spent.
fn best(
    search: &mut Search,
    root: &State,
    memory: &[Reply],
    starts: &[Vec<Command>],
) -> (Option<i64>, u64) {
    let before = search.evals;
    let mut seen = HashSet::new();
    let mut ranked = Vec::new();
    for commands in starts {
        let mut end = root.clone();
        if !seen.insert(key(commands)) || !commands.iter().all(|&c| end.apply(c)) {
            continue;
        }
        let score = search.score(&end, memory, i64::MIN, None);
        ranked.push((score, commands, end));
    }
    ranked.sort_by_key(|&(score, _, _)| std::cmp::Reverse(score));
    let mut top = None;
    let mut tries = 0;
    for (_, commands, end) in ranked.into_iter().take(KEPT) {
        let plan = search.beam(&end, commands.clone(), Some(0), memory);
        tries = search.evals - before;
        top = top.max(Some(fresh(search, &plan.end, memory)));
    }
    (top, tries)
}

pub(super) fn observe(
    search: &Search,
    root: &State,
    memory: &[Reply],
    chosen: Option<&Plan>,
    play: bool,
) {
    let on = std::env::var("CG_GROUPS").is_ok();
    let Some(chosen) = chosen.filter(|_| play && on && !BUSY.with(Cell::get)) else {
        return;
    };
    BUSY.with(|busy| busy.set(true));
    let me = root.to_act();
    let mut mine = Search::new(
        me,
        false,
        Limit {
            soft: None,
            hard: None,
            max_evals: u64::MAX,
        },
    );
    mine.prey.clone_from(&search.prey);
    mine.hints.clone_from(&search.hints);
    mine.salt = salt();

    let found = cuts(root, 7, 14);
    let alone: Vec<Vec<Command>> = found.iter().map(|cut| cut.commands.clone()).collect();
    // Beside the path: our free cells from before the cut.
    let (mut towers, mut beside, mut paid) = (Vec::new(), 0, 0);
    for commands in &alone {
        let mut end = root.clone();
        if !commands.iter().all(|&c| end.apply(c)) {
            continue;
        }
        let mut path = Bits::EMPTY;
        commands.iter().filter_map(cell).for_each(|c| path.set(c));
        let free = (root.owned(me) & end.active(me) & end.empty_cells() & path.neighbours())
            .and_not(root.map().spots);
        beside += u32::from(!free.is_empty());
        if end.gold(me) < BUILD_COST || free.is_empty() {
            continue;
        }
        paid += 1;
        for c in free.iter() {
            let (x, y) = xy(c);
            let mut group = commands.clone();
            group.push(Command::BuildTower { x, y });
            towers.push(group);
        }
    }
    let mut moves = Vec::new();
    for from in root.movable_units().iter() {
        let Some((id, _)) = root.unit_at(from) else {
            continue;
        };
        for to in Bits::cell(from).neighbours().and_not(root.owned(me)).iter() {
            let (x, y) = xy(to);
            let step = Command::Move { id, x, y };
            let mut after = root.clone();
            if !after.apply(step) || after.outcome().is_some() {
                continue;
            }
            for cut in cuts(&after, 7, 3) {
                let mut group = vec![step];
                group.extend(cut.commands);
                moves.push(group);
            }
        }
    }
    let now = fresh(&mine, &chosen.end, memory);
    let known = mine.rate(&chosen.end, memory, i64::MIN, None);
    let holds = |tower: bool| {
        let mut end = root.clone();
        let mut path = Bits::EMPTY;
        let mut hit = false;
        for c in &chosen.commands {
            if !end.apply(*c) {
                continue;
            }
            if let Some(at) = cell(c).filter(|&at| root.owned(1 - me).test(at)) {
                path.set(at);
            }
        }
        for c in &chosen.commands {
            if let Command::BuildTower { x, y } = *c {
                hit |= path
                    .neighbours()
                    .test(usize::from(y) * SIZE + usize::from(x));
            }
        }
        if tower {
            hit
        } else {
            !path.is_empty()
        }
    };
    let (a, ta) = best(&mut mine, root, memory, &alone);
    let (t, tt) = best(&mut mine, root, memory, &towers);
    let (m, tm) = best(&mut mine, root, memory, &moves);
    // As many beams from starts of today's kinds: a single action, and the
    // plan played without one of its commands.
    let mut actions = Vec::new();
    crate::actions::generate(root, &mut actions, (7, 0));
    let singles: Vec<Vec<Command>> = actions.iter().map(|a| a.commands().to_vec()).collect();
    let mends: Vec<Vec<Command>> = (0..chosen.commands.len())
        .map(|gone| {
            let mut end = root.clone();
            let mut kept = Vec::new();
            for (at, &command) in chosen.commands.iter().enumerate() {
                if at != gone && end.apply(command) {
                    kept.push(command);
                }
            }
            kept
        })
        .collect();
    let (o, to) = best(&mut mine, root, memory, &singles);
    let (e, te) = best(&mut mine, root, memory, &mends);
    let s = |v: Option<i64>| v.map_or("-".to_string(), |v| v.to_string());
    println!(
        "G {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
        root.game_turn(),
        search.evals,
        alone.len(),
        beside,
        paid,
        u8::from(holds(false)),
        u8::from(holds(true)),
        known,
        now,
        s(a),
        s(t),
        s(m),
        ta,
        tt,
        tm,
        memory.len(),
        s(o),
        s(e),
        to,
        te,
    );
    BUSY.with(|busy| busy.set(false));
}
