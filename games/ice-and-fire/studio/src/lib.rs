//! A Code of Ice and Fire's adapter for the studio
//! ([ADR 0025](../../../../docs/adr/0025-studio.md),
//! [ADR 0039](../../../../docs/adr/0039-ice-and-fire-maps-and-studio.md)).
//!
//! It holds no rules. Positions come from replaying [`IceAndFireReferee`]
//! (Bronze) and reading its protocol text, and what changed in a turn comes
//! from comparing two positions. A human plays with free turns
//! ([`StudioGame::free_turns`]): a turn is any answer line, and
//! [`StudioGame::preview`] shows the position after its commands, with a
//! verdict for each (see "Preview").
//!
//! Seat 0 is red (HQ at x 0, y 0, plays first), seat 1 is blue (HQ at x 11,
//! y 11).
//!
//! # Frames
//!
//! Frame 0 is the start (red to act). Frame `i` (`i >= 1`) is the position
//! after turn `i`; one turn is one seat's whole answer line. There is no
//! opening: the referee ignores opening plies, so after `n` turns there are
//! `1 + n` frames.
//!
//! Each frame is a JSON object. Coordinates are `x` (column, 0 to 11) and `y`
//! (row, 0 to 11); grids are 12 rows (`y`) of 12 entries (`x`):
//!
//! - `void`: 12 x 12 booleans, true for a void cell;
//! - `owner`: 12 x 12, each `null` (neutral or void), `0` or `1`;
//! - `active`: 12 x 12 booleans, true for an owned cell connected to its
//!   owner's HQ, false for neutral, void and inactive cells;
//! - `mine_spots`: `[[x, y], ...]`, in the order of the referee's initial
//!   input;
//! - `buildings`: `[{"owner": 0|1, "kind": "hq"|"mine"|"tower", "x", "y"}, ...]`,
//!   sorted by `y` then `x`;
//! - `units`: `[{"id", "owner": 0|1, "level": 1|2|3, "x", "y"}, ...]`, sorted
//!   by `id`;
//! - `gold`: `[g0, g1]`, `income`: `[i0, i1]`, `military`: `[m0, m1]` (the
//!   referee's `military_power`);
//! - `turn`: the game turn, 1 to 100 ([`IceAndFireReferee::game_turn`]);
//! - `to_move`: `0`, `1`, or `null` when the game is over;
//! - `last`: `null` in frame 0; otherwise an object:
//!   - `seat`: `0` or `1`, the seat that answered;
//!   - `answer`: the answer line as sent;
//!   - `moved`: `[{"id", "from": [x, y], "to": [x, y]}, ...]`;
//!   - `trained`: `[{"id", "level", "x", "y"}, ...]`;
//!   - `built`: `[{"kind": "mine"|"tower", "x", "y"}, ...]`;
//!   - `removed`: `[{"id", "owner", "level", "x", "y"}, ...]`;
//!
//!   what changed between the previous frame and this one, found by comparing
//!   the two (units by id, buildings by cell), not by reading the rules.
//!   `moved`, `trained` and `removed` are sorted by `id`, `built` by `y` then
//!   `x`;
//! - `result`: `null`, or `{"winner": 0 | 1 | null, "end": "hq" | "turns"}`:
//!   `"hq"` when the loser's HQ cell is owned by the winner, else `"turns"`
//!   (100 game turns played; `winner` is `null` for a draw);
//! - `chance`: the chance that red wins, from 0 to 1 in thousandths, as the
//!   networks of the plan bot see the position
//!   ([`ice_and_fire_bot_plan::chance`]), with no search; up to turn 7 the mean of
//!   this position and the one before it, and 0.5 at the start; the result's when
//!   the game is over (0.5 for a draw). `null` while the game is played, and in a
//!   preview's frame, so that nobody is advised while playing
//!   ([`StudioGame::frames_once_over`]);
//! - `steps`: the commands of the turn that changed the position, in order,
//!   each as what it changed from the position before it (the first one from
//!   the previous frame). A command that leaves the position as it was
//!   (refused, `WAIT`, `MSG`) gives no step; frame 0 and a preview's frame
//!   have none. A step is an object:
//!   - `text`: the command, trimmed;
//!   - `cells`: `[[x, y, owner, active], ...]`, the cells whose owner (`null`,
//!     `0` or `1`) or activity changed, by `y` then `x`;
//!   - `gone`: `[id, ...]`, the units no longer there;
//!   - `units`: the units added or changed, as in the frame's `units`;
//!   - `razed`: `[[x, y], ...]`, the cells whose building is no longer there
//!     (or no longer the same: `built` then has the new one);
//!   - `built`: the buildings added, as in the frame's `buildings`;
//!   - `gold`, `income`, `military`: as the frame's, after the command.
//!
//!   The last step comes before the turn's end, so the frame itself may still
//!   differ from it: the next seat's start of turn pays its income and kills
//!   its cut-off units.
//!
//! # Preview
//!
//! `preview` answers `{"frame": ..., "commands": [...], "legal": [...],
//! "short": [...], "far": [...]}`:
//!
//! - `frame`: a frame as above, for the position after the commands of the
//!   answer, carried out in order by
//!   [`IceAndFireReferee::run_answer`](ice_and_fire_referee::IceAndFireReferee::run_answer)
//!   and **before the turn ends**. `to_move` is still the answering seat (null
//!   if a command took the opponent's HQ, with `result` set), `turn` is
//!   unchanged, and `gold` and `income` are the ones the commands leave: gold
//!   is paid for, and the income counts the land, mines and upkeep of the
//!   position after the commands, which the next start of turn pays; the
//!   start of turn's own steps (a cut-off unit dies, debt) have not run for
//!   the seat's next turn. `last` is the frame's `last` for the commands
//!   carried out so far (`answer` is the line as sent). Cells taken and lost
//!   are not listed: they are the cells whose `owner` differs from the
//!   previous frame, and land cut off is a cell whose `owner` is set and
//!   `active` false. `steps` is empty: the commands are listed apart;
//! - `commands`: one `{"text", "ok", "reason"}` per command, in order: the
//!   command trimmed, `ok` true when it was carried out (`WAIT` and `MSG`
//!   do nothing and are ok), else `ok` false with the referee's own `reason`
//!   (its `Refusal`), and no `reason` key when ok;
//! - `legal`: the single commands that the referee accepts from the position
//!   of `frame`, each written as a command of an answer: for each unit of the
//!   seat that can still move, its `MOVE`s to a neighbouring cell, and every
//!   `TRAIN` and `BUILD`. Each is found by trying it on a clone of the
//!   referee; no rule is written here. Empty when the game is over;
//! - `short`: the `TRAIN`s and `BUILD`s refused for their first failed check
//!   only being the gold (the referee's `NotEnoughGold`);
//! - `far`: `[[x, y], ...]`, the cells where the referee refuses a training as
//!   not next to the seat's own land (`NotNextToOwnLand`).
//!
//! An empty answer is previewed as `WAIT` (by the shell), so the page reads
//! the three lists before the turn's first command.
//!
//! It fails when the turns break the rules, when it is not the seat's turn,
//! when the game is over, and when a part of the answer is not a command (the
//! game would be lost for such an answer).
//!
//! The state is read from the referee's text for seat 0 (`turn_input(0)` and
//! `initial_input(0)`), with its public `military_power` and `game_turn`.
//! Turns that break the rules are an error with the index of the turn; the
//! referee's own text is trusted.

