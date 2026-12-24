//! The state of a game and the rules that change it (RULES.md).
//!
//! Cells are bitboards ([`Bits`]): who owns them, which are active, where the
//! mines and towers are, where each owner's units and each level's units are.
//! At most one unit stands on a cell, so a game never holds more than 144
//! units and the per-cell array of unit ids cannot overflow. Nothing in
//! `apply`, `end_turn` or the start of a turn allocates.

use std::fmt;
use std::sync::Arc;

use crate::bits::{Bits, CELLS, SIZE};
use crate::command::Command;
use crate::league::League;
use crate::map::{MapData, NONE};

/// Each player plays at most this many turns.
pub const MAX_TURNS: u32 = 100;
/// Gold each player starts with.
const START_GOLD: i64 = 20;
/// Cost of a mine or a tower.
pub const BUILD_COST: i64 = 15;
/// Gold per turn of a unit of level 1, 2 and 3 on an active cell.
const UPKEEP: [i64; 3] = [1, 4, 20];
// `State::income_of` relies on it.
const _: () = assert!(UPKEEP[0] == 1);
/// The headquarters cell of each seat.
pub const HQ: [usize; 2] = [0, CELLS - 1];

/// How a finished game ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The player in this seat won.
    Win(usize),
    Draw,
}

/// What a unit taking a cell changed.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Capture {
    /// The cell was already the player's.
    Same,
    /// The cell, given, was neutral.
    Neutral(usize),
    /// The cell, given, was the opponent's.
    Opponent(usize),
}

/// A game of A Code of Ice and Fire. Seats are absolute: 0 is red (HQ at
/// (0, 0), plays first), 1 is blue.
#[derive(Clone)]
pub struct State {
    pub(crate) map: Arc<MapData>,
    pub(crate) league: League,
    /// Each seat's cells.
    pub(crate) own: [Bits; 2],
    /// Each seat's cells joined to its HQ through its own cells.
    pub(crate) active: [Bits; 2],
    pub(crate) mine: Bits,
    pub(crate) tower: Bits,
    /// Each seat's units.
    pub(crate) units: [Bits; 2],
    /// The units of level 1, 2 and 3, of either seat.
    pub(crate) level: [Bits; 3],
    /// The units that have not moved this turn and were not trained this
    /// turn. Only the units of the player to act are meaningful.
    pub(crate) movable: Bits,
    /// `unit_id[cell]` is the id of the unit on `cell`, if there is one.
    pub(crate) unit_id: [u32; CELLS],
    pub(crate) gold: [i64; 2],
    pub(crate) income: [i64; 2],
    pub(crate) to_act: usize,
    pub(crate) game_turn: u32,
    pub(crate) next_id: u32,
    pub(crate) outcome: Option<Outcome>,
    /// Whether `active` is known to hold exactly the cells joined to each
    /// HQ: from [`State::new`] and every start of turn on, which mark them,
    /// and every capture, which keeps them marked. A position read from
    /// text keeps the marks it was given until its next start of turn, as
    /// the referee's protocol states them; if they are not those, the
    /// cells are flooded from the HQs as before (`apply`, `start_turn`).
    pub(crate) marked: bool,
    /// Whether `income[seat]` is what the rules' formula gives
    /// ([`State::income_of`]) for the position as it stands: true after
    /// each recomputation, false after a debt wipes a side's units (the
    /// income shown stays) and for an income read from text that is not the
    /// formula's. A start of turn finds the incomes by the formula only
    /// when they are not exact or the marks of the active cells changed.
    pub(crate) income_exact: [bool; 2],
}

impl State {
    /// Whether `other` is the same position of the same game: every field
    /// but the marks of the active cells, which only say how they were
    /// found.
    pub fn same_position(&self, other: &State) -> bool {
        Arc::ptr_eq(&self.map, &other.map)
            && self.league == other.league
            && self.own == other.own
            && self.active == other.active
            && self.mine == other.mine
            && self.tower == other.tower
            && self.units == other.units
            && self.level == other.level
            && self.movable == other.movable
            && self.unit_id == other.unit_id
            && self.gold == other.gold
            && self.income == other.income
            && self.to_act == other.to_act
            && self.game_turn == other.game_turn
            && self.next_id == other.next_id
            && self.outcome == other.outcome
    }
}

