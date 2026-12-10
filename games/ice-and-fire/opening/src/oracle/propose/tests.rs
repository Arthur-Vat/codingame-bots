//! The proposals on handmade positions and on real starts.

use ice_and_fire_engine::map::MapData;
use ice_and_fire_engine::{Bits, Command, League, State, CELLS, HQ, SIZE};
use ice_and_fire_referee::map::generate;
use ice_and_fire_referee::League as RefereeLeague;

use super::dfs::{play_plan, search, Ctx, Goal, Objective};
use super::measures::{flank_cells, steps};
use super::turns::{turns, Rules};
use super::*;

/// A map to draw on, from `me`'s side: `O` is `me`'s active land, `o` its
/// inactive land, `X` and `x` the enemy's, `#` void.
struct Grid(Vec<Vec<char>>);

impl Grid {
    fn new(seat: usize) -> Grid {
        let mut g = Grid(vec![vec!['.'; SIZE]; SIZE]);
        let (mine, theirs) = (HQ[seat], HQ[1 - seat]);
        g.set(mine % SIZE, mine / SIZE, 'O');
        g.set(theirs % SIZE, theirs / SIZE, 'X');
        g
    }

    fn set(&mut self, x: usize, y: usize, c: char) -> &mut Grid {
        self.0[y][x] = c;
        self
    }

    fn many(&mut self, cells: &[(usize, usize)], c: char) -> &mut Grid {
        for &(x, y) in cells {
            self.set(x, y, c);
        }
        self
    }
}

/// What a position holds besides its map.
#[derive(Default)]
struct Extra {
    gold: i64,
    spots: Vec<(usize, usize)>,
    mines: Vec<(usize, usize)>,
    /// `(id, x, y)` of `me`'s level-1 units.
    units: Vec<(u32, usize, usize)>,
}

/// The state `me` reads at game turn `game_turn`, from the text CodinGame
/// sends.
fn position(g: &Grid, seat: usize, game_turn: u32, extra: &Extra) -> State {
    let mut initial = format!("{}\n", extra.spots.len());
    for (x, y) in &extra.spots {
        initial.push_str(&format!("{x} {y}\n"));
    }
    let mut turn = format!("{}\n0\n0\n0\n", extra.gold);
    for row in &g.0 {
        turn.extend(row.iter());
        turn.push('\n');
    }
    let (mine, theirs) = (HQ[seat], HQ[1 - seat]);
    let mut buildings = vec![
        format!("0 0 {} {}", mine % SIZE, mine / SIZE),
        format!("1 0 {} {}", theirs % SIZE, theirs / SIZE),
    ];
    for (x, y) in &extra.mines {
        buildings.push(format!("0 1 {x} {y}"));
    }
    turn.push_str(&format!("{}\n{}\n", buildings.len(), buildings.join("\n")));
    turn.push_str(&format!("{}\n", extra.units.len()));
    for (id, x, y) in &extra.units {
        turn.push_str(&format!("0 {id} 1 {x} {y}\n"));
    }
    State::read(&initial, &turn, League::Bronze, game_turn).expect("a position")
}

fn cell(x: usize, y: usize) -> usize {
    y * SIZE + x
}

fn mv(id: u32, x: u8, y: u8) -> Command {
    Command::Move { id, x, y }
}

fn train(x: u8, y: u8) -> Command {
    Command::Train { level: 1, x, y }
}

const RED: (u64, usize) = (47_148_945_361_482_990, 0);
const BLUE: (u64, usize) = (207_437_258_839_337_540, 1);

fn start(seed: u64, seat: usize) -> State {
    let map = generate(seed, RefereeLeague::Bronze);
    let mut state = State::new(&map.void, &map.mine_spots, League::Bronze);
    if seat == 1 {
        state.play_turn(&[]);
    }
    state
}

fn cells_goal() -> Goal {
    Goal {
        objective: Objective::Cells,
        centre_cap: u32::MAX,
        theirs: Bits::EMPTY,
    }
}

/// The rules of B and C.
fn rules<'a>(ctx: &'a Ctx, mines: bool, last: bool) -> Rules<'a> {
    Rules {
        me: ctx.me,
        frozen: ctx.frozen,
        centre: Some(&ctx.centre),
        mines,
        waste: !last,
        stay: true,
    }
}

