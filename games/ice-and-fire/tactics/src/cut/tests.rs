use ice_and_fire_engine::{League, Outcome, State, CELLS, SIZE};

use super::*;
use crate::eval::unit_cost;
use crate::test_util::{heavy, random_positions, ready_to_win, unit_value, won_state, Position};

fn train(level: u8, x: u8, y: u8) -> Command {
    Command::Train { level, x, y }
}

/// Red holds (0, 0) and (1, 0). Blue's territory is a snake from its HQ along
/// the bottom row and up column 2 to (2, 0), next to red, and from there a
/// dead end east: a mine at (3, 0), a level 1 unit at (4, 0) and a level 2
/// unit at (5, 0). The cell (2, 0) is the only one joining the dead end to
/// blue's HQ: taking it cuts off four cells, two units and a mine.
fn dead_end() -> State {
    let column = "##X#########";
    Position {
        rows: [
            "OOXXXX######",
            column,
            column,
            column,
            column,
            column,
            column,
            column,
            column,
            column,
            column,
            "##XXXXXXXXXX",
        ],
        gold: [50, 20],
        buildings: &[(1, 1, 3, 0)],
        units: &[(1, 1, 1, 4, 0), (1, 2, 2, 5, 0)],
    }
    .state()
}

/// A cut that joins our inactive land again counts the income of a mine there:
/// 4, and 1 for each cell.
#[test]
fn a_cut_that_joins_our_mine_again_earns_its_income() {
    let column = "#X##########";
    let state = Position {
        rows: [
            "OXo#########",
            column,
            column,
            column,
            column,
            column,
            column,
            column,
            column,
            column,
            column,
            "#XXXXXXXXXXX",
        ],
        gold: [10, 0],
        buildings: &[(0, 1, 2, 0)],
        units: &[],
    }
    .state();
    let found = cuts(&state, 1, 10, 9);
    assert_eq!(found, [measure(&state, &[train(1, 1, 0)])]);
    // Our cells (1, 0) and (2, 0), the mine's, less the upkeep of the unit.
    assert_eq!((found[0].income, found[0].cells, found[0].score), (5, 1, 3));
}

fn apply_all(state: &State, commands: &[Command]) -> State {
    let mut after = state.clone();
    for (index, &command) in commands.iter().enumerate() {
        assert!(after.apply(command), "command {index} {command:?} refused");
    }
    after
}

/// The fields of a cut, measured again from the states.
fn measure(before: &State, commands: &[Command]) -> Cut {
    let me = before.to_act();
    let opp = 1 - me;
    let after = apply_all(before, commands);
    let buildings =
        |state: &State| i64::from(((state.mines() | state.towers()) & state.active(opp)).count());
    let cost: i64 = commands
        .iter()
        .map(|command| match command {
            Command::Train { level, .. } => 10 * i64::from(*level),
            other => panic!("not a training: {other:?}"),
        })
        .sum();
    let cells = i64::from(before.active(opp).count()) - i64::from(after.active(opp).count());
    let units = unit_value(before, opp) - unit_value(&after, opp);
    let buildings = buildings(before) - buildings(&after);
    let income = after.income(me) - before.income(me);
    let score = if after.outcome() == Some(Outcome::Win(me)) {
        i64::MAX / 2
    } else {
        3 * cells + units + 10 * buildings + 2 * income - cost
    };
    Cut {
        commands: commands.to_vec(),
        cost,
        cells,
        units,
        buildings,
        income,
        score,
    }
}

#[test]
fn the_cut_that_disconnects_a_region_with_units_comes_first() {
    let state = dead_end();
    let found = cuts(&state, 4, 50, 8);
    assert!(!found.is_empty());
    assert_eq!(
        found[0],
        Cut {
            commands: vec![train(1, 2, 0)],
            cost: 10,
            cells: 4,
            units: 30,
            buildings: 1,
            income: 0,
            score: 3 * 4 + 30 + 10 - 10,
        }
    );
    // The scores are in decreasing order, and the fields are what the
    // commands do.
    for pair in found.windows(2) {
        assert!(pair[0].score >= pair[1].score);
    }
    for cut in &found {
        assert_eq!(*cut, measure(&state, &cut.commands));
    }
}