/// The cells of `own` joined to `region`, which `own` holds: [`flood`]
/// from cells already known to be joined to the HQ, so that it ends in a
/// step or two when `own` only grew by a cell.
fn grow(mut region: Bits, own: Bits) -> Bits {
    loop {
        // Up and down first, then left and right from there: a turn of the
        // loop goes further than one step, so fewer turns are needed.
        let tall = (region | region.shift_up() | region.shift_down()) & own;
        let next = (tall | tall.shift_left() | tall.shift_right()) & own;
        if next == region {
            return region;
        }
        region = next;
    }
}

/// Whether the cells of `land` next to `cell` (one of `land`'s) stay joined
/// to each other through the eight cells around `cell` once it leaves
/// `land`: all of them lie on one run of `land`'s cells around it, whose
/// consecutive cells are neighbours. Then a path through `cell` can go
/// round it, and taking `cell` splits nothing off. False also when the
/// cells around do not show it.
pub(crate) fn joined_around(land: Bits, cell: usize) -> bool {
    let (x, y) = (cell % SIZE, cell / SIZE);
    // The three cells of a row around column `x`, the west one lowest.
    let three = |row: usize| (land.row(row) << 1) >> x & 7;
    let north = if y > 0 { three(y - 1) } else { 0 };
    let level = three(y);
    let south = if y + 1 < SIZE { three(y + 1) } else { 0 };
    let around = north | (level & 1) << 3 | (level >> 2) << 4 | south << 5;
    (JOINED_AROUND[around as usize / 64] >> (around % 64)) & 1 != 0
}

/// The answer of [`joined_around`] for each of the 256 ways the eight cells
/// around a cell may be held, a bit each. In the number of a way, the bits
/// are the cells north-west, north, north-east, west, east, south-west,
/// south and south-east.
static JOINED_AROUND: [u64; 4] = joined_around_table();

const fn joined_around_table() -> [u64; 4] {
    // The bits of the eight cells, walking round from the north one, so that
    // consecutive cells are neighbours and the even places are the sides.
    const RING: [usize; 8] = [1, 2, 4, 7, 6, 5, 3, 0];
    let mut table = [0u64; 4];
    let mut around = 0;
    while around < 256 {
        // A place of the ring that is not held, if there is one.
        let mut start = 0;
        while start < 8 && (around >> RING[start]) & 1 != 0 {
            start += 1;
        }
        // Runs of held cells that hold a side neighbour, walking round from
        // a cell that is not held, so every run ends inside the walk.
        let mut runs = 0;
        let mut side = false;
        let mut in_run = false;
        let mut step = 1;
        while start < 8 && step <= 8 {
            let at = (start + step) % 8;
            if (around >> RING[at]) & 1 != 0 {
                if !in_run {
                    in_run = true;
                    side = false;
                }
                side |= at % 2 == 0;
            } else if in_run {
                in_run = false;
                if side {
                    runs += 1;
                }
            }
            step += 1;
        }
        if runs <= 1 {
            table[around / 64] |= 1 << (around % 64);
        }
        around += 1;
    }
    table
}

/// [`grow`] after `own` gained `cell`: when `cell` touches `region` and its
/// other neighbours in `own` are all in `region` already, it joins nothing
/// else, and the region only gains `cell`.
fn grow_by(region: Bits, own: Bits, cell: usize) -> Bits {
    let around = Bits::around(cell);
    if !(around & region).is_empty() && (around & own).and_not(region).is_empty() {
        region | Bits::cell(cell)
    } else {
        grow(region, own)
    }
}

/// The cells joined to `hq` through the cells of `own`.
pub(crate) fn flood(own: Bits, hq: usize) -> Bits {
    if !own.test(hq) {
        return Bits::EMPTY;
    }
    grow(Bits::cell(hq), own)
}