use cg_arena::live::{LiveGame, ReplayError};
use cg_arena::record::RecordedAnswer;
use cg_arena::referee::{Answer, GameSetup, Outcome, Referee};
use ice_and_fire_engine::{League, State};
use ice_and_fire_referee::{IceAndFireReferee, Refusal, SIZE};
use serde_json::{json, Value};
use studio_game::{live_game, GameInfo, HumanMove, PreviewError, StudioGame};

/// The studio's A Code of Ice and Fire.
pub struct IceAndFire;

/// A building, as the referee's input lists it (`owner` is the seat, since the
/// text is read from seat 0's view).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Building {
    owner: usize,
    kind: &'static str,
    x: usize,
    y: usize,
}

/// A unit, as the referee's input lists it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Unit {
    id: u32,
    owner: usize,
    level: u8,
    x: usize,
    y: usize,
}

/// A position, read from the referee's text for seat 0.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Position {
    void: [[bool; SIZE]; SIZE],
    owner: [[Option<usize>; SIZE]; SIZE],
    active: [[bool; SIZE]; SIZE],
    /// Sorted by `y` then `x`.
    buildings: Vec<Building>,
    /// Sorted by id.
    units: Vec<Unit>,
    gold: [i64; 2],
    income: [i64; 2],
}

/// The next field of a line of the referee's text, as a number.
fn number<T: std::str::FromStr>(fields: &mut std::str::SplitWhitespace<'_>) -> T {
    fields
        .next()
        .and_then(|field| field.parse().ok())
        .expect("the referee sends the numbers its protocol describes")
}