fn clear_ms(p: &mut Proposals) {
    p.enemy.facts.ms = 0;
    for proposal in &mut p.proposals {
        proposal.first.facts.ms = 0;
        for (_, other) in &mut proposal.others {
            other.facts.ms = 0;
        }
    }
}

#[test]
fn the_centre_set_is_the_cells_nearest_the_middle() {
    let open = generate(RED.0, RefereeLeague::Bronze);
    let mut void = [false; CELLS];
    void[cell(5, 5)] = true;
    void[cell(6, 5)] = true;
    void[cell(5, 6)] = true;
    void[cell(6, 6)] = true;
    let map = MapData::shared(Bits::EMPTY, Bits::EMPTY);
    let four: Vec<usize> = centre_set(&map).iter().collect();
    assert_eq!(four, vec![cell(5, 5), cell(6, 5), cell(5, 6), cell(6, 6)]);
    // With the middle void, the eight cells around it, all as far.
    let mut hole = Bits::EMPTY;
    for (i, &v) in void.iter().enumerate() {
        if v {
            hole.set(i);
        }
    }
    let ring: Vec<usize> = centre_set(&MapData::shared(hole, Bits::EMPTY))
        .iter()
        .collect();
    let mut expected = vec![
        cell(5, 4),
        cell(6, 4),
        cell(4, 5),
        cell(7, 5),
        cell(4, 6),
        cell(7, 6),
        cell(5, 7),
        cell(6, 7),
    ];
    expected.sort_unstable();
    assert_eq!(ring, expected);
    // A generated map's centre set lies on its non-void cells.
    let m = MapData::shared(
        {
            let mut v = Bits::EMPTY;
            for (i, &x) in open.void.iter().enumerate() {
                if x {
                    v.set(i);
                }
            }
            v
        },
        Bits::EMPTY,
    );
    assert!(!centre_set(&m).is_empty());
    assert!((centre_set(&m) & !m.valid).is_empty());
}

#[test]
fn the_centre_steps_count_over_non_void_cells() {
    let mut g = Grid::new(0);
    let state = position(&g, 0, 1, &Extra::default());
    assert_eq!(centre_steps(&state, 0), 10);
    assert_eq!(centre_steps(&state, 1), 10);
    // Land on the centre: 0.
    g.many(&[(0, 1), (0, 2), (5, 5)], 'o');
    let state = position(&g, 0, 1, &Extra::default());
    assert_eq!(centre_steps(&state, 0), 10, "inactive land does not count");
    let mut g = Grid::new(0);
    g.many(
        &[(1, 0), (2, 0), (3, 0), (4, 0), (5, 0), (5, 1), (5, 2)],
        'O',
    );
    g.many(&[(5, 3), (5, 4), (5, 5)], 'O');
    let state = position(&g, 0, 1, &Extra::default());
    assert_eq!(centre_steps(&state, 0), 0);
    // A wall of void forces the way round.
    let mut g = Grid::new(0);
    for x in 1..SIZE {
        g.set(x, 1, '#');
    }
    g.set(0, 1, 'O');
    g.set(0, 2, 'O');
    let state = position(&g, 0, 1, &Extra::default());
    assert_eq!(centre_steps(&state, 0), 3 + 5);
}

#[test]
fn a_pocket_enclosed_by_our_land_is_a_hole() {
    let mut g = Grid::new(0);
    g.many(&[(2, 3), (4, 3), (3, 2), (3, 4)], 'O');
    let state = position(&g, 0, 2, &Extra::default());
    assert_eq!(holes(&state, 0), 1);
    // For the enemy it is not: only we reach it.
    assert_eq!(holes(&state, 1), 0);
    // Two cells, enclosed together.
    let mut g = Grid::new(0);
    g.many(&[(2, 3), (5, 3), (3, 2), (4, 2), (3, 4), (4, 4)], 'O');
    let state = position(&g, 0, 2, &Extra::default());
    assert_eq!(holes(&state, 0), 2);
}

#[test]
fn a_pocket_open_to_neutral_land_outside_is_not_a_hole() {
    let mut g = Grid::new(0);
    // Open on one side to the neutral board, which reaches the enemy.
    g.many(&[(2, 3), (3, 2), (3, 4)], 'O');
    let state = position(&g, 0, 2, &Extra::default());
    assert_eq!(holes(&state, 0), 0);
    // Enclosed by our land and the enemy's: the enemy's cell reaches it.
    let mut g = Grid::new(0);
    g.many(&[(2, 3), (3, 2), (3, 4)], 'O');
    g.set(4, 3, 'X');
    let state = position(&g, 0, 2, &Extra::default());
    assert_eq!(holes(&state, 0), 0);
}

