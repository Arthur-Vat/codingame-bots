//! The cells of a position as the networks read them (E227): each is of one
//! kind, all that they see of it, found from a few bitboards. From one position
//! to the next, a network adds the row of the new kind of each cell that
//! changed and takes off that of the old one; the rows are made once, from the
//! weights of the bitboards that a cell of the kind is on ([`on`]).

use std::mem::{replace, take};

use ice_and_fire_engine::{Bits, State, CELLS};

use super::{Factors, Nets, EXCHANGED, HIDDEN, VIEWS, WIDE};

/// The binary digits of a kind.
const DIGITS: usize = 16;
/// The words of the bitboards of each digit, by limb and then in pairs, a low
/// digit then the one 8 above: the compiler takes both at once, straight from
/// memory since they are aligned.
#[derive(Clone, Copy)]
#[repr(align(16))]
pub struct Digits([[u64; DIGITS]; 3]);
/// The cells that the side to act, then the other, can take for all that it has
/// to spend, and for half of it.
pub type Reaches = [[Bits; 2]; 2];
/// The kind of a cell out of the map.
pub const VOID: u16 = 7 << 3;

/// The cells with at least 1, 2, 3 and 4 neighbours in `set`.
fn counts(set: Bits) -> [Bits; 4] {
    let (n, s) = (set.shift_up(), set.shift_down());
    let (e, w) = (set.shift_left(), set.shift_right());
    let (a, b) = (n | s, n & s);
    let (c, d) = (e | w, e & w);
    [a | c, b | d | (a & c), (b & c) | (a & d), b & d]
}

/// The binary digits of the cells' kinds, lowest first, x being the side to act
/// and y the other, from the cells each can take (x's first).
///
/// - Three: the occupant, a unit's level, 4 for a tower, 5 for a mine, 6 for an
///   active unit of level 1 beside a stronger one of its side.
/// - Three: the land, 0 for a free cell, 1 for x's, 2 where it is active, 3 and
///   4 for y's.
/// - Two: whether x, then y, can take it; of the active land of one of them,
///   its own says whether the other can for half of what it has.
/// - One: whether a tower guards it, for the side whose active land it is.
/// - Two: whether one, then two of its neighbours or more are the other side's;
///   of a free cell, whether one is x's, then y's.
/// - Two, of active land: 1 with less than two active neighbours of its side,
///   2 with two, 0 with three, 3 with four; of a free cell, whether x, then y,
///   can take it for half of what it has.
/// - One, of active land: where no neighbour is the other side's, whether it holds an
///   active unit; else the lowest digit of the level of the strongest active enemy
///   unit beside it. Of a free cell, whether a strong unit of x's is beside it.
/// - One: of an active unit of level 1, whether one of its side is beside it; of other
///   active land, whether a strong one of its side is. Of a free cell, whether a strong
///   unit of y's is beside it.
/// - One, of active land: the other digit of the strongest enemy unit's level.
///
/// What never changes in a game is not among them ([`fixed`]).
pub fn digits(state: &State, [[rx, ry], [qx, qy]]: Reaches) -> Digits {
    let x = state.to_act();
    let valid = state.map().valid;
    let [one, two, three] = [1, 2, 3].map(|level| state.units_of_level(level));
    let (towers, mines) = (state.towers(), state.mines());
    let free = valid.and_not(state.owned(x) | state.owned(1 - x));
    // What is beside an active unit of each level of either side.
    let nexts = [0, 1].map(|side| {
        let active = state.active(side);
        [one, two, three].map(|level| (level & active).neighbours())
    });
    // Of each side: its land, its active land, then the last eight digits, its units of
    // level 1 beside a strong one, and what is beside one.
    let of = |side: usize| {
        let (own, active) = (state.owned(side), state.active(side));
        let units = active & (one | two | three);
        let towers = towers & active;
        let (next, foes) = (nexts[side], nexts[1 - side]);
        let beside = next[1] | next[2];
        let small = active & one;
        let near = counts(state.owned(1 - side));
        let [_, pair, trio, four] = counts(active);
        let open = valid.and_not(own).neighbours();
        [
            own,
            active,
            active & (towers | towers.neighbours()),
            active & near[0],
            active & near[1],
            active.and_not(pair) | (active & four),
            (active & pair).and_not(trio) | (active & four),
            units.and_not(open) | (active & (foes[0].and_not(foes[1]) | foes[2])),
            (small & (next[0] | beside)) | (active & beside).and_not(small),
            active & (foes[1] | foes[2]),
            small & beside,
            beside,
        ]
    };
    let ([ox, ax, x @ ..], [oy, ay, y @ ..]) = (of(x), of(1 - x));
    let cut = oy.and_not(ay);
    let six = x[8] | y[8];
    let mut digits = [Bits::EMPTY; DIGITS];
    digits[..8].copy_from_slice(&[
        one.and_not(six) | three | mines,
        two | three | six,
        towers | mines | six,
        ox.and_not(ax) | cut,
        ax | cut,
        ay,
        rx | (qy & ax),
        ry | (qx & ay),
    ]);
    for (digit, (x, y)) in digits[8..].iter_mut().zip(x.iter().zip(&y)) {
        *digit = *x | *y;
    }
    digits[9] |= free & ox.neighbours();
    digits[10] |= free & oy.neighbours();
    digits[11] |= free & qx;
    digits[12] |= free & qy;
    digits[13] |= free & x[9];
    digits[14] |= free & y[9];
    let words = digits.map(Bits::words);
    let word = |limb: usize, at: usize| words[at / 2 + at % 2 * 8][limb];
    Digits(std::array::from_fn(|limb| {
        std::array::from_fn(|at| word(limb, at))
    }))
}