impl Position {
    /// The position of `game`, from its turn input for seat 0, whose "own" is
    /// seat 0 and "opponent" seat 1.
    fn read(game: &IceAndFireReferee) -> Position {
        let input = game.turn_input(0);
        let mut lines = input.lines();
        let mut line = || lines.next().expect("the referee sends every line");
        let mut scalar = || -> i64 { line().parse().expect("the referee sends a number") };
        let (gold0, income0, gold1, income1) = (scalar(), scalar(), scalar(), scalar());

        let mut void = [[false; SIZE]; SIZE];
        let mut owner = [[None; SIZE]; SIZE];
        let mut active = [[false; SIZE]; SIZE];
        for y in 0..SIZE {
            let row = line();
            assert_eq!(row.chars().count(), SIZE, "the referee sends a full row");
            for (x, cell) in row.chars().enumerate() {
                void[y][x] = cell == '#';
                owner[y][x] = match cell {
                    'O' | 'o' => Some(0),
                    'X' | 'x' => Some(1),
                    '#' | '.' => None,
                    other => unreachable!("the referee sends no cell {other:?}"),
                };
                active[y][x] = cell == 'O' || cell == 'X';
            }
        }

        let count: usize = line().parse().expect("the referee counts the buildings");
        let mut buildings: Vec<Building> = (0..count)
            .map(|_| {
                let mut fields = line().split_whitespace();
                let owner = number(&mut fields);
                let kind = match number::<u8>(&mut fields) {
                    0 => "hq",
                    1 => "mine",
                    2 => "tower",
                    other => unreachable!("the referee sends no building type {other}"),
                };
                Building {
                    owner,
                    kind,
                    x: number(&mut fields),
                    y: number(&mut fields),
                }
            })
            .collect();
        buildings.sort_unstable_by_key(|building| (building.y, building.x));

        let count: usize = line().parse().expect("the referee counts the units");
        let mut units: Vec<Unit> = (0..count)
            .map(|_| {
                let mut fields = line().split_whitespace();
                Unit {
                    owner: number(&mut fields),
                    id: number(&mut fields),
                    level: number(&mut fields),
                    x: number(&mut fields),
                    y: number(&mut fields),
                }
            })
            .collect();
        units.sort_unstable_by_key(|unit| unit.id);

        Position {
            void,
            owner,
            active,
            buildings,
            units,
            gold: [gold0, gold1],
            income: [income0, income1],
        }
    }
}

/// The mine spots of a game, from the referee's initial input: their count,
/// then `x y` lines.
fn mine_spots(game: &IceAndFireReferee) -> Vec<(usize, usize)> {
    let input = game.initial_input(0);
    let mut lines = input.lines();
    let count: usize = lines
        .next()
        .and_then(|line| line.parse().ok())
        .expect("the referee sends the number of mine spots");
    lines
        .take(count)
        .map(|line| {
            let mut fields = line.split_whitespace();
            (number(&mut fields), number(&mut fields))
        })
        .collect()
}