impl State {
    /// The start of a game on a map whose HQ cells, (0, 0) and (11, 11), are
    /// not void. Red's start of turn has run, as in the referee's `from_map`.
    /// Mine spots outside the map or on void cells are ignored.
    ///
    /// The caller's map must follow the league, as the referee's
    /// `map::generate` does: Wood 3 and Wood 2 have no mine spots (RULES.md,
    /// "Mine spots"). A debug build panics if `mine_spots` is not empty there.
    pub fn new(void: &[bool; CELLS], mine_spots: &[(usize, usize)], league: League) -> State {
        debug_assert!(
            league.has_mine_spots() || mine_spots.is_empty(),
            "{league:?} has no mine spots"
        );
        let mut void_bits = Bits::EMPTY;
        for (cell, _) in void.iter().enumerate().filter(|&(_, &is_void)| is_void) {
            void_bits.set(cell);
        }
        let mut spots = Bits::EMPTY;
        for &(x, y) in mine_spots {
            if x < SIZE && y < SIZE && !void_bits.test(y * SIZE + x) {
                spots.set(y * SIZE + x);
            }
        }
        let mut own = [Bits::cell(HQ[0]), Bits::cell(HQ[1])];
        let blue_extra = CELLS - 1 - SIZE;
        if !void_bits.test(blue_extra) {
            own[1].set(blue_extra);
        }
        let mut state = State {
            map: MapData::shared(void_bits, spots),
            league,
            own,
            active: [Bits::EMPTY; 2],
            mine: Bits::EMPTY,
            tower: Bits::EMPTY,
            units: [Bits::EMPTY; 2],
            level: [Bits::EMPTY; 3],
            movable: Bits::EMPTY,
            unit_id: [0; CELLS],
            gold: [START_GOLD; 2],
            income: [0; 2],
            to_act: 0,
            game_turn: 1,
            next_id: 1,
            outcome: None,
            marked: true,
            income_exact: [false; 2],
        };
        state.active = [flood(state.own[0], HQ[0]), flood(state.own[1], HQ[1])];
        state.start_turn(0);
        state
    }

    /// The seat (0 red, 1 blue) whose turn it is.
    pub fn to_act(&self) -> usize {
        self.to_act
    }

    /// The game turn of the player to act, from 1.
    pub fn game_turn(&self) -> u32 {
        self.game_turn
    }

    /// How the game ended, if it has.
    pub fn outcome(&self) -> Option<Outcome> {
        self.outcome
    }

    /// The league whose rules are played.
    pub fn league(&self) -> League {
        self.league
    }

    /// Gold plus the training cost of the units alive.
    pub fn military_power(&self, seat: usize) -> i64 {
        let units = self.units[seat];
        self.gold[seat]
            + 10 * i64::from((units & self.level[0]).count())
            + 20 * i64::from((units & self.level[1]).count())
            + 30 * i64::from((units & self.level[2]).count())
    }

    /// The seat's gold.
    pub fn gold(&self, seat: usize) -> i64 {
        self.gold[seat]
    }

    /// The seat's income, as the turn's input shows it: recomputed after
    /// every command that succeeds and at a start of turn, but not after a
    /// wipe-out (RULES.md, "Start of a player's turn").
    pub fn income(&self, seat: usize) -> i64 {
        self.income[seat]
    }

    /// The id the next trained unit gets.
    pub fn next_unit_id(&self) -> u32 {
        self.next_id
    }

    /// The number of units the seat has.
    pub fn unit_count(&self, seat: usize) -> usize {
        self.units[seat].count() as usize
    }

    /// The fixed map: void cells, mine spots, neighbours and distances.
    pub fn map(&self) -> &MapData {
        &self.map
    }

    /// The seat's cells.
    pub fn owned(&self, seat: usize) -> Bits {
        self.own[seat]
    }

    /// The seat's active cells.
    pub fn active(&self, seat: usize) -> Bits {
        self.active[seat]
    }

    /// The seat's units.
    pub fn units(&self, seat: usize) -> Bits {
        self.units[seat]
    }

    /// The id and level of the unit on `cell`, if there is one.
    pub fn unit_at(&self, cell: usize) -> Option<(u32, u8)> {
        (self.units[0] | self.units[1])
            .test(cell)
            .then(|| (self.unit_id[cell], self.level_at(cell)))
    }