#[test]
fn void_and_the_board_edge_do_not_open_a_hole() {
    let mut g = Grid::new(0);
    // (0,2) is neutral: the edge, (0,1) ours, (1,2) void, (0,3) ours.
    g.many(&[(0, 1), (0, 3)], 'O');
    g.set(1, 2, '#');
    let state = position(&g, 0, 2, &Extra::default());
    assert_eq!(holes(&state, 0), 1);
    // Next to a void cell, with the rest ours.
    let mut g = Grid::new(0);
    g.many(&[(3, 2), (3, 4), (2, 3)], 'O');
    g.set(4, 3, '#');
    let state = position(&g, 0, 2, &Extra::default());
    assert_eq!(holes(&state, 0), 1);
}

#[test]
fn flanks_are_held_by_active_land_and_counted_in_steps() {
    let mut g = Grid::new(0);
    g.many(&[(1, 0), (2, 0)], 'O');
    let state = position(&g, 0, 2, &Extra::default());
    let [low, high] = flank_cells(state.map());
    assert!(low.test(cell(0, 4)) && !low.test(cell(0, 3)));
    assert!(high.test(cell(4, 0)) && !high.test(cell(3, 0)));
    assert_eq!(flanks_held(&state, 0), 0);
    assert_eq!(flank_steps(&state, 0), [Some(4), Some(2)]);
    g.set(3, 0, 'O').set(4, 0, 'O');
    let state = position(&g, 0, 2, &Extra::default());
    assert_eq!(flanks_held(&state, 0), 1);
    assert_eq!(flank_steps(&state, 0), [Some(4), Some(0)]);
    // Inactive land does not hold a flank.
    let mut g = Grid::new(0);
    g.set(1, 0, 'O').set(4, 0, 'o');
    let state = position(&g, 0, 2, &Extra::default());
    assert_eq!(flanks_held(&state, 0), 0);
    // The other side of the map: both flanks.
    let mut g = Grid::new(0);
    g.many(
        &[
            (1, 0),
            (2, 0),
            (3, 0),
            (4, 0),
            (0, 1),
            (0, 2),
            (0, 3),
            (0, 4),
        ],
        'O',
    );
    let state = position(&g, 0, 2, &Extra::default());
    assert_eq!(flanks_held(&state, 0), 2);
}

#[test]
fn the_voronoi_count_halves_the_ties() {
    let valid = MapData::shared(Bits::EMPTY, Bits::EMPTY).valid;
    let (a, b) = (Bits::cell(cell(0, 0)), Bits::cell(cell(11, 11)));
    // The cells with x + y <= 10 are nearer to the first corner (66), the
    // 12 with x + y = 11 are ties.
    assert_eq!(voronoi(valid, a, b), 2 * 66 + 12);
    assert_eq!(voronoi(valid, b, a), 2 * 66 + 12);
    // Unreachable cells count for no one: a void wall.
    let mut void = Bits::EMPTY;
    for x in 0..SIZE {
        void.set(cell(x, 5));
    }
    let map = MapData::shared(void, Bits::EMPTY);
    let d = steps(map.valid, a);
    assert_eq!(d[cell(0, 6)], u8::MAX);
    assert_eq!(voronoi(map.valid, a, Bits::EMPTY), 2 * 60);
}