/// What changed from `before` to `after` in the turn `seat` played with
/// `answer`: units compared by id, buildings by cell.
fn last_json(seat: usize, answer: &str, before: &Position, after: &Position) -> Value {
    let mut moved = Vec::new();
    let mut trained = Vec::new();
    for unit in &after.units {
        match before.units.iter().find(|old| old.id == unit.id) {
            Some(old) if (old.x, old.y) != (unit.x, unit.y) => moved.push(json!({
                "id": unit.id,
                "from": [old.x, old.y],
                "to": [unit.x, unit.y],
            })),
            Some(_) => {}
            None => trained.push(json!({
                "id": unit.id,
                "level": unit.level,
                "x": unit.x,
                "y": unit.y,
            })),
        }
    }
    let removed: Vec<Value> = before
        .units
        .iter()
        .filter(|old| !after.units.iter().any(|unit| unit.id == old.id))
        .map(|old| {
            json!({
                "id": old.id,
                "owner": old.owner,
                "level": old.level,
                "x": old.x,
                "y": old.y,
            })
        })
        .collect();
    let built: Vec<Value> = after
        .buildings
        .iter()
        .filter(|building| building.kind != "hq" && !before.buildings.contains(building))
        .map(|building| json!({ "kind": building.kind, "x": building.x, "y": building.y }))
        .collect();
    json!({
        "seat": seat,
        "answer": answer,
        "moved": moved,
        "trained": trained,
        "built": built,
        "removed": removed,
    })
}

/// A unit, as the frames list it.
fn unit_json(unit: &Unit) -> Value {
    json!({ "id": unit.id, "owner": unit.owner, "level": unit.level, "x": unit.x, "y": unit.y })
}

/// A building, as the frames list it.
fn building_json(building: &Building) -> Value {
    json!({
        "owner": building.owner,
        "kind": building.kind,
        "x": building.x,
        "y": building.y,
    })
}

/// The turns in which the chance shown is the mean of two positions' ([`shown`]).
const LEVELLED: u32 = 7;

/// The chance that red wins shown for the position `game` is in (see "Frames",
/// `chance`), `now` being what the networks say of it and `before` of the position
/// before. In the first turns they give the side to act a few points too few, whoever
/// it is: that would move the bar back and forth by some 8 points at each player's
/// turn. In the mean of two positions, one for each side to act, it goes away. The start
/// has none before it: both sides are the same there but for who acts, so the mean is a
/// half. From turn 8 on the networks no longer do so, and say the chance alone.
fn shown(game: &IceAndFireReferee, before: Option<f64>, now: f64) -> f64 {
    let level = game.outcome().is_none() && game.game_turn() <= LEVELLED;
    let chance = match before {
        Some(before) if level => (before + now) / 2.0,
        None => 0.5,
        _ => now,
    };
    (chance * 1000.0).round() / 1000.0
}

/// The chance that red wins from the position `game` is in, as the networks say.
fn chance(game: &IceAndFireReferee) -> f64 {
    match game.outcome() {
        Some(Outcome::Win(winner)) => return if winner == 0 { 1.0 } else { 0.0 },
        Some(Outcome::Draw) => return 0.5,
        None => {}
    }
    let seat = game.players_to_act()[0];
    let state = State::read(
        &game.initial_input(seat),
        &game.turn_input(seat),
        League::Bronze,
        game.game_turn(),
    )
    .expect("the engine reads what the referee sends");
    ice_and_fire_bot_plan::chance(&state, 0)
}

/// The seats' military power.
fn military(game: &IceAndFireReferee) -> [i64; 2] {
    [game.military_power(0), game.military_power(1)]
}

/// What the command `text` of `seat` changed from `before` to `after`, the position
/// `game` is in (see "Frames", `steps`), or `None` when it changed nothing.
fn step_json(
    text: &str,
    before: &Position,
    after: &Position,
    game: &IceAndFireReferee,
) -> Option<Value> {
    if before == after {
        return None;
    }
    let mut cells = Vec::new();
    for y in 0..SIZE {
        for x in 0..SIZE {
            let (owner, active) = (after.owner[y][x], after.active[y][x]);
            if (owner, active) != (before.owner[y][x], before.active[y][x]) {
                cells.push(json!([x, y, owner, active]));
            }
        }
    }
    let changed_units = after.units.iter().filter(|u| !before.units.contains(u));
    let gone = before
        .units
        .iter()
        .filter(|old| !after.units.iter().any(|unit| unit.id == old.id));
    let built = after
        .buildings
        .iter()
        .filter(|b| !before.buildings.contains(b));
    let razed = before
        .buildings
        .iter()
        .filter(|b| !after.buildings.contains(b));
    Some(json!({
        "text": text,
        "cells": cells,
        "gone": gone.map(|unit| unit.id).collect::<Vec<_>>(),
        "units": changed_units.map(unit_json).collect::<Vec<_>>(),
        "razed": razed.map(|b| json!([b.x, b.y])).collect::<Vec<_>>(),
        "built": built.map(building_json).collect::<Vec<_>>(),
        "gold": after.gold,
        "income": after.income,
        "military": military(game),
    }))
}

