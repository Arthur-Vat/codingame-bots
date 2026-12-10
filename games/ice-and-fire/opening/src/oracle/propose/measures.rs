//! What a position says about the opening, from `me`'s side: the centre of the
//! board, the holes, the flanks and the Voronoi share.

use ice_and_fire_engine::map::MapData;
use ice_and_fire_engine::{Bits, State, CELLS, SIZE};

/// The fewest steps over the cells of `valid` from `from` to each cell,
/// `u8::MAX` where there is no path.
pub(super) fn steps(valid: Bits, from: Bits) -> [u8; CELLS] {
    let mut dist = [u8::MAX; CELLS];
    let mut frontier = from & valid;
    let mut seen = frontier;
    let mut d = 0u8;
    while !frontier.is_empty() {
        for cell in frontier.iter() {
            dist[cell] = d;
        }
        let next = (frontier.neighbours() & valid).and_not(seen);
        seen |= next;
        frontier = next;
        d = d.saturating_add(1);
    }
    dist
}

/// The non-void cells nearest to the middle of the board, (5.5, 5.5), by
/// Euclidean distance: all the cells at the least distance (four cells on a
/// map with no void near the middle).
pub fn centre_set(map: &MapData) -> Bits {
    let middle = SIZE as i64 - 1;
    // Twice the distance's square, in integers.
    let far = |cell: usize| {
        let dx = 2 * (cell % SIZE) as i64 - middle;
        let dy = 2 * (cell / SIZE) as i64 - middle;
        dx * dx + dy * dy
    };
    let least = map.valid.iter().map(far).min().unwrap_or(0);
    let mut set = Bits::EMPTY;
    for cell in map.valid.iter().filter(|&c| far(c) == least) {
        set.set(cell);
    }
    set
}

/// Every cell's steps to the centre set of a map.
pub(super) struct Centre {
    pub dist: [u8; CELLS],
}

impl Centre {
    pub fn new(map: &MapData) -> Centre {
        let set = centre_set(map);
        Centre {
            dist: steps(map.valid, set),
        }
    }

    /// The fewest steps from a cell of `land` to the centre set.
    pub fn land_steps(&self, land: Bits) -> u32 {
        land.iter()
            .map(|c| u32::from(self.dist[c]))
            .min()
            .unwrap_or(u32::from(u8::MAX))
    }
}

/// The fewest steps over non-void cells from `me`'s active land to the centre
/// set: 0 when the land holds a cell of it.
pub fn centre_steps(state: &State, me: usize) -> u32 {
    Centre::new(state.map()).land_steps(state.active(me))
}

/// The number of hole cells (R2 of the area bank): a hole is a connected
/// group of neutral non-void cells none of which has a neighbour that is
/// neither `me`'s nor void, so that only `me`'s land reaches it. A group
/// that touches the enemy's land, or is joined to one that does, is not a
/// hole.
pub fn holes(state: &State, me: usize) -> u32 {
    let valid = state.map().valid;
    let neutral = valid.and_not(state.owned(0) | state.owned(1));
    let mut left = neutral;
    let mut count = 0;
    while let Some(first) = left.iter().next() {
        let mut group = Bits::cell(first);
        loop {
            let next = (group | group.neighbours()) & neutral;
            if next == group {
                break;
            }
            group = next;
        }
        left = left.and_not(group);
        let border = (group.neighbours() & valid).and_not(group);
        if border.and_not(state.owned(me)).is_empty() {
            count += group.count();
        }
    }
    count
}

/// The cells of the two flanks (R4), the non-void cells with `x - y <= -4`
/// and those with `x - y >= 4`.
pub fn flank_cells(map: &MapData) -> [Bits; 2] {
    let mut flanks = [Bits::EMPTY; 2];
    for cell in map.valid.iter() {
        let diff = (cell % SIZE) as i64 - (cell / SIZE) as i64;
        if diff <= -4 {
            flanks[0].set(cell);
        } else if diff >= 4 {
            flanks[1].set(cell);
        }
    }
    flanks
}

/// The flanks `me` holds: those with an active cell of `me`.
pub fn flanks_held(state: &State, me: usize) -> u32 {
    let active = state.active(me);
    flank_cells(state.map())
        .iter()
        .filter(|f| !(**f & active).is_empty())
        .count() as u32
}

/// For each flank, the fewest steps over non-void cells from `me`'s active
/// land to it (0 when held), `None` when no path leads there.
pub fn flank_steps(state: &State, me: usize) -> [Option<u32>; 2] {
    let dist = steps(state.map().valid, state.active(me));
    flank_cells(state.map()).map(|f| {
        f.iter()
            .map(|c| dist[c])
            .filter(|&d| d != u8::MAX)
            .min()
            .map(u32::from)
    })
}

/// Twice the number of non-void cells nearer (steps over non-void cells) to
/// `mine` than to `theirs`, a tie counting half: the count in halves, so that
/// it stays whole. A cell neither reaches is not counted.
pub fn voronoi(valid: Bits, mine: Bits, theirs: Bits) -> u32 {
    let (mut a, mut b) = (mine & valid, theirs & valid);
    let (mut fa, mut fb) = (a, b);
    let mut decided = a | b;
    let mut halves = 2 * a.and_not(b).count() + (a & b).count();
    loop {
        let na = (fa.neighbours() & valid).and_not(a);
        let nb = (fb.neighbours() & valid).and_not(b);
        if na.is_empty() {
            // Nothing more is ours: the rest is theirs or out of reach.
            return halves;
        }
        let (ca, cb) = (na.and_not(decided), nb.and_not(decided));
        halves += 2 * ca.and_not(cb).count() + (ca & cb).count();
        a |= na;
        b |= nb;
        fa = na;
        fb = nb;
        decided |= na | nb;
    }
}