/// The bitboards that a cell of this kind is on, those of the training: the land
/// (free, x's active, x's not active, then y's), the units by level and the
/// buildings, the mine spots left, what each side can take and what is there,
/// what the towers guard and at the front, the fronts and the free cells next to
/// them, the tips of the land, its thin parts and its inside, the units with
/// nothing to take next to them, those side by side, and what each side can take
/// for half of what it has, what stands beside what, and the map's shape. `fixed` is
/// what the map says of the cell ([`fixed`]).
pub fn on(kind: u16, fixed: u8) -> Vec<usize> {
    let bit = |at: usize| kind >> at & 1 != 0;
    let (occupant, land, thin) = (kind & 7, kind >> 3 & 7, kind >> 11 & 3);
    let backed = occupant == 6;
    let occupant = if backed { 1 } else { occupant };
    let [spot, narrow, edge] = [1, 2, 4].map(|one| fixed & one != 0);
    // The land of either side as x's.
    let theirs = (3..5).contains(&land);
    let land = land - 2 * u16::from(theirs);
    let taken = bit(7 - usize::from(theirs));
    let (active, mine) = (land == 2, occupant == 5);
    let cheap = active && bit(6 + usize::from(theirs));
    let unit = active && (1..4).contains(&occupant);
    let (small, tower) = (unit && occupant == 1, active && occupant == 4);
    let (guarded, near) = (bit(8), bit(9));
    // The level of the strongest enemy unit beside it.
    let foe = if active && near {
        usize::from(bit(13)) + 2 * usize::from(bit(15))
    } else {
        0
    };
    let planes = [
        (land == 0, 0),
        (active, 1),
        (land == 1, 2),
        (unit, 4 + usize::from(occupant)),
        (tower, 11),
        (mine, 13),
        (mine && taken, 26),
        (active && taken, 16),
        (land == 0 && bit(6), 18),
        (land == 0 && bit(7), 19),
        (unit && !small && taken, 20),
        (small && taken, 22),
        (tower && taken, 24),
        (guarded, 28),
        (guarded && near, 30),
        (active && near, 32),
        (active && bit(10), 33),
        (land == 0 && near && bit(10), 36),
        (land == 0 && near && !bit(10), 37),
        (land == 0 && !near && bit(10), 38),
        (active && thin > 0, 38 + usize::from(thin)),
        (small && bit(13) && !near, 45),
        (small && bit(14), 47),
        (unit && !small && bit(13) && !near, 49),
        (cheap, 51),
        (land == 0 && bit(11), 53),
        (land == 0 && bit(12), 54),
        (cheap && unit, 55),
        (cheap && tower, 57),
        (foe > 0, 57 + 2 * foe),
        (small && foe > 1, 65),
        (unit && occupant == 2 && foe == 3, 67),
        (tower && foe == 3, 69),
        (active && if small { backed } else { bit(14) }, 71),
        (land == 0 && bit(13), 73),
        (land == 0 && bit(14), 74),
        (active && narrow, 75),
        (land == 0 && narrow, 77),
        (active && edge, 78),
        (land == 0 && edge, 80),
        (unit && narrow, 81),
    ];
    let planes = planes.into_iter().filter(|plane| plane.0);
    let planes = planes.map(|(_, plane)| if theirs { EXCHANGED[plane] } else { plane });
    // A cell out of the map, which every cell is before its first kind, has none.
    planes
        .chain((spot && !mine && kind != VOID).then_some(15))
        .collect()
}

/// What the map says of each cell: 1 for a mine spot, 2 when at most two of its
/// neighbours are on the map, 4 when three are.
pub(super) fn fixed(state: &State) -> [u8; CELLS] {
    let map = state.map();
    let [.., three, four] = counts(map.valid);
    std::array::from_fn(|cell| {
        let on = |set: Bits| u8::from(set.test(cell));
        on(map.spots) + 2 * (1 - on(three)) + 4 * on(three.and_not(four))
    })
}