/// Whether a command that the referee read does nothing (`WAIT`, `MSG`).
fn is_idle(text: &str) -> bool {
    text.starts_with("WAIT") || text.starts_with("MSG")
}

/// The steps of the turn `seat` plays with `answer` (see "Frames"). `start` is
/// the game at the start of the turn and `position` its position.
///
/// The position after a command is the one [`IceAndFireReferee::run_answer`]
/// leaves for the answer cut after it. It may run once per turn on a referee,
/// so each cut answer runs on a clone of `start`. Refused and idle commands
/// change nothing: their positions are not computed.
fn steps_json(
    start: &IceAndFireReferee,
    position: &Position,
    seat: usize,
    answer: &str,
) -> Vec<Value> {
    let verdicts = start
        .clone()
        .run_answer(seat, answer)
        .expect("the live game accepted the turn");
    let mut before = position.clone();
    let mut prefix = String::new();
    let mut steps = Vec::new();
    for verdict in &verdicts {
        prefix.push_str(&verdict.text);
        if verdict.result.is_ok() && !is_idle(&verdict.text) {
            let mut game = start.clone();
            game.run_answer(seat, &prefix)
                .expect("the commands of a line that was read can be read");
            let after = Position::read(&game);
            steps.extend(step_json(&verdict.text, &before, &after, &game));
            before = after;
        }
        prefix.push(';');
    }
    steps
}

/// What can be done from a position (see "Preview").
#[derive(Default)]
struct Choices {
    legal: Vec<String>,
    short: Vec<String>,
    far: Vec<(usize, usize)>,
}

/// Every command of one of the forms `legal` lists that could be accepted:
/// the moves of the seat's units to their neighbours, then a training of each
/// level and each building on every cell of the map.
fn candidates(position: &Position, seat: usize) -> Vec<String> {
    let cells = || {
        (0..SIZE)
            .flat_map(|y| (0..SIZE).map(move |x| (x, y)))
            .filter(|&(x, y)| !position.void[y][x])
    };
    let mut commands = Vec::new();
    for unit in position.units.iter().filter(|unit| unit.owner == seat) {
        for (x, y) in cells().filter(|&(x, y)| x.abs_diff(unit.x) + y.abs_diff(unit.y) == 1) {
            commands.push(format!("MOVE {} {x} {y}", unit.id));
        }
    }
    for (x, y) in cells() {
        for level in 1..=3 {
            commands.push(format!("TRAIN {level} {x} {y}"));
        }
        for building in ["MINE", "TOWER"] {
            commands.push(format!("BUILD {building} {x} {y}"));
        }
    }
    commands
}

/// Tries every candidate on a clone of `game`, whose position is `position`.
///
/// `game` may have run its turn's answer already: a unit that answer trained
/// still cannot move, so a second run on a clone judges a command as the same
/// command added to the answer. A refused command changes nothing, so the
/// clone is made again only after an accepted one.
fn choices(game: &IceAndFireReferee, position: &Position, seat: usize) -> Choices {
    let mut choices = Choices::default();
    if game.outcome().is_some() {
        return choices;
    }
    let mut trial = game.clone();
    for command in candidates(position, seat) {
        let verdicts = trial
            .run_answer(seat, &command)
            .expect("the seat is to act and the command can be read");
        match verdicts.first().map(|verdict| verdict.result) {
            Some(Ok(())) => {
                choices.legal.push(command);
                trial = game.clone();
            }
            Some(Err(Refusal::NotEnoughGold { .. })) => choices.short.push(command),
            Some(Err(Refusal::NotNextToOwnLand)) => {
                if let Some(cell) = command.strip_prefix("TRAIN 1 ") {
                    let mut fields = cell.split_whitespace();
                    choices.far.push((number(&mut fields), number(&mut fields)));
                }
            }
            _ => {}
        }
    }
    choices
}