#[test]
fn a_mine_goes_on_a_free_active_spot_only() {
    let mut g = Grid::new(0);
    g.many(&[(1, 0), (0, 1), (1, 1)], 'O');
    let extra = Extra {
        gold: 15,
        // (1,0): free; (0,1): a unit on it; (2,0): not ours; (1,1): free but
        // not a spot.
        spots: vec![(1, 0), (0, 1), (2, 0)],
        units: vec![(1, 0, 1)],
        ..Extra::default()
    };
    let state = position(&g, 0, 2, &extra);
    let ctx = Ctx::new(&state, 0);
    let mut mines = std::collections::BTreeSet::new();
    let mut with_unit_moved = false;
    turns(&state, &rules(&ctx, true, false), &mut |_, commands| {
        for c in commands {
            if let Command::BuildMine { x, y } = *c {
                mines.insert((x, y));
                if (x, y) == (0, 1) {
                    with_unit_moved = commands.iter().any(|c| matches!(c, Command::Move { .. }));
                }
            }
        }
    });
    // The spot of the unit is free once the unit has moved off it.
    assert!(mines.contains(&(1, 0)));
    assert!(!mines.contains(&(2, 0)), "not our land");
    assert!(!mines.contains(&(1, 1)), "not a spot");
    assert!(mines.iter().all(|m| *m == (1, 0) || *m == (0, 1)));
    assert!(with_unit_moved || !mines.contains(&(0, 1)));
    // Under the unit when it stays: never.
    turns(&state, &rules(&ctx, true, false), &mut |after, commands| {
        let moved = commands.iter().any(|c| matches!(c, Command::Move { .. }));
        if !moved {
            assert!(!commands.contains(&Command::BuildMine { x: 0, y: 1 }));
        }
        assert!(after.units(0).count() >= 1);
    });
    // Not without 15 gold.
    let poor = position(
        &g,
        0,
        2,
        &Extra {
            gold: 14,
            ..extra_clone(&extra)
        },
    );
    turns(&poor, &rules(&ctx, true, false), &mut |_, commands| {
        assert!(commands
            .iter()
            .all(|c| !matches!(c, Command::BuildMine { .. })));
    });
    // Two mines need 30.
    let rich = position(
        &g,
        0,
        2,
        &Extra {
            gold: 29,
            ..extra_clone(&extra)
        },
    );
    turns(&rich, &rules(&ctx, true, false), &mut |_, commands| {
        let built = commands
            .iter()
            .filter(|c| matches!(c, Command::BuildMine { .. }))
            .count();
        assert!(built <= 1);
    });
    // No mines when the rules say so.
    turns(&state, &rules(&ctx, false, false), &mut |_, commands| {
        assert!(commands
            .iter()
            .all(|c| !matches!(c, Command::BuildMine { .. })));
    });
}

fn extra_clone(e: &Extra) -> Extra {
    Extra {
        gold: e.gold,
        spots: e.spots.clone(),
        mines: e.mines.clone(),
        units: e.units.clone(),
    }
}

#[test]
fn a_mines_income_is_counted() {
    let mut g = Grid::new(0);
    g.many(&[(1, 0), (0, 1)], 'O');
    let extra = Extra {
        gold: 15,
        spots: vec![(1, 0)],
        ..Extra::default()
    };
    let state = position(&g, 0, 2, &extra);
    let plain = play_plan(&state, &[vec![]]);
    let mined = play_plan(&state, &[vec![Command::BuildMine { x: 1, y: 0 }]]);
    assert_eq!(mined.gold(0), plain.gold(0) - 15 + 4);
    assert_eq!(mined.income(0), plain.income(0) + 4);
}

/// B at one turn from a position with 15 gold and a free spot.
fn mine_or_train(cap: u32) -> Vec<Command> {
    let mut g = Grid::new(0);
    g.many(&[(1, 0), (0, 1)], 'O');
    let state = position(
        &g,
        0,
        2,
        &Extra {
            gold: 15,
            spots: vec![(1, 0)],
            ..Extra::default()
        },
    );
    let ctx = Ctx::new(&state, 0);
    let goal = Goal {
        objective: Objective::CentreAndMines,
        centre_cap: cap,
        theirs: Bits::EMPTY,
    };
    let found = search(&state, &ctx, &goal, 1, 1_000);
    assert!(found.proven);
    found.plan.expect("a plan")[0].clone()
}

#[test]
fn b_prefers_a_mine_and_respects_the_centre_tolerance() {
    // A mine is worth 4, a training one cell: the mine, when the centre
    // tolerance lets us stay where we are.
    let now = 9;
    let turn = mine_or_train(now);
    assert!(
        turn.contains(&Command::BuildMine { x: 1, y: 0 }),
        "{turn:?}"
    );
    // With a tolerance that asks one step closer, only the training does.
    let turn = mine_or_train(now - 1);
    assert!(!turn.iter().any(|c| matches!(c, Command::BuildMine { .. })));
    assert!(turn.iter().any(|c| matches!(c, Command::Train { .. })));
    // Closer than a training can bring us: no plan at all.
    let mut g = Grid::new(0);
    g.many(&[(1, 0), (0, 1)], 'O');
    let state = position(
        &g,
        0,
        2,
        &Extra {
            gold: 15,
            spots: vec![(1, 0)],
            ..Extra::default()
        },
    );
    let ctx = Ctx::new(&state, 0);
    let goal = Goal {
        objective: Objective::CentreAndMines,
        centre_cap: 5,
        theirs: Bits::EMPTY,
    };
    assert!(search(&state, &ctx, &goal, 1, 1_000).plan.is_none());
}