    /// The units of the player to act that may still move this turn.
    pub fn movable_units(&self) -> Bits {
        self.units[self.to_act] & self.movable
    }

    /// The cells with a mine, of either seat.
    pub fn mines(&self) -> Bits {
        self.mine
    }

    /// The cells with a tower, of either seat.
    pub fn towers(&self) -> Bits {
        self.tower
    }

    /// The level of the unit on `cell`, if there is one.
    pub fn unit_level(&self, cell: usize) -> Option<u8> {
        (cell < CELLS && (self.units[0] | self.units[1]).test(cell)).then(|| self.level_at(cell))
    }

    /// The units of either seat whose level is `level` (1 to 3), as one
    /// bitboard: the same as testing [`State::unit_level`] on each unit, at
    /// the cost of one read.
    pub fn units_of_level(&self, level: u8) -> Bits {
        debug_assert!((1..=3).contains(&level), "unit level {level} is not 1 to 3");
        self.level[usize::from(level) - 1]
    }

    /// The id of the unit on `cell`, if there is one.
    pub fn unit_id(&self, cell: usize) -> Option<u32> {
        (cell < CELLS && (self.units[0] | self.units[1]).test(cell)).then(|| self.unit_id[cell])
    }

    // --- Turn structure ---

    /// Whether the next start of turn of `seat` only pays its income and
    /// lets its units move: its cells are marked, its income is the rules'
    /// and it has no unit off its active cells, so that neither the land, nor
    /// a unit, nor its income changes (a debt aside, which wipes its units).
    /// Whether the game ends before that start is for the caller to know.
    pub fn start_keeps(&self, seat: usize) -> bool {
        self.marked
            && self.income_exact[seat]
            && self.units[seat].and_not(self.active[seat]).is_empty()
    }

    /// A player's start of turn (RULES.md, "Start of a player's turn").
    fn start_turn(&mut self, seat: usize) {
        // 1. Mark the cells: `apply` keeps them marked after every capture,
        // so they are marked already (a debug build checks it), unless the
        // position was read with other marks.
        let was_marked = self.marked;
        if self.marked {
            debug_assert_eq!(
                self.active,
                [flood(self.own[0], HQ[0]), flood(self.own[1], HQ[1])]
            );
        } else {
            self.active = [flood(self.own[0], HQ[0]), flood(self.own[1], HQ[1])];
            self.marked = true;
        }
        // 2. Units on inactive cells die.
        let dead = self.units[seat].and_not(self.active[seat]);
        self.remove_units(dead);
        // 3. Both incomes: as they stand when they are the formula's still
        // (the dead units were not counted).
        if !(was_marked && self.income_exact == [true; 2]) {
            self.compute_incomes();
        }
        debug_assert_eq!(self.income, [self.income_of(0), self.income_of(1)]);
        // 4. The income is paid.
        self.gold[seat] += self.income[seat];
        // 5. Debt wipes out the army; the income shown stays.
        if self.gold[seat] < 0 {
            self.gold[seat] = 0;
            self.remove_units(self.units[seat]);
            self.income_exact[seat] = false;
        }
        // 6. The units may move.
        self.movable |= self.units[seat];
    }

    fn compute_incomes(&mut self) {
        for seat in 0..2 {
            self.compute_income(seat);
        }
    }

    /// [`State::compute_incomes`] for `seat` alone.
    fn compute_income(&mut self, seat: usize) {
        self.income[seat] = self.income_of(seat);
        self.income_exact[seat] = true;
    }

    /// The income of `seat` by the rules (RULES.md, "Income"): its active
    /// cells and four a mine on them, less the upkeep of its units on them.
    pub(crate) fn income_of(&self, seat: usize) -> i64 {
        let active = self.active[seat];
        let units = active & self.units[seat];
        // A level 1 unit's upkeep is its cell's gold, so the cells without a
        // unit count 1 each and the units of level 2 and 3 what their upkeep
        // takes beyond that: one set less to count.
        let mut income = i64::from(active.and_not(units).count());
        // Counting a set takes many instructions without POPCNT, and there
        // is often no mine or no unit of a level.
        let mines = active & self.mine;
        if !mines.is_empty() {
            income += 4 * i64::from(mines.count());
        }
        for (level, upkeep) in UPKEEP.iter().enumerate().skip(1) {
            let paid = units & self.level[level];
            if !paid.is_empty() {
                income -= (upkeep - UPKEEP[0]) * i64::from(paid.count());
            }
        }
        income
    }