#[test]
fn the_budget_the_limit_and_the_length_bound_the_cuts() {
    let state = dead_end();
    assert!(cuts(&state, 4, 9, 8).is_empty(), "no gold for a training");
    assert!(cuts(&state, 4, 0, 8).is_empty());
    assert!(cuts(&state, 4, -10, 8).is_empty());
    assert!(cuts(&state, 0, 50, 8).is_empty());
    assert!(cuts(&state, 4, 50, 0).is_empty());
    assert_eq!(cuts(&state, 4, 50, 1).len(), 1);
    let one = cuts(&state, 1, 50, 8);
    assert!(one.iter().all(|cut| cut.commands.len() == 1));
    assert_eq!(one.len(), 1, "only (2, 0) is next to red's territory");
    let long = cuts(&state, 4, 50, 100);
    assert!(long.iter().any(|cut| cut.commands.len() > 1));
    assert!(long.iter().all(|cut| cut.cost <= 50));
    let cheap = cuts(&state, 4, 20, 100);
    assert!(cheap.iter().all(|cut| cut.cost <= 20));
}

#[test]
fn the_same_set_of_cells_is_kept_once() {
    let state = dead_end();
    let found = cuts(&state, 4, 50, 1000);
    let mut sets: Vec<Vec<usize>> = found
        .iter()
        .map(|cut| {
            let mut cells: Vec<usize> = cut
                .commands
                .iter()
                .map(|command| match *command {
                    Command::Train { x, y, .. } => usize::from(y) * SIZE + usize::from(x),
                    other => panic!("not a training: {other:?}"),
                })
                .collect();
            cells.sort_unstable();
            cells
        })
        .collect();
    let all = sets.len();
    sets.sort();
    sets.dedup();
    assert_eq!(sets.len(), all);
}

#[test]
fn taking_the_hq_scores_highest() {
    let state = ready_to_win();
    let found = cuts(&state, 2, 25, 8);
    assert_eq!(found[0].score, i64::MAX / 2);
    assert_eq!(found[0].commands, vec![train(1, 11, 10), train(1, 11, 11)]);
    assert_eq!(found[0].cost, 20);
    assert_eq!(found[0].cells, 1);
    // Taking the cell next to the HQ alone removes nothing.
    assert_eq!(found.len(), 1);
}

#[test]
fn a_finished_game_has_no_cuts() {
    assert!(cuts(&won_state(), 4, 100, 8).is_empty());
}

#[test]
fn nothing_to_cut_gives_nothing() {
    let state = State::new(&[false; CELLS], &[], League::Bronze);
    assert!(cuts(&state, 4, 20, 8).is_empty());
}

#[test]
fn the_search_stops_at_the_node_limit() {
    // Red holds the top half, blue the bottom half, and red has gold for
    // anything: the search tree is far larger than the limit, so the search
    // must stop at it, return, and give deterministic cuts that apply.
    let state = heavy(100_000);
    let (found, nodes, _) = search(&state, 10, 100_000, 8);
    assert_eq!(nodes, MAX_NODES, "the limit ends the search");
    assert_eq!(found.len(), 8);
    for cut in &found {
        apply_all(&state, &cut.commands);
    }
    assert_eq!(found, cuts(&state, 10, 100_000, 8));
    // A short search does not reach the limit.
    let (short, nodes, _) = search(&state, 2, 100_000, 8);
    assert!(nodes < MAX_NODES, "{nodes}");
    assert_eq!(short.len(), 8);
}

#[test]
fn a_duplicate_set_keeps_the_cheaper_chain() {
    // Two orders of the same cells are one cut: the heavy position has many
    // of them, and none repeats.
    let state = heavy(100_000);
    let found = cuts(&state, 4, 100_000, 100_000);
    let mut sets: Vec<Vec<(u8, u8)>> = found
        .iter()
        .map(|cut| {
            let mut cells: Vec<(u8, u8)> = cut
                .commands
                .iter()
                .map(|command| match *command {
                    Command::Train { x, y, .. } => (x, y),
                    other => panic!("not a training: {other:?}"),
                })
                .collect();
            cells.sort_unstable();
            cells
        })
        .collect();
    let all = sets.len();
    sets.sort();
    sets.dedup();
    assert_eq!(sets.len(), all);
}