/// A grid of `SIZE` rows of `SIZE` cells, as JSON, each cell turned by `value`.
fn grid<T: Copy>(cells: &[[T; SIZE]; SIZE], value: impl Fn(T) -> Value) -> Value {
    Value::Array(
        cells
            .iter()
            .map(|row| Value::Array(row.iter().map(|&cell| value(cell)).collect()))
            .collect(),
    )
}

/// The cell of a seat's HQ: red's is `(0, 0)`, blue's `(11, 11)`.
fn hq_cell(seat: usize) -> (usize, usize) {
    if seat == 0 {
        (0, 0)
    } else {
        (SIZE - 1, SIZE - 1)
    }
}

/// The result of a finished game; `end` is `"hq"` when the loser's HQ cell
/// is owned by the winner.
fn result_json(outcome: Outcome, position: &Position) -> Value {
    match outcome {
        Outcome::Win(winner) => {
            let (x, y) = hq_cell(1 - winner);
            let end = if position.owner[y][x] == Some(winner) {
                "hq"
            } else {
                "turns"
            };
            json!({ "winner": winner, "end": end })
        }
        Outcome::Draw => json!({ "winner": Value::Null, "end": "turns" }),
    }
}

/// The frame of the position `game` is in, read as `position`; `last` is the
/// frame's `last` field, `steps` its `steps` and `chance` its `chance`.
fn frame(
    game: &IceAndFireReferee,
    position: &Position,
    mine_spots: &[(usize, usize)],
    last: Value,
    steps: Vec<Value>,
    chance: Option<f64>,
) -> Value {
    let outcome = game.outcome();
    let buildings: Vec<Value> = position.buildings.iter().map(building_json).collect();
    let units: Vec<Value> = position.units.iter().map(unit_json).collect();
    json!({
        "void": grid(&position.void, |void| json!(void)),
        "owner": grid(&position.owner, |owner| owner.map_or(Value::Null, |seat| json!(seat))),
        "active": grid(&position.active, |active| json!(active)),
        "mine_spots": mine_spots.iter().map(|&(x, y)| json!([x, y])).collect::<Vec<_>>(),
        "buildings": buildings,
        "units": units,
        "gold": position.gold,
        "income": position.income,
        "military": military(game),
        "turn": game.game_turn(),
        "to_move": if outcome.is_some() {
            Value::Null
        } else {
            game.players_to_act().first().map_or(Value::Null, |&seat| json!(seat))
        },
        "last": last,
        "steps": steps,
        "result": outcome.map(|outcome| result_json(outcome, position)),
        "chance": chance,
    })
}

/// The answers of a recorded turn, as the referee plays them.
fn answers_of(turn: &[RecordedAnswer]) -> Vec<Answer> {
    turn.iter()
        .map(|answer| Answer {
            seat: answer.seat,
            lines: answer.lines.clone(),
        })
        .collect()
}

impl IceAndFire {
    /// The frames from frame `from` on, with the chances of a game that is `over`
    /// or without them. Reading a position and its steps costs far more than
    /// playing the turn: the turns before `from` are only played. The chances
    /// cost the most, above all in the browser, which reads the networks again
    /// for each request.
    fn frames_of(
        &self,
        setup: &GameSetup,
        turns: &[Vec<RecordedAnswer>],
        from: usize,
        over: bool,
    ) -> Result<Vec<Value>, ReplayError> {
        // `checked` judges the turns (seats, number of answers, rules); the
        // concrete referee follows it to read the position.
        let mut checked = LiveGame::new(self.new_referee(setup), *setup);
        let mut game = IceAndFireReferee::new(setup);
        let spots = mine_spots(&game);
        let mut position = Position::read(&game);
        let mut frames = Vec::new();
        // What the networks say of the position before the next frame.
        let mut said = (over && from <= 1).then(|| chance(&game));
        if from == 0 {
            let chance = said.map(|now| shown(&game, None, now));
            frames.push(frame(
                &game,
                &position,
                &spots,
                Value::Null,
                Vec::new(),
                chance,
            ));
        }
        for (index, turn) in turns.iter().enumerate() {
            checked.play(turn.clone()).map_err(|invalid| ReplayError {
                turn: index,
                invalid,
            })?;
            // The turn at `index` leads to frame `index + 1`.
            if index + 1 < from {
                game.play(&answers_of(turn))
                    .expect("the live game accepted the turn");
                if index + 2 == from {
                    position = Position::read(&game);
                    said = over.then(|| chance(&game));
                }
                continue;
            }
            let first = turn.first().expect("the live game accepted a turn");
            let answer = first.lines.first().map_or("", String::as_str);
            let steps = steps_json(&game, &position, first.seat, answer);
            game.play(&answers_of(turn))
                .expect("the live game accepted the turn");
            let after = Position::read(&game);
            let last = last_json(first.seat, answer, &position, &after);
            let now = over.then(|| chance(&game));
            let chance = now.map(|now| shown(&game, said, now));
            said = now;
            frames.push(frame(&game, &after, &spots, last, steps, chance));
            position = after;
        }
        Ok(frames)
    }
}