    /// Ends the turn of the player to act: the next start of turn, or the end
    /// of the game after blue's last turn. Does nothing once the game is over.
    pub fn end_turn(&mut self) {
        if self.outcome.is_some() {
            return;
        }
        if self.to_act == 1 {
            if self.game_turn >= MAX_TURNS {
                // Provisional, as in the referee: RULES.md lists equal
                // military power under "Platform facts to check".
                self.outcome = Some(match self.military_power(0).cmp(&self.military_power(1)) {
                    std::cmp::Ordering::Greater => Outcome::Win(0),
                    std::cmp::Ordering::Less => Outcome::Win(1),
                    std::cmp::Ordering::Equal => Outcome::Draw,
                });
                return;
            }
            self.game_turn += 1;
        }
        self.to_act = 1 - self.to_act;
        self.start_turn(self.to_act);
    }

    /// Plays a whole turn for the player to act: the commands the rules drop
    /// while the line is read, then the others in order, stopping when the
    /// game ends; then [`State::end_turn`].
    pub fn play_turn(&mut self, commands: &[Command]) {
        if self.outcome.is_some() {
            return;
        }
        // A unit trained during the turn does not exist when the line is read.
        let first_new_id = self.next_id;
        for &command in commands {
            if self.dropped_on_read(command, first_new_id) {
                continue;
            }
            self.apply(command);
            if self.outcome.is_some() {
                return;
            }
        }
        self.end_turn();
    }

    /// Whether the rules drop `command` while the answer is read (RULES.md,
    /// "Reading the answer"). Carrying out such a command would fail anyway;
    /// this keeps the two steps apart as the rules state them.
    fn dropped_on_read(&self, command: Command, first_new_id: u32) -> bool {
        match command {
            Command::Wait => true,
            Command::Move { id, x, y } => {
                self.cell_at(x, y).is_none()
                    || id >= first_new_id
                    || self.find_unit(self.to_act, id).is_none()
            }
            Command::Train { level, x, y } => {
                self.cell_at(x, y).is_none() || level == 0 || level > self.league.max_level()
            }
            Command::BuildMine { x, y } | Command::BuildTower { x, y } => {
                self.cell_at(x, y).is_none()
            }
        }
    }

    // --- Board queries ---

    /// The cell at `(x, y)`, if it is on the map and not void.
    #[inline]
    pub(crate) fn cell_at(&self, x: u8, y: u8) -> Option<usize> {
        let (x, y) = (usize::from(x), usize::from(y));
        (x < SIZE && y < SIZE && !self.map.void.test(y * SIZE + x)).then_some(y * SIZE + x)
    }

    /// The cell of the seat's unit `id`.
    pub(crate) fn find_unit(&self, seat: usize, id: u32) -> Option<usize> {
        self.units[seat]
            .iter()
            .find(|&cell| self.unit_id[cell] == id)
    }

    /// The level of the unit on `cell`, which must hold one.
    #[inline]
    pub(crate) fn level_at(&self, cell: usize) -> u8 {
        if self.level[0].test(cell) {
            1
        } else if self.level[1].test(cell) {
            2
        } else {
            3
        }
    }

    /// The cells of `opponent` that a tower protects from units below level 3:
    /// those with a tower, and its active cells next to one of its active
    /// towers (RULES.md, "Protection" and "Capture" rules 1 and 2).
    pub(crate) fn blocked(&self, opponent: usize) -> Bits {
        let towers = self.tower & self.own[opponent];
        let active = self.active[opponent];
        towers | (active & (active & towers).neighbours())
    }

