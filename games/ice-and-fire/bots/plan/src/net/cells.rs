//! The cells of a position as the networks read them (E227): each is of one
//! kind, all that they see of it, found from a few bitboards. From one position
//! to the next, a network adds the row of the new kind of each cell that
//! changed and takes off that of the old one; the rows are made once, from the
//! weights of the bitboards that a cell of the kind is on ([`on`]).

use ice_and_fire_engine::{Bits, State, CELLS};

use super::{Nets, EXCHANGED, HIDDEN, VIEWS, WIDE};

/// The binary digits of a kind.
const DIGITS: usize = 16;
/// The words of the bitboards of each digit, by limb and then in pairs, a low
/// digit then the one 8 above: the compiler takes both at once, straight from
/// memory since they are aligned.
#[derive(Clone, Copy)]
#[repr(align(16))]
pub struct Digits([[u64; DIGITS]; 3]);
/// The kind of a cell out of the map.
const VOID: u16 = 7 << 3;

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
/// - Three: the occupant, a unit's level, 4 for a tower, 5 for a mine.
/// - Three: the land, 0 for a free cell, 1 for x's, 2 where it is active, 3 and
///   4 for y's.
/// - Two: whether x, then y, can take it.
/// - One: whether a tower guards it, for the side whose active land it is.
/// - Two: whether one, then two of its neighbours or more are the other side's;
///   of a free cell, whether one is x's, then y's.
/// - Two, of active land: 1 with less than two active neighbours of its side,
///   2 with two, 0 with three, 3 with four.
/// - One: whether it holds an active unit with nothing to take next to it.
/// - One: whether it holds an active unit of level 1 next to one of its side.
/// - One: whether it is a mine spot.
pub fn digits(state: &State, [rx, ry]: [Bits; 2]) -> Digits {
    let x = state.to_act();
    let valid = state.map().valid;
    let [one, two, three] = [1, 2, 3].map(|level| state.units_of_level(level));
    let (towers, mines) = (state.towers(), state.mines());
    let free = valid.and_not(state.owned(x) | state.owned(1 - x));
    // Of each side: its land, its active land, then the last seven digits.
    let of = |side: usize| {
        let (own, active) = (state.owned(side), state.active(side));
        let units = state.units(side);
        let towers = towers & active;
        let near = counts(state.owned(1 - side));
        let [_, two, three, four] = counts(active);
        let open = valid.and_not(own).neighbours();
        [
            own,
            active,
            active & (towers | towers.neighbours()),
            active & near[0],
            active & near[1],
            active.and_not(two) | (active & four),
            (active & two).and_not(three) | (active & four),
            (units & active).and_not(open),
            units & active & one & units.neighbours(),
        ]
    };
    let ([ox, ax, x @ ..], [oy, ay, y @ ..]) = (of(x), of(1 - x));
    let cut = oy.and_not(ay);
    let mut digits = [Bits::EMPTY; DIGITS];
    digits[..8].copy_from_slice(&[
        one | three | mines,
        two | three,
        towers | mines,
        ox.and_not(ax) | cut,
        ax | cut,
        ay,
        rx,
        ry,
    ]);
    for (digit, (x, y)) in digits[8..].iter_mut().zip(x.into_iter().zip(y)) {
        *digit = x | y;
    }
    digits[15] = state.map().spots;
    digits[9] |= free & ox.neighbours();
    digits[10] |= free & oy.neighbours();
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
/// nothing to take next to them, and those side by side.
pub fn on(kind: u16) -> Vec<usize> {
    let bit = |at: usize| kind >> at & 1 != 0;
    let (occupant, land, thin) = (kind & 7, kind >> 3 & 7, kind >> 11 & 3);
    // The land of either side as x's.
    let theirs = (3..5).contains(&land);
    let land = land - 2 * u16::from(theirs);
    let taken = bit(7 - usize::from(theirs));
    let (active, mine) = (land == 2, occupant == 5);
    let unit = active && (1..4).contains(&occupant);
    let (small, tower) = (unit && occupant == 1, active && occupant == 4);
    let (guarded, near) = (bit(8), bit(9));
    let planes = [
        (land == 0, 0),
        (active, 1),
        (land == 1, 2),
        (unit, 4 + usize::from(occupant)),
        (tower, 11),
        (mine, 13),
        (active && taken, 16),
        (land == 0 && bit(6), 18),
        (land == 0 && bit(7), 19),
        (unit && !small && taken, 20),
        (small && taken, 22),
        (tower && taken, 24),
        (mine && taken, 26),
        (guarded, 28),
        (guarded && near, 30),
        (active && near, 32),
        (active && bit(10), 33),
        (land == 0 && near && bit(10), 36),
        (land == 0 && near && !bit(10), 37),
        (land == 0 && !near && bit(10), 38),
        (active && thin > 0, 38 + usize::from(thin)),
        (small && bit(13), 45),
        (bit(14), 47),
        (unit && !small && bit(13), 49),
    ];
    let planes = planes.into_iter().filter(|plane| plane.0);
    let planes = planes.map(|(_, plane)| if theirs { EXCHANGED[plane] } else { plane });
    planes.chain((bit(15) && !mine).then_some(15)).collect()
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

    /// The cells of another kind in a position of `map` whose digits are `new`, and
    /// whether that is another map, of which all cells are: what was summed of
    /// this one is then of no use.
    #[inline(always)]
    fn differ(&self, map: Bits, new: &Digits) -> ([u64; 3], bool) {
        let mut left = map.words();
        let other = self.map != map;
        if !other {
            for ((left, old), new) in left.iter_mut().zip(&self.digits.0).zip(&new.0) {
                let pairs = old.iter().zip(new);
                *left = pairs.fold(0, |all, (old, new)| all | (old ^ new));
            }
        }
        (left, other)
    }

    /// Makes these those of `state`, whose digits are `new`, from those of `last`;
    /// `changes` becomes those that changed. Whether the map is another one.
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
        let (left, other) = last.differ(map, new);
        let kinds = if other { Cells::NONE.kinds } else { last.kinds };
        (self.map, self.digits, self.kinds) = (map, *new, kinds);
        let [kinds, places] = &mut self.kinds;
        changes.clear();
        for (limb, mut left) in left.into_iter().enumerate() {
            while left != 0 {
                let bit = left.trailing_zeros();
                left &= left - 1;
                let mut digits = [0; 2];
                for (at, pair) in new.0[limb].as_chunks::<2>().0.iter().enumerate() {
                    for (digits, word) in digits.iter_mut().zip(pair) {
                        *digits |= (word >> bit & 1) << at;
                    }
                }
                let kind = (digits[0] | digits[1] << 8) as u16;
                let cell = limb * 48 + bit as usize;
                let place = rows.place(nets, turned.abs_diff(cell), kind);
                let old = std::mem::replace(&mut kinds[cell], kind);
                let from = std::mem::replace(&mut places[cell], place);
                changes.push((cell, [old, kind], [from, place]));
            }
        }
        other
    }

    /// `changes` becomes those that differ in `new`, a position of the same side to
    /// act. Whether its map is another one.
    pub fn apart(&self, new: &Cells, changes: &mut Vec<Change>) -> bool {
        let (left, other) = self.differ(new.map, &new.digits);
        let old = if other { &Cells::NONE } else { self };
        changes.clear();
        for (limb, mut left) in left.into_iter().enumerate() {
            while left != 0 {
                let cell = limb * 48 + left.trailing_zeros() as usize;
                left &= left - 1;
                let of = |k: usize| [old.kinds[k][cell], new.kinds[k][cell]];
                changes.push((cell, of(0), of(1)));
            }
        }
        other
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
    /// Those of the wide network. The first is that of a cell out of the map.
    pub wide: Vec<Row<WIDE, { VIEWS[0] }>>,
    pub small: Vec<Row<HIDDEN, { VIEWS[1] }>>,
    /// What each adds to the gap between the networks, as this turn's search
    /// learns it ([`Rows::drift`]).
    gaps: Vec<f32>,
}

/// Room for more rows than a game was seen to ask for (11,179, E227), since growing
/// takes 8 ms or more, and the one of a cell out of the map.
fn first<const H: usize, const V: usize>() -> Vec<Row<H, V>> {
    let mut rows = Vec::with_capacity(1 << 15);
    rows.push(Row([[Half([0; H]); 2]; V]));
    rows
}

impl Rows {
    pub fn new() -> Rows {
        Rows {
            places: vec![(0, 0); 1 << 14],
            recent: vec![[u32::from(VOID) << 16; 8]; CELLS],
            wide: first(),
            small: first(),
            gaps: vec![0.0],
        }
    }

    /// Forgets what the search learned of the gap.
    pub fn forget(&mut self) {
        self.gaps.fill(0.0);
    }

    /// How much the cells in `changes` move the gap between the networks.
    #[inline(always)]
    pub fn drift(&self, changes: &[Change]) -> f32 {
        let of = |&(_, _, [from, to]): &Change| {
            self.gaps[usize::from(to)] - self.gaps[usize::from(from)]
        };
        changes.iter().map(of).sum()
    }

    /// Learns that they moved it by `error` more than that: each kind takes an even
    /// share of half of it.
    pub fn learn(&mut self, changes: &[Change], error: f32) {
        let share = error / (4 * changes.len().max(1)) as f32;
        for (_, _, [from, to]) in changes {
            self.gaps[usize::from(*to)] += share;
            self.gaps[usize::from(*from)] -= share;
        }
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
            for entry in std::mem::replace(&mut self.places, more) {
                let at = self.entry(entry.0);
                self.places[at] = entry;
            }
        }
        // A place is of 16 bits: past them, which no game comes near, a kind counts
        // for nothing rather than for another.
        if self.wide.len() >> 16 != 0 {
            return 0;
        }
        let (at, place) = (self.entry(key), self.wide.len() as u32);
        self.places[at] = (key, place);
        let (cell, kind) = ((key >> 16) as usize - 1, key as u16);
        self.wide.push(wide.row(cell, kind));
        self.small.push(small.row(cell, kind));
        self.gaps.push(0.0);
        place
    }
}