/// The cells of a position seen before.
#[derive(Clone, Copy)]
pub struct Cells {
    map: Bits,
    digits: Digits,
    /// Their kinds, then where the rows of these are.
    kinds: [[u16; CELLS]; 2],
}

/// A cell that changed, its kinds before and now, and where their rows are.
pub type Change = (usize, [u16; 2], [u16; 2]);

impl Cells {
    pub const NONE: Cells = Cells {
        map: Bits::EMPTY,
        digits: Digits([[0; DIGITS]; 3]),
        kinds: [[VOID; CELLS], [0; CELLS]],
    };

    /// How many are of another kind in a position of the same map whose digits
    /// are `new`. There once in the bot: an evaluation's code is already more than
    /// the processor keeps next to it.
    #[inline(never)]
    pub fn far(&self, new: &Digits) -> u32 {
        let changed = self.digits.0.iter().zip(&new.0).map(|(old, new)| {
            let pairs = old.iter().zip(new);
            pairs
                .fold(0, |all, (old, new)| all | (old ^ new))
                .count_ones()
        });
        changed.sum()
    }

    /// Makes these those of the position of `map` whose digits are `new`, from those
    /// of `last`, or their own when it is not given. `read` tells a cell's kind and
    /// where its row is; `changes` becomes those that changed. Whether the map is
    /// another one, of which every cell then changed: what was summed of the last
    /// one is of no use.
    #[inline(always)]
    fn become_those(
        &mut self,
        last: Option<&Cells>,
        (map, new): (Bits, &Digits),
        changes: &mut Vec<Change>,
        mut read: impl FnMut(usize, u32) -> (u16, u16),
    ) -> bool {
        changes.clear();
        let old = last.map_or(&self.digits, |last| &last.digits);
        let mut left = [0; 3];
        for ((left, old), new) in left.iter_mut().zip(&old.0).zip(&new.0) {
            let pairs = old.iter().zip(new);
            *left = pairs.fold(0, |all, (old, new)| all | (old ^ new));
        }
        if let Some(last) = last {
            (self.map, self.kinds) = (last.map, last.kinds);
        }
        let other = self.map != map;
        if other {
            (self.map, self.kinds) = (map, Cells::NONE.kinds);
            left = map.words();
        }
        self.digits = *new;
        let [kinds, places] = &mut self.kinds;
        for (limb, mut left) in left.into_iter().enumerate() {
            while left != 0 {
                let bit = left.trailing_zeros();
                left &= left - 1;
                let (kind, place) = read(limb, bit);
                let cell = limb * 48 + bit as usize;
                let old = replace(&mut kinds[cell], kind);
                let from = replace(&mut places[cell], place);
                changes.push((cell, [old, kind], [from, place]));
            }
        }
        other
    }

    /// Makes these those of `state`, whose digits are `new`, from those of `last`.
    pub fn follow(
        &mut self,
        last: &Cells,
        (state, new): (&State, &Digits),
        (nets, rows): (&Nets, &mut Rows),
        changes: &mut Vec<Change>,
    ) -> bool {
        // Seat 1 sees the map from the other corner.
        let turned = if state.to_act() == 1 { CELLS - 1 } else { 0 };
        let map = state.map().valid;
        self.become_those(Some(last), (map, new), changes, |limb, bit| {
            let mut digits = [0; 2];
            for (at, pair) in new.0[limb].as_chunks::<2>().0.iter().enumerate() {
                for (digits, word) in digits.iter_mut().zip(pair) {
                    *digits |= (word >> bit & 1) << at;
                }
            }
            let kind = (digits[0] | digits[1] << 8) as u16;
            let cell = turned.abs_diff(limb * 48 + bit as usize);
            (kind, rows.place(nets, cell, kind))
        })
    }

    /// Makes these those of `other`, a position of the same side to act, from those
    /// of `last` or their own.
    pub fn copy(&mut self, last: Option<&Cells>, other: &Cells, changes: &mut Vec<Change>) -> bool {
        self.become_those(last, (other.map, &other.digits), changes, |limb, bit| {
            let cell = limb * 48 + bit as usize;
            (other.kinds[0][cell], other.kinds[1][cell])
        })
    }
}

/// A weight for each unit, aligned so that SSE2 adds them straight from memory.
#[derive(Clone, Copy)]
#[repr(align(16))]
pub struct Half<const H: usize>(pub [i16; H]);

/// The weights of a cell of a kind for a network's units, then for their twins,
/// from each side that it sees, aligned on the processor's cache lines.
#[derive(Clone, Copy)]
#[repr(align(64))]
pub struct Row<const H: usize, const V: usize>(pub [[Half<H>; 2]; V]);