#[test]
fn on_the_last_turn_a_unit_steps_off_a_spot_for_a_mine() {
    // Unit 2 stands on the only spot. On the horizon's turn, moves that take
    // no cell are not tried, but this one frees the spot: unit 1 takes a cell
    // toward the centre, unit 2 steps aside, and the mine (4 more) beats the
    // training (1 more).
    let mut g = Grid::new(0);
    g.many(
        &[
            (1, 0),
            (2, 0),
            (0, 1),
            (1, 1),
            (2, 1),
            (3, 1),
            (3, 2),
            (3, 3),
        ],
        'O',
    );
    let state = position(
        &g,
        0,
        3,
        &Extra {
            gold: 15,
            spots: vec![(1, 0)],
            units: vec![(1, 3, 3), (2, 1, 0)],
            ..Extra::default()
        },
    );
    let ctx = Ctx::new(&state, 0);
    let goal = Goal {
        objective: Objective::CentreAndMines,
        centre_cap: u32::MAX,
        theirs: Bits::EMPTY,
    };
    let found = search(&state, &ctx, &goal, 1, 100_000);
    assert!(found.proven);
    let plan = found.plan.expect("a plan");
    assert!(
        plan[0].contains(&Command::BuildMine { x: 1, y: 0 }),
        "{plan:?}"
    );
    assert!(toward_centre(&state, 0, &plan[0]), "{plan:?}");
}

#[test]
fn first_turns_in_another_order_are_the_same_turn() {
    // The same moves in another order leave the same position; trainings in
    // another order do not, since the new units' ids differ.
    let mut g = Grid::new(0);
    g.many(&[(1, 0), (0, 1)], 'O');
    let state = position(
        &g,
        0,
        2,
        &Extra {
            gold: 20,
            units: vec![(1, 1, 0), (2, 0, 1)],
            ..Extra::default()
        },
    );
    let one = turn_key(&state, 0, &[mv(1, 2, 0), mv(2, 0, 2)]);
    let other = turn_key(&state, 0, &[mv(2, 0, 2), mv(1, 2, 0)]);
    assert!(one == other);
    assert!(one != turn_key(&state, 0, &[mv(1, 2, 0)]));
    let start = start(RED.0, RED.1);
    assert!(
        turn_key(&start, 0, &[train(1, 0), train(0, 1)])
            != turn_key(&start, 0, &[train(0, 1), train(1, 0)])
    );
}

#[test]
fn b_and_its_bound_lose_nothing_to_an_exhaustive_search() {
    let mut g = Grid::new(0);
    g.many(&[(1, 0), (0, 1), (1, 1)], 'O');
    let extra = Extra {
        gold: 25,
        spots: vec![(1, 0), (0, 1), (2, 2)],
        units: vec![(1, 1, 1)],
        ..Extra::default()
    };
    let state = position(&g, 0, 2, &extra);
    let ctx = Ctx::new(&state, 0);
    for cap in [9, 8, 7] {
        // Every plan of two turns, with R10, by hand.
        let mut best: Option<(i64, i64)> = None;
        let rules1 = rules(&ctx, true, false);
        let rules2 = rules(&ctx, true, true);
        let mut firsts = Vec::new();
        turns(&state, &rules1, &mut |s, _| {
            let mut s = s;
            s.play_turn(&[]);
            s.play_turn(&[]);
            firsts.push(s);
        });
        for s in firsts {
            turns(&s, &rules2, &mut |after, _| {
                let mut end = after;
                end.play_turn(&[]);
                end.play_turn(&[]);
                let active = end.active(0);
                let steps = i64::from(ctx.centre.land_steps(active));
                if steps > i64::from(cap) {
                    return;
                }
                let value =
                    i64::from(active.count()) + 4 * i64::from((end.mines() & active).count());
                if best.is_none_or(|(v, s)| (value, -steps) > (v, -s)) {
                    best = Some((value, steps));
                }
            });
        }
        let goal = Goal {
            objective: Objective::CentreAndMines,
            centre_cap: cap,
            theirs: Bits::EMPTY,
        };
        let found = search(&state, &ctx, &goal, 2, 1_000_000);
        assert!(found.proven);
        let got = found.plan.map(|plan| {
            let end = play_plan(&state, &plan);
            let active = end.active(0);
            (
                i64::from(active.count()) + 4 * i64::from((end.mines() & active).count()),
                i64::from(ctx.centre.land_steps(active)),
            )
        });
        assert_eq!(got, best, "cap {cap}");
    }
}