    /// The cells that a unit of `level` of `seat` may enter, by training or
    /// moving (RULES.md, "Capture"): empty cells, and the opponent's cells
    /// whose unit, if any, it beats, unless a tower blocks them from units
    /// below level 3. `level` is 1 to 3.
    pub fn enterable(&self, seat: usize, level: u8) -> Bits {
        debug_assert!((1..=3).contains(&level), "unit level {level} is not 1 to 3");
        let opponent = 1 - seat;
        let units = self.units[0] | self.units[1];
        let empty = self.empty_cells();
        let unbeaten = match level {
            1 if self.league == League::Wood3 => self.level[1] | self.level[2],
            1 => units,
            2 => self.level[1] | self.level[2],
            _ => Bits::EMPTY,
        };
        let enterable = empty | self.own[opponent].and_not(unbeaten);
        if level < 3 {
            enterable.and_not(self.blocked(opponent))
        } else {
            enterable
        }
    }

    /// [`State::enterable`] for levels 1, 2 and 3 at once, sharing the work
    /// the three have in common.
    pub fn enterable_by_level(&self, seat: usize) -> [Bits; 3] {
        let opponent = 1 - seat;
        let units = self.units[0] | self.units[1];
        let empty = self.empty_cells();
        let theirs = self.own[opponent];
        let strong = self.level[1] | self.level[2];
        let weak_beaten_by = if self.league == League::Wood3 {
            strong
        } else {
            units
        };
        let blocked = self.blocked(opponent);
        let all = [
            (empty | theirs.and_not(weak_beaten_by)).and_not(blocked),
            (empty | theirs.and_not(strong)).and_not(blocked),
            empty | theirs,
        ];
        debug_assert!(
            (1..=3u8).all(|level| all[usize::from(level) - 1] == self.enterable(seat, level))
        );
        all
    }

    /// Whether `enterable(seat, level)` holds `cell`, a cell of the grid,
    /// from the bits of `cell` and its neighbours alone.
    pub fn can_enter(&self, seat: usize, level: u8, cell: usize) -> bool {
        let opponent = 1 - seat;
        let has_unit = self.units[0].test(cell) || self.units[1].test(cell);
        let can = if self.own[opponent].test(cell) {
            // The opponent's cell: open unless a unit there is not beaten.
            let strong = self.level[1].test(cell) || self.level[2].test(cell);
            let beaten = match level {
                1 if self.league == League::Wood3 => !strong,
                1 => !has_unit,
                2 => !strong,
                _ => true,
            };
            beaten && (level >= 3 || !self.blocks(opponent, cell))
        } else {
            // Any other cell: open when empty; only the opponent's cells
            // are blocked.
            self.map.valid.test(cell)
                && !has_unit
                && !self.mine.test(cell)
                && !self.tower.test(cell)
                && cell != HQ[0]
                && cell != HQ[1]
        };
        debug_assert_eq!(can, self.enterable(seat, level).test(cell));
        can
    }

    /// Whether `blocked(opponent)` holds `cell`, one of the opponent's
    /// cells: a tower of its own, or an active cell next to an active tower.
    fn blocks(&self, opponent: usize, cell: usize) -> bool {
        let guard = |at: usize| self.tower.test(at) && self.active[opponent].test(at);
        self.tower.test(cell)
            || (self.active[opponent].test(cell)
                && self.map.neighbours[0][cell]
                    .iter()
                    .take_while(|&&next| next != NONE)
                    .any(|&next| guard(usize::from(next))))
    }

    /// Whether `cell` is one of the seat's active cells or next to one.
    fn near_active_cell(&self, seat: usize, cell: usize) -> bool {
        let active = self.active[seat];
        active.test(cell) || !(Bits::around(cell) & active).is_empty()
    }

    /// The cells that are the seat's active cells or next to one.
    pub fn near_active(&self, seat: usize) -> Bits {
        self.active[seat] | self.active[seat].neighbours()
    }

    /// The cells with no unit and no building.
    pub fn empty_cells(&self) -> Bits {
        let units = self.units[0] | self.units[1];
        let hqs = Bits::cell(HQ[0]) | Bits::cell(HQ[1]);
        self.map.valid.and_not(units | self.mine | self.tower | hqs)
    }

    // --- Actions ---