impl StudioGame for IceAndFire {
    fn info(&self) -> GameInfo {
        GameInfo {
            id: "ice-and-fire",
            name: "A Code of Ice and Fire",
        }
    }

    fn new_referee(&self, setup: &GameSetup) -> Box<dyn Referee> {
        Box::new(IceAndFireReferee::new(setup))
    }

    fn baseline_bots(&self) -> &'static [&'static str] {
        &[
            "cutter", "guard", "chain", "bronze", "wood1", "wood2", "wood3", "random",
        ]
    }

    fn opening_turns(&self, _setup: &GameSetup) -> usize {
        0
    }

    fn frames(
        &self,
        setup: &GameSetup,
        turns: &[Vec<RecordedAnswer>],
    ) -> Result<Vec<Value>, ReplayError> {
        self.frames_from(setup, turns, 0)
    }

    fn frames_from(
        &self,
        setup: &GameSetup,
        turns: &[Vec<RecordedAnswer>],
        from: usize,
    ) -> Result<Vec<Value>, ReplayError> {
        self.frames_of(setup, turns, from, false)
    }

    fn frames_once_over(
        &self,
        setup: &GameSetup,
        turns: &[Vec<RecordedAnswer>],
    ) -> Result<Vec<Value>, ReplayError> {
        self.frames_of(setup, turns, 0, true)
    }

    fn human_moves(
        &self,
        setup: &GameSetup,
        turns: &[Vec<RecordedAnswer>],
        _seat: usize,
    ) -> Result<Vec<HumanMove>, ReplayError> {
        // The turns are still judged, so that a broken record is an error.
        live_game(self, *setup, turns)?;
        Ok(Vec::new())
    }

    fn human_play(&self) -> bool {
        true
    }

    fn free_turns(&self) -> bool {
        true
    }

    fn preview(
        &self,
        setup: &GameSetup,
        turns: &[Vec<RecordedAnswer>],
        seat: usize,
        answer: &str,
    ) -> Result<Value, PreviewError> {
        let live = live_game(self, *setup, turns).map_err(PreviewError::Broken)?;
        match live.to_act()[..] {
            [] => return Err(PreviewError::NotAllowed("the game is over".to_string())),
            [acting] if acting == seat => {}
            _ => {
                return Err(PreviewError::NotAllowed(format!(
                    "it is not seat {seat}'s turn"
                )))
            }
        }
        // The live game judged the turns; the concrete referee follows it.
        let mut game = IceAndFireReferee::new(setup);
        for turn in turns {
            game.play(&answers_of(turn))
                .expect("the live game accepted the turn");
        }
        let spots = mine_spots(&game);
        let before = Position::read(&game);
        let verdicts = game
            .run_answer(seat, answer)
            .map_err(PreviewError::BadAnswer)?;
        let after = Position::read(&game);
        let last = last_json(seat, answer, &before, &after);
        let commands: Vec<Value> = verdicts
            .iter()
            .map(|verdict| match verdict.result {
                Ok(()) => json!({ "text": verdict.text, "ok": true }),
                Err(refusal) => json!({
                    "text": verdict.text,
                    "ok": false,
                    "reason": refusal.to_string(),
                }),
            })
            .collect();
        let choices = choices(&game, &after, seat);
        Ok(json!({
            "frame": frame(&game, &after, &spots, last, Vec::new(), None),
            "commands": commands,
            "legal": choices.legal,
            "short": choices.short,
            "far": choices.far,
        }))
    }
}

#[cfg(test)]
mod tests;