const SEEDS: u64 = if cfg!(debug_assertions) { 60 } else { 200 };

const PLIES: [u32; 5] = [0, 4, 10, 20, 40];

const LEAGUES: [League; 4] = [League::Wood3, League::Wood2, League::Wood1, League::Bronze];

#[test]
fn every_cut_of_a_random_position_applies_and_matches_its_measure() {
    let mut total = 0;
    for seed in 0..SEEDS {
        let league = LEAGUES[(seed % 4) as usize];
        for state in random_positions(seed, league, &PLIES) {
            let gold = state.gold(state.to_act());
            let found = cuts(&state, 3, gold, 8);
            assert_eq!(
                found,
                cuts(&state, 3, gold, 8),
                "seed {seed}: deterministic"
            );
            assert!(found.len() <= 8);
            for pair in found.windows(2) {
                assert!(pair[0].score >= pair[1].score, "seed {seed}");
                if pair[0].score == pair[1].score {
                    assert!(pair[0].cost <= pair[1].cost, "seed {seed}");
                }
            }
            for cut in &found {
                total += 1;
                assert!(cut.cost <= gold, "seed {seed}");
                assert!(!cut.commands.is_empty() && cut.commands.len() <= 3);
                assert!(cut.cells > 0 || cut.units > 0, "seed {seed}");
                assert_eq!(*cut, measure(&state, &cut.commands), "seed {seed}");
            }
        }
    }
    assert!(total > 100, "{total} cuts");
}

#[test]
fn the_cuts_of_late_positions_apply() {
    for seed in 0..20 {
        for state in random_positions(seed, League::Bronze, &[60, 80, 99]) {
            let gold = state.gold(state.to_act());
            for cut in &cuts(&state, 4, gold, 8) {
                apply_all(&state, &cut.commands);
            }
        }
    }
}

/// Where a chain may go on after the training on `cell`, which made `next` of
/// `before`: next to it, and next to the land cut off that it brought back.
fn goes_on(before: &State, next: &State, cell: usize) -> Bits {
    let me = before.to_act();
    let back = next
        .active(me)
        .and_not(before.active(me) | Bits::cell(cell));
    Bits::around(cell) | back.neighbours()
}

/// The cuts the plain way, for [`cuts`] to be compared with: every chain,
/// depth first, then one cut a set of cells (the cheapest, at the place of
/// the first), sorted by score and cost.
fn plain_cuts(state: &State, max_len: usize, budget: i64, limit: usize) -> Vec<Cut> {
    fn extend(
        root: &State,
        max_len: usize,
        budget: i64,
        path: &mut Vec<Command>,
        cells: &mut Vec<usize>,
        (cost, next_to): (i64, Bits),
        found: &mut Vec<(Vec<usize>, Cut)>,
    ) {
        let me = root.to_act();
        let opp = 1 - me;
        let now = apply_all(root, path);
        let zone = root.owned(opp) | root.owned(opp).neighbours();
        let options = next_to & zone;
        for cell in options.and_not(now.owned(me)).iter() {
            let max = now.league().max_level();
            let Some(level) = (1..=max).find(|&level| now.enterable(me, level).test(cell)) else {
                continue;
            };
            let price = 10 * i64::from(level);
            if cost + price > budget {
                continue;
            }
            let command = train(level, (cell % SIZE) as u8, (cell / SIZE) as u8);
            let mut next = now.clone();
            if !next.apply(command) {
                continue;
            }
            path.push(command);
            cells.push(cell);
            let cut = measure(root, path);
            if cut.cells > 0 || cut.units > 0 {
                let mut set = cells.clone();
                set.sort_unstable();
                match found.iter_mut().find(|(other, _)| *other == set) {
                    Some(kept) if cut.cost < kept.1.cost => kept.1 = cut,
                    Some(_) => {}
                    None => found.push((set, cut)),
                }
            }
            if path.len() < max_len && next.outcome().is_none() {
                let on = (cost + price, goes_on(&now, &next, cell));
                extend(root, max_len, budget, path, cells, on, found);
            }
            path.pop();
            cells.pop();
        }
    }
    let mut found = Vec::new();
    if state.outcome().is_none() && max_len > 0 {
        extend(
            state,
            max_len,
            budget,
            &mut Vec::new(),
            &mut Vec::new(),
            (0, state.near_active(state.to_act())),
            &mut found,
        );
    }
    let mut found: Vec<Cut> = found.into_iter().map(|(_, cut)| cut).collect();
    found.sort_by(|a, b| b.score.cmp(&a.score).then(a.cost.cmp(&b.cost)));
    found.truncate(limit);
    found
}