    /// Carries out one command for the player to act, with every check of
    /// RULES.md, "Carrying out the commands". Returns whether it changed the
    /// game: a command that fails a check changes nothing, `Wait` changes
    /// nothing, and nothing is carried out once the game is over. Cells off the
    /// map or void, and levels out of range, fail like any other check.
    pub fn apply(&mut self, command: Command) -> bool {
        self.carry_out(command, true)
    }

    /// Applies each of `commands` in turn (a refused one changes nothing) and
    /// ends the turn: the same position as [`State::apply`] on each and then
    /// [`State::end_turn`], with the incomes, which no command reads, found
    /// at the end alone. After the last turn of a game, that holds when each
    /// income is the rules' (CodinGame's inputs always give those).
    pub fn apply_and_end_turn(&mut self, commands: &[Command]) {
        let mut changed = false;
        for &command in commands {
            changed |= self.carry_out(command, false);
        }
        if changed {
            // The next start of turn finds the incomes, unless there is none.
            if self.outcome.is_some() || (self.to_act == 1 && self.game_turn >= MAX_TURNS) {
                self.compute_incomes();
            } else {
                self.income_exact[self.to_act] = false;
            }
        }
        self.end_turn();
    }

    /// [`State::apply`], leaving the incomes as they were unless `incomes`.
    fn carry_out(&mut self, command: Command, incomes: bool) -> bool {
        if self.outcome.is_some() {
            return false;
        }
        let seat = self.to_act;
        let capture = match command {
            Command::Wait => return false,
            Command::Train { level, x, y } => self.train(seat, level, x, y),
            Command::Move { id, x, y } => self.move_unit(seat, id, x, y),
            Command::BuildMine { x, y } => self.build(seat, true, x, y),
            Command::BuildTower { x, y } => self.build(seat, false, x, y),
        };
        let Some(capture) = capture else {
            return false;
        };
        match capture {
            Capture::Same => {}
            // The seat's cells only grew: its marked land grows from where it
            // was (the HQ's land holds it). The opponent's may have split.
            Capture::Neutral(cell) if self.marked => {
                self.active[seat] = grow_by(self.active[seat], self.own[seat], cell);
            }
            Capture::Opponent(cell) if self.marked => {
                self.active[seat] = grow_by(self.active[seat], self.own[seat], cell);
                let theirs = self.active[1 - seat];
                // An inactive cell taken leaves the active land as it was;
                // an active one whose neighbours stay joined around it
                // splits nothing off. Else the land is flooded again.
                self.active[1 - seat] = if !theirs.test(cell) {
                    theirs
                } else if cell != HQ[1 - seat] && joined_around(theirs, cell) {
                    theirs.and_not(Bits::cell(cell))
                } else {
                    flood(self.own[1 - seat], HQ[1 - seat])
                };
            }
            Capture::Neutral(_) => self.active[seat] = flood(self.own[seat], HQ[seat]),
            Capture::Opponent(_) => {
                self.active = [flood(self.own[0], HQ[0]), flood(self.own[1], HQ[1])];
            }
        }
        debug_assert!(
            !self.marked || self.active == [flood(self.own[0], HQ[0]), flood(self.own[1], HQ[1])]
        );
        // A cell taken from the opponent changes its land and units too;
        // any other command leaves the opponent's income as it was. A
        // position read from text keeps the opponent's income it was given
        // until then, which is the rules' for every input CodinGame sends.
        if incomes {
            if matches!(capture, Capture::Opponent(_)) {
                self.compute_incomes();
            } else {
                self.compute_income(seat);
            }
        }
        if !self.own[0].test(HQ[0]) {
            self.outcome = Some(Outcome::Win(1));
        } else if !self.own[1].test(HQ[1]) {
            self.outcome = Some(Outcome::Win(0));
        }
        true
    }

    /// Removes the units on `cells`.
    fn remove_units(&mut self, cells: Bits) {
        self.units[0] = self.units[0].and_not(cells);
        self.units[1] = self.units[1].and_not(cells);
        for level in &mut self.level {
            *level = level.and_not(cells);
        }
        self.movable = self.movable.and_not(cells);
    }