#[test]
fn the_nearest_unit_must_move_towards_the_centre() {
    let mut g = Grid::new(0);
    g.many(&[(1, 0), (2, 0), (3, 0), (0, 1), (0, 2), (0, 3)], 'O');
    g.many(
        &[(1, 1), (2, 1), (1, 2), (2, 2), (3, 3), (3, 2), (2, 3)],
        'O',
    );
    let state = position(
        &g,
        0,
        3,
        &Extra {
            gold: 0,
            units: vec![(7, 3, 3), (4, 0, 3)],
            ..Extra::default()
        },
    );
    // The unit on (3,3) is nearest; (4,3) and (3,4) are nearer the centre.
    assert!(toward_centre(&state, 0, &[mv(7, 4, 3)]));
    assert!(toward_centre(&state, 0, &[mv(7, 3, 4), mv(4, 0, 4)]));
    assert!(!toward_centre(&state, 0, &[mv(7, 2, 3)]), "away");
    assert!(!toward_centre(&state, 0, &[mv(4, 0, 4)]), "the other unit");
    assert!(!toward_centre(&state, 0, &[]), "it stays");
    assert!(!toward_centre(&state, 0, &[train(4, 4)]));
    // No turn the generator makes breaks it, and it makes some.
    let ctx = Ctx::new(&state, 0);
    let mut count = 0;
    turns(&state, &rules(&ctx, false, false), &mut |_, commands| {
        count += 1;
        assert!(toward_centre(&state, 0, commands), "{commands:?}");
    });
    assert!(count > 0);
    // Without R10 there are more turns.
    let mut free = 0;
    let open = Rules {
        centre: None,
        ..rules(&ctx, false, false)
    };
    turns(&state, &open, &mut |_, _| free += 1);
    assert!(free > count);
}

#[test]
fn ties_between_units_go_to_the_lowest_id_and_the_centre_is_free() {
    let mut g = Grid::new(0);
    g.many(&[(1, 0), (0, 1), (1, 1), (2, 1), (1, 2)], 'O');
    // Both units are 8 steps from the centre.
    let state = position(
        &g,
        0,
        3,
        &Extra {
            units: vec![(5, 2, 1), (3, 1, 2)],
            ..Extra::default()
        },
    );
    assert!(toward_centre(&state, 0, &[mv(3, 2, 2)]));
    assert!(!toward_centre(&state, 0, &[mv(5, 3, 1)]), "unit 3 is first");
    // A unit on a centre cell has nothing to do.
    let mut g = Grid::new(0);
    g.many(&[(5, 5), (4, 5), (5, 4)], 'O');
    let state = position(
        &g,
        0,
        3,
        &Extra {
            units: vec![(1, 5, 5)],
            ..Extra::default()
        },
    );
    assert!(toward_centre(&state, 0, &[]));
    assert!(toward_centre(&state, 0, &[mv(1, 4, 5)]));
}

#[test]
fn the_first_turn_trains_nearest_the_centre() {
    let state = start(RED.0, RED.1);
    assert_eq!(state.units(0).count(), 0);
    // Only (1,0) and (0,1) are trainable, as near as each other.
    assert!(toward_centre(&state, 0, &[train(1, 0)]));
    assert!(toward_centre(&state, 0, &[train(0, 1), train(0, 2)]));
    assert!(toward_centre(&state, 0, &[]));
    assert!(!toward_centre(&state, 0, &[train(2, 0)]));
    assert!(!toward_centre(&state, 0, &[train(2, 0), train(1, 0)]));
    // The generator keeps to it: the first training is on a cell nearest.
    let ctx = Ctx::new(&state, 0);
    let mut count = 0;
    turns(&state, &rules(&ctx, true, false), &mut |_, commands| {
        count += 1;
        assert!(toward_centre(&state, 0, commands), "{commands:?}");
    });
    assert!(count > 0);
    // And so do the proposals of B and C from a real start, in the facts.
    let p = propose(&state, 0, 3, 300);
    for proposal in &p.proposals {
        let all = std::iter::once(&proposal.first).chain(proposal.others.iter().map(|o| &o.1));
        for (planned, objective) in all.zip(&proposal.objectives) {
            if *objective != Objective::Cells {
                assert!(planned.facts.toward_centre, "{objective:?}");
            }
        }
    }
}