/// The rows made so far, of every network at once: a turn's search asks for some
/// thousands.
pub struct Rows {
    /// The key of a row and its place in the networks' rows, at the first free
    /// entry from the one the key gives; a key of 0 for a free entry. Their number
    /// is a power of two, at least twice that of the rows.
    places: Vec<(u32, u32)>,
    /// Kinds of each cell asked for before, by three bits of a mix of each, times
    /// 65536, with their rows' places: most are found here, next to the processor.
    recent: Vec<[u32; 8]>,
    /// The map and the mine spots that they are made for, and what it says of each cell.
    map: [Bits; 2],
    fixed: [u8; CELLS],
    /// For each kind and what the map says of the cell, where its factors are, from 1,
    /// then those, which hold for any map: a game meets far fewer than rows.
    kinds: Vec<u16>,
    factors: Vec<(Factors<WIDE, { VIEWS[0] }>, Factors<HIDDEN, { VIEWS[1] }>)>,
    /// Those of the wide network. The first is that of a cell out of the map.
    pub wide: Vec<Row<WIDE, { VIEWS[0] }>>,
    pub small: Vec<Row<HIDDEN, { VIEWS[1] }>>,
}

/// Room for as many rows as 16 bits can name, since growing takes 8 ms or more, and
/// the one of a cell out of the map.
fn first<const H: usize, const V: usize>() -> Vec<Row<H, V>> {
    let mut rows = Vec::with_capacity(1 << 16);
    rows.push(Row([[Half([0; H]); 2]; V]));
    rows
}

impl Rows {
    pub fn new() -> Rows {
        Rows {
            places: vec![(0, 0); 1 << 14],
            recent: vec![[u32::from(VOID) << 16; 8]; CELLS],
            map: [Bits::EMPTY; 2],
            fixed: [0; CELLS],
            kinds: vec![0; 8 << 16],
            factors: Vec::with_capacity(1 << 13),
            wide: first(),
            small: first(),
        }
    }

    /// Makes these the rows for the map of `state`; whether those so far were
    /// forgotten, and with them every position whose cells name their places. They
    /// are for another map, and when a place of 16 bits could soon name no more: a
    /// game asks for some 1,000 a turn, so after 65 turns (E229).
    pub fn on(&mut self, state: &State) -> bool {
        let map = [state.map().valid, state.map().spots];
        let other = self.map != map || self.wide.len() > 65_000;
        if other {
            let (mut wide, mut small) = (take(&mut self.wide), take(&mut self.small));
            wide.truncate(1);
            small.truncate(1);
            let (kinds, factors) = (take(&mut self.kinds), take(&mut self.factors));
            *self = Rows {
                map,
                fixed: fixed(state),
                wide,
                small,
                kinds,
                factors,
                ..Rows::new()
            };
        }
        other
    }

    /// The entry of `key`, or the free one where it goes.
    #[inline(always)]
    fn entry(&self, key: u32) -> usize {
        let last = self.places.len() - 1;
        let mut at = key.wrapping_mul(0x9e37_79b1) as usize >> 12;
        while ![0, key].contains(&self.places[at & last].0) {
            at += 1;
        }
        at & last
    }

    /// Where the row of a cell of this kind is.
    #[inline(always)]
    fn place(&mut self, nets: &Nets, cell: usize, kind: u16) -> u16 {
        let at = usize::from(kind.wrapping_mul(0x9e37) >> 10 & 7);
        let recent = self.recent[cell][at];
        if recent >> 16 == u32::from(kind) {
            return recent as u16;
        }
        let key = (cell as u32 + 1) << 16 | u32::from(kind);
        let (known, mut place) = self.places[self.entry(key)];
        if known != key {
            place = self.add(nets, key);
        }
        self.recent[cell][at] = u32::from(kind) << 16 | place;
        place as u16
    }

    #[cold]
    fn add(&mut self, (wide, small): &Nets, key: u32) -> u32 {
        if 2 * self.wide.len() >= self.places.len() {
            let more = vec![(0, 0); 2 * self.places.len()];
            for entry in replace(&mut self.places, more) {
                let at = self.entry(entry.0);
                self.places[at] = entry;
            }
        }
        let (at, place) = (self.entry(key), self.wide.len() as u32);
        self.places[at] = (key, place);
        let (cell, kind) = ((key >> 16) as usize - 1, key as u16);
        let fixed = self.fixed[cell];
        let known = &mut self.kinds[usize::from(kind) << 3 | usize::from(fixed)];
        if *known == 0 {
            let planes = on(kind, fixed);
            let factors = (wide.factors(&planes), small.factors(&planes));
            self.factors.push(factors);
            *known = self.factors.len() as u16;
        }
        let factors = &self.factors[usize::from(*known) - 1];
        self.wide.push(wide.row(cell, &factors.0));
        self.small.push(small.row(cell, &factors.1));
        place
    }
}