    /// A unit of `seat` takes `cell`: a unit there dies, a mine or tower there
    /// is destroyed, and the cell becomes the seat's. An HQ stays.
    fn take_cell(&mut self, seat: usize, cell: usize) -> Capture {
        // Only a cell with a unit has units to remove, and `movable` holds
        // units alone (a debug build checks it).
        if (self.units[0] | self.units[1]).test(cell) {
            self.remove_units(Bits::cell(cell));
        }
        debug_assert!(!self.movable.test(cell));
        self.mine.clear(cell);
        self.tower.clear(cell);
        let opponent = 1 - seat;
        if self.own[opponent].test(cell) {
            self.own[opponent].clear(cell);
            self.own[seat].set(cell);
            Capture::Opponent(cell)
        } else if self.own[seat].test(cell) {
            Capture::Same
        } else {
            self.own[seat].set(cell);
            Capture::Neutral(cell)
        }
    }

    fn train(&mut self, seat: usize, level: u8, x: u8, y: u8) -> Option<Capture> {
        if level == 0 || level > self.league.max_level() {
            return None;
        }
        let cell = self.cell_at(x, y)?;
        let cost = 10 * i64::from(level);
        if self.gold[seat] < cost
            || !self.near_active_cell(seat, cell)
            || !self.can_enter(seat, level, cell)
        {
            return None;
        }
        let capture = self.take_cell(seat, cell);
        self.place_unit(seat, level, cell, self.next_id);
        self.next_id = self.next_id.saturating_add(1);
        self.gold[seat] -= cost;
        Some(capture)
    }

    /// Puts a unit on `cell`, which holds none. It cannot move this turn.
    fn place_unit(&mut self, seat: usize, level: u8, cell: usize, id: u32) {
        self.units[seat].set(cell);
        self.level[usize::from(level) - 1].set(cell);
        self.unit_id[cell] = id;
    }

    fn move_unit(&mut self, seat: usize, id: u32, x: u8, y: u8) -> Option<Capture> {
        let target = self.cell_at(x, y)?;
        let from = self.find_unit(seat, id)?;
        if !self.movable.test(from) {
            return None;
        }
        let level = self.level_at(from);
        let around = self.map.neighbours[seat][from];
        let destination = if around.contains(&(target as u8)) {
            // A neighbour aimed at is the one at distance 0, nearer than any
            // other: the step goes there or nowhere.
            if !self.can_enter(seat, level, target) {
                return None;
            }
            target
        } else {
            // The first neighbour in the order wins a tie: only a strictly
            // smaller distance replaces the best.
            let mut best = self.map.distance(from, target);
            let mut destination = None;
            for &next in around.iter().take_while(|&&next| next != NONE) {
                let next = usize::from(next);
                let distance = self.map.distance(next, target);
                if distance < best && self.can_enter(seat, level, next) {
                    best = distance;
                    destination = Some(next);
                }
            }
            destination?
        };
        let capture = self.take_cell(seat, destination);
        self.units[seat].clear(from);
        self.level[usize::from(level) - 1].clear(from);
        self.movable.clear(from);
        self.place_unit(seat, level, destination, id);
        Some(capture)
    }

    fn build(&mut self, seat: usize, mine: bool, x: u8, y: u8) -> Option<Capture> {
        let allowed = if mine {
            self.league.allows_mines()
        } else {
            self.league.allows_towers()
        };
        let cell = self.cell_at(x, y)?;
        let on_spot = self.map.spots.test(cell);
        if !allowed
            || self.gold[seat] < BUILD_COST
            || on_spot != mine
            || !self.own[seat].test(cell)
            || !self.near_active_cell(seat, cell)
            || !self.empty_cells().test(cell)
        {
            return None;
        }
        if mine {
            self.mine.set(cell);
        } else {
            self.tower.set(cell);
        }
        self.gold[seat] -= BUILD_COST;
        Some(Capture::Same)
    }
}

impl fmt::Debug for State {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("State")
            .field("league", &self.league)
            .field("to_act", &self.to_act)
            .field("game_turn", &self.game_turn)
            .field("gold", &self.gold)
            .field("income", &self.income)
            .field("outcome", &self.outcome)
            .finish_non_exhaustive()
    }
}