#[test]
fn a_from_a_game_start_is_the_oracle_s_pinned_result() {
    // No mines and no R10: the control. The most cells in 4 turns of
    // `tests::the_most_cells_are_proven_on_fixed_starts`.
    for ((seed, seat), cells) in [(RED, 10), (BLUE, 11)] {
        let state = start(seed, seat);
        let ctx = Ctx::new(&state, seat);
        let found = search(&state, &ctx, &cells_goal(), 4, 20_000);
        assert!(found.proven);
        let plan = found.plan.expect("a plan");
        assert_eq!(plan.len(), 4);
        let end = play_plan(&state, &plan);
        assert_eq!(end.active(seat).count(), cells, "{seed}");
        assert!(plan
            .iter()
            .flatten()
            .all(|c| !matches!(c, Command::BuildMine { .. })));
    }
}

#[test]
fn proposals_are_deterministic_and_merge_equal_first_turns() {
    let state = start(RED.0, RED.1);
    let mut a = propose(&state, 0, 3, 500);
    let mut b = propose(&state, 0, 3, 500);
    clear_ms(&mut a);
    clear_ms(&mut b);
    assert_eq!(a, b);
    let firsts: Vec<&String> = a.proposals.iter().map(|p| &p.turn).collect();
    let mut sorted = firsts.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), firsts.len(), "each first turn once");
    let mut named: Vec<Objective> = a
        .proposals
        .iter()
        .flat_map(|p| p.objectives.clone())
        .chain(a.unsolved.clone())
        .collect();
    named.sort();
    assert_eq!(
        named,
        vec![
            Objective::Cells,
            Objective::CentreAndMines,
            Objective::Share
        ]
    );
    assert!(a.json_members().starts_with("\"proposals\":["));
}

#[test]
fn a_small_limit_leaves_a_search_unproven() {
    let state = start(RED.0, RED.1);
    let p = propose(&state, 0, 6, 30);
    let all: Vec<&Facts> = p
        .proposals
        .iter()
        .flat_map(|p| std::iter::once(&p.first).chain(p.others.iter().map(|o| &o.1)))
        .map(|p| &p.facts)
        .collect();
    assert!(all.iter().any(|f| !f.proven));
    assert!(all.iter().all(|f| f.nodes <= 31));
}

#[test]
fn blue_to_move_proposes_on_its_own_side() {
    let state = start(BLUE.0, BLUE.1);
    assert_eq!(state.to_act(), 1);
    let p = propose(&state, 1, 3, 500);
    assert!(!p.proposals.is_empty());
    for proposal in &p.proposals {
        for plan in std::iter::once(&proposal.first).chain(proposal.others.iter().map(|o| &o.1)) {
            let first = &plan.plan[0];
            for part in first.split(';') {
                let words: Vec<&str> = part.split(' ').collect();
                let (x, y): (usize, usize) = (
                    words[words.len() - 2].parse().expect("x"),
                    words[words.len() - 1].parse().expect("y"),
                );
                assert!(x + y >= 18, "{part}: next to blue's HQ");
            }
            assert_eq!(plan.plan.len(), 3);
        }
    }
    // The enemy is red, which has played its turn already: one fewer turn.
    assert_eq!(p.enemy.plan.len(), 2);
    assert!(p.enemy.plan[0].contains(" 0") || p.enemy.plan[0].contains(" 1"));
}

#[test]
fn the_proposals_for_the_enemy_use_its_turns_and_contact_is_reported() {
    let state = start(RED.0, RED.1);
    let p = propose(&state, 0, 3, 300);
    assert_eq!(p.enemy.plan.len(), 3);
    for proposal in &p.proposals {
        assert!(!proposal.first.facts.contact);
        assert!(proposal.first.facts.voronoi_share > 0.0);
    }
}