#[test]
fn the_cuts_are_those_of_the_plain_search() {
    let mut total = 0;
    for seed in 0..SEEDS {
        let league = LEAGUES[(seed % 4) as usize];
        for state in random_positions(seed, league, &PLIES) {
            let gold = state.gold(state.to_act()).min(60);
            let found = cuts(&state, 3, gold, 8);
            assert_eq!(found, plain_cuts(&state, 3, gold, 8), "seed {seed}");
            total += found.len();
        }
    }
    assert!(total > 100, "{total} cuts");
}

#[test]
fn the_cuts_are_those_of_the_rules_on_whole_states() {
    let mut found = 0;
    for (seed, league) in (0..60).zip(
        [League::Bronze, League::Wood1, League::Wood2, League::Wood3]
            .into_iter()
            .cycle(),
    ) {
        for state in random_positions(seed, league, &[6, 13, 20, 27, 34, 41]) {
            for max_len in [1, 3, 5] {
                // More than the gold held, too: such trainings are refused.
                for budget in [state.gold(state.to_act()), 35, 60] {
                    let (cuts, nodes, golds) = search(&state, max_len, budget, usize::MAX);
                    let (wanted, simulated) = plain(&state, max_len, budget);
                    assert_eq!(cuts, wanted, "seed {seed}, length {max_len}, {budget} gold");
                    assert_eq!(nodes, simulated);
                    // The same cuts from the least to the most gold said.
                    for gold in [golds[0].max(0), (golds[1] - 1).min(200)] {
                        assert_eq!(search(&state, max_len, gold, usize::MAX).0, cuts);
                    }
                    found += cuts.len();
                }
            }
        }
    }
    assert!(found > 1000, "{found} cuts only");
}

/// What a side holds that a cut can take from it.
#[derive(Clone, Copy)]
struct Holdings {
    cells: i64,
    units: i64,
    buildings: i64,
}

/// The active cells of `seat`, the training cost of its units on them, and its
/// mines and towers on them.
fn holdings(state: &State, seat: usize) -> Holdings {
    let active = state.active(seat);
    let units = state.units(seat) & active;
    let value = unit_cost(state, units);
    Holdings {
        cells: i64::from(active.count()),
        units: value,
        buildings: i64::from(((state.mines() | state.towers()) & active).count()),
    }
}

/// A cut that [`Plain`] found.
#[derive(Clone, Copy)]
struct PlainFound {
    start: usize,
    len: usize,
    cost: i64,
    cells: i64,
    units: i64,
    buildings: i64,
    income: i64,
    score: i64,
}

/// [`cuts`] as it was before E223: each training is carried out by the rules
/// on a copy of the state, and what it takes counted again.
struct Plain {
    me: usize,
    /// The opponent's cells and the cells next to them, on the original state.
    zone: Bits,
    before: Holdings,
    income: i64,
    max_len: usize,
    budget: i64,
    nodes: usize,
    path: Vec<Command>,
    /// The cuts found, in the order found.
    found: Vec<PlainFound>,
    /// The commands of the cuts found, one chain after another.
    chains: Vec<Command>,
    index: HashMap<Key, usize>,
}

/// The words of a set of cells, to key a map by.
type Key = [u64; 3];

/// `key` with `cell` added.
fn with_cell(mut key: Key, cell: usize) -> Key {
    key[cell / 64] |= 1 << (cell % 64);
    key
}

impl Plain {
    /// Extends the chain `self.path` (the cells of `taken` in all, `cost` gold) on
    /// `scratch` by a cell of `next_to`. False when the node limit ends the search.
    fn descend(&mut self, scratch: &State, next_to: Bits, taken: Key, cost: i64) -> bool {
        let me = self.me;
        let options = next_to & self.zone;
        let options = options.and_not(scratch.owned(me));
        let enter = scratch.trainable_by_level(me);
        for cell in options.iter() {
            let Some(index) = enter.iter().position(|bits| bits.test(cell)) else {
                continue;
            };
            let level = index as u8 + 1;
            let price = 10 * i64::from(level);
            if cost + price > self.budget {
                continue;
            }
            if self.nodes >= MAX_NODES {
                return false;
            }
            self.nodes += 1;
            let mut next = scratch.clone();
            let command = Command::Train {
                level,
                x: (cell % SIZE) as u8,
                y: (cell / SIZE) as u8,
            };
            if !next.apply(command) {
                continue;
            }
            self.path.push(command);
            let set = with_cell(taken, cell);
            self.record(&next, set, cost + price);
            let deeper = self.path.len() < self.max_len && next.outcome().is_none();
            let go_on =
                !deeper || self.descend(&next, goes_on(scratch, &next, cell), set, cost + price);
            self.path.pop();
            if !go_on {
                return false;
            }
        }
        true
    }

    /// Keeps the chain `self.path` as a cut if `after`, the state it leads
    /// to, shows a gain.
    fn record(&mut self, after: &State, set: Key, cost: i64) {
        let opp = 1 - self.me;
        let now = holdings(after, opp);
        let cells = self.before.cells - now.cells;
        let units = self.before.units - now.units;
        if cells <= 0 && units <= 0 {
            return;
        }
        let buildings = self.before.buildings - now.buildings;
        let income = after.income(self.me) - self.income;
        let won = after.outcome() == Some(Outcome::Win(self.me));
        let score = if won {
            i64::MAX / 2
        } else {
            3 * cells + units + 10 * buildings + 2 * income - cost
        };
        // One look-up for both cases: the index this set holds, or the one
        // it gets.
        let next = self.found.len();
        let at = *self.index.entry(set).or_insert(next);
        if at < next && cost >= self.found[at].cost {
            return;
        }
        let cut = PlainFound {
            start: self.chains.len(),
            len: self.path.len(),
            cost,
            cells,
            units,
            buildings,
            income,
            score,
        };
        self.chains.extend_from_slice(&self.path);
        if at < next {
            self.found[at] = cut;
        } else {
            self.found.push(cut);
        }
    }
}

/// The cuts of [`Plain`], best first, all of them, and the trainings simulated.
fn plain(state: &State, max_len: usize, budget: i64) -> (Vec<Cut>, usize) {
    let me = state.to_act();
    let opp = 1 - me;
    let mut run = Plain {
        me,
        zone: state.owned(opp) | state.owned(opp).neighbours(),
        before: holdings(state, opp),
        income: state.income(me),
        max_len,
        budget,
        nodes: 0,
        path: Vec::new(),
        found: Vec::new(),
        chains: Vec::new(),
        index: HashMap::default(),
    };
    run.descend(state, state.near_active(me), [0; 3], 0);
    let mut found = run.found;
    found.sort_by(|a, b| b.score.cmp(&a.score).then(a.cost.cmp(&b.cost)));
    let cut = |cut: PlainFound| Cut {
        commands: run.chains[cut.start..cut.start + cut.len].to_vec(),
        cost: cut.cost,
        cells: cut.cells,
        units: cut.units,
        buildings: cut.buildings,
        income: cut.income,
        score: cut.score,
    };
    (found.into_iter().map(cut).collect(), run.nodes)
}
