//! A learned evaluation (prototype: weights read from the file CG_NET): a
//! small network over bitboards of the position seen from the side to act.

use std::cell::RefCell;
use std::sync::OnceLock;

use ice_and_fire_engine::{Bits, State, CELLS, HQ};

const GLOBALS: usize = 11;
/// The hidden units and the dense layer's.
pub const H: usize = 64;
pub const D: usize = 32;
/// The last 8, `closer` and `ring`, are of some nets only.
pub const PLANES: usize = 59;
const PLAIN: usize = 51;
/// 1 in the accumulator's fixed point.
const ONE: f32 = 128.0;

pub struct Net {
    /// Whether it reads `far`.
    far: bool,
    ev: bool,
    e: [f32; 8],
    bias: [f32; 8],
    gw: [[f32; H]; GLOBALS],
    hb: [f32; H],
    /// The weights of each plane's cells, for red to act.
    w: Vec<[i16; H]>,
    /// By bucket of game turns: the dense weights, their bases, the second
    /// dense layer's (none when `second` is false) and the output's.
    d0: Vec<Vec<[f32; D]>>,
    b0: Vec<[f32; D]>,
    d2: Vec<[[f32; D]; D]>,
    b2: Vec<[f32; D]>,
    d1: Vec<[f32; D]>,
    second: bool,
    act: usize,
    id: usize,
    /// The nets whose scores are averaged with this one's (`a.net+b.net`), and this one's place among them.
    others: Vec<Net>,
    place: usize,
}

fn load(path: &str) -> Net {
    let mut names = path.split('+');
    let first = names.next().expect("a net");
    let mut net = load_one(first);
    let dir = std::path::Path::new(first).parent().expect("dir").to_path_buf();
    net.others = names.map(|n| load_one(dir.join(n).to_str().expect("path"))).collect();
    for (i, other) in net.others.iter_mut().enumerate() {
        other.place = i + 1;
    }
    assert!(net.others.len() < MOST);
    net
}

/// The most nets averaged.
const MOST: usize = 8;

fn load_one(path: &str) -> Net {
    let bytes = std::fs::read(path).expect("CG_NET");
    let mut f = bytes
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let mut take = |n: usize| -> Vec<f32> { (0..n).map(|_| f.next().expect("short net")).collect() };
    let head = take(7);
    let (act, buckets, second) = (head[4] as usize, head[5] as usize, head[6] as usize);
    let width = if act == 3 { 2 * H } else { H } + GLOBALS;
    assert_eq!((head[0] as usize, head[1] as usize), (H, D), "the net's shape");
    let e = take(8);
    let bias = take(8);
    let gw = take(GLOBALS * H);
    let hb = take(H);
    // What is left after the weights of the planes gives their number.
    let dense = buckets * ((width + 1) * D + if second > 0 { (D + 1) * second + second } else { D });
    let planes = (bytes.len() / 4 - 7 - 16 - GLOBALS * H - H - dense) / (CELLS * H);
    assert!(planes == PLAIN || planes == PLAIN + 2 || planes == PLANES, "{planes} planes");
    let mut w = take(planes * CELLS * H);
    w.resize(PLANES * CELLS * H, 0.0);
    let mut row = |n: usize| -> [f32; D] {
        let v = take(n);
        std::array::from_fn(|i| v.get(i).copied().unwrap_or(0.0))
    };
    let d0 = (0..buckets).map(|_| (0..width).map(|_| row(D)).collect()).collect();
    let b0 = (0..buckets).map(|_| row(D)).collect();
    let (mut d2, mut b2) = (Vec::new(), Vec::new());
    if second > 0 {
        for _ in 0..buckets {
            d2.push(std::array::from_fn(|_| row(second)));
        }
        b2 = (0..buckets).map(|_| row(second)).collect();
    }
    let d1 = (0..buckets).map(|_| row(if second > 0 { second } else { D })).collect();
    static ID: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);
    Net {
        far: planes > PLAIN,
        ev: head[2] != 0.0,
        e: std::array::from_fn(|i| if head[2] != 0.0 { e[i] } else { head[3] }),
        bias: std::array::from_fn(|i| bias[i]),
        gw: std::array::from_fn(|k| std::array::from_fn(|i| gw[k * H + i])),
        hb: std::array::from_fn(|i| hb[i]),
        w: (0..PLANES * ORBITS)
            .map(|i| {
                let cell = (0..CELLS).find(|&c| ORBIT[c] as usize == i % ORBITS).unwrap();
                &w[(i / ORBITS * CELLS + cell) * H..][..H]
            })
            .map(|r| std::array::from_fn(|i| (r[i] * ONE).round().clamp(-30000.0, 30000.0) as i16))
            .collect(),
        d0,
        b0,
        d2,
        b2,
        d1,
        second: second > 0,
        act,
        id: ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        others: Vec::new(),
        place: 0,
    }
}

/// The accumulator of the last position seen, for each side to act.
struct Last {
    id: usize,
    planes: [Bits; PLANES],
    acc: [i16; H],
}

/// Accumulators kept: for each side to act, one a reply of the memory (its
/// leaves differ by our plan's changes alone) and one for the other leaves.
const SLOTS: usize = 2 * 16 * MOST;

/// The orbit of each cell under the transposition.
const ORBIT: [u8; CELLS] = {
    let mut orbit = [0; CELLS];
    let (mut y, mut next) = (0, 0);
    while y < 12 {
        let mut x = y;
        while x < 12 {
            orbit[y * 12 + x] = next;
            orbit[x * 12 + y] = next;
            next += 1;
            x += 1;
        }
        y += 1;
    }
    orbit
};
const ORBITS: usize = 78;

thread_local! {
    /// The slot of the next leaves, below 16.
    pub static AT: std::cell::Cell<usize> = const { std::cell::Cell::new(15) };
    pub static TOP: std::cell::Cell<u16> = const { std::cell::Cell::new(0) };
    pub static BITS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static LAST: RefCell<[Last; SLOTS]> = const {
        RefCell::new([const { Last { id: 0, planes: [Bits::EMPTY; PLANES], acc: [0; H] } }; SLOTS])
    };
}

/// The cells with at least 1, 2, 3 and 4 neighbours in `set`.
fn counts(set: Bits) -> [Bits; 4] {
    let (n, s) = (set.shift_up(), set.shift_down());
    let (e, w) = (set.shift_left(), set.shift_right());
    let (a, b) = (n | s, n & s);
    let (c, d) = (e | w, e & w);
    [a | c, b | d | (a & c), (b & c) | (a & d), b & d]
}

/// The planes, in the order of train.py's `bitplanes`.
/// Steps over the map from each side's active land: the cells a side does not
/// own and is closer to, then those 2, 3 and 4 or 5 steps from it.
pub fn far(state: &State) -> [Bits; 8] {
    let x = state.to_act();
    let valid = state.map().valid;
    let grow = |r: Bits| (r | r.neighbours()) & valid;
    let mut reached = [state.active(x), state.active(1 - x)];
    let mut closer = [reached[0], reached[1]];
    let mut rings = [[Bits::EMPTY; 3]; 2];
    for step in 1.. {
        if step > 5 && valid.and_not(reached[0] | reached[1]).is_empty() || step > 30 {
            break;
        }
        let next = [grow(reached[0]), grow(reached[1])];
        for side in 0..2 {
            closer[side] = closer[side] | next[side].and_not(next[1 - side]);
            if (2..=5).contains(&step) {
                let ring = &mut rings[side][(step - 2).min(2)];
                *ring = *ring | next[side].and_not(reached[side]);
            }
        }
        reached = next;
    }
    let [a, b] = [closer[0].and_not(state.owned(x)), closer[1].and_not(state.owned(1 - x))];
    let [[c, d, e], [f, g, h]] = rings;
    [a, b, c, d, e, f, g, h]
}

fn planes(state: &State, reaches: [Bits; 2], with_far: bool) -> [Bits; PLANES] {
    let x = state.to_act();
    let y = 1 - x;
    let (valid, spots) = (state.map().valid, state.map().spots);
    let (ox, oy, ax, ay) = (state.owned(x), state.owned(y), state.active(x), state.active(y));
    let n = valid.and_not(ox | oy);
    let levels = [state.units_of_level(1), state.units_of_level(2), state.units_of_level(3)];
    let (ux, uy) = (state.units(x) & ax, state.units(y) & ay);
    let [x1, x2, x3] = [ux & levels[0], ux & levels[1], ux & levels[2]];
    let [y1, y2, y3] = [uy & levels[0], uy & levels[1], uy & levels[2]];
    let (tw, mi) = (state.towers(), state.mines());
    let (tx, ty, mx, my) = (tw & ax, tw & ay, mi & ox, mi & oy);
    let [rx, ry] = reaches;
    let (gx, gy) = (ax & (tx | tx.neighbours()), ay & (ty | ty.neighbours()));
    let (fx, fy) = (counts(ox), counts(oy));
    let (axn, ayn) = (counts(ax), counts(ay));
    let (freex, freey) = (valid.and_not(ox).neighbours(), valid.and_not(oy).neighbours());
    let (sx, sy) = (x2 | x3, y2 | y3);
    let [f0, f1, f2, f3, f4, f5, f6, f7] = if with_far { far(state) } else { [Bits::EMPTY; 8] };
    [
        n, ax, ox.and_not(ax), ay, oy.and_not(ay),
        x1, x2, x3, y1, y2, y3,
        tx, ty, mx, my, spots.and_not(mi),
        ry & ax, rx & ay, rx & n, ry & n,
        ry & sx, rx & sy, ry & x1, rx & y1, ry & tx, rx & ty, ry & mx, rx & my,
        gx, gy, gx & fy[0], gy & fx[0],
        ax & fy[0], ax & fy[1], ay & fx[0], ay & fx[1],
        n & fx[0] & fy[0], (n & fx[0]).and_not(fy[0]), (n & fy[0]).and_not(fx[0]),
        ax.and_not(axn[1]), (ax & axn[1]).and_not(axn[2]), ax & axn[3],
        ay.and_not(ayn[1]), (ay & ayn[1]).and_not(ayn[2]), ay & ayn[3],
        x1.and_not(freex), y1.and_not(freey),
        x1 & state.units(x).neighbours(), y1 & state.units(y).neighbours(),
        sx.and_not(freex), sy.and_not(freey),
        f0, f1, f2, f3, f4, f5, f6, f7,
    ]
}

/// What the net reads besides the bitboards, in train.py's order.
fn globals(state: &State, margins: [i64; 2], reaches: [Bits; 2]) -> [f32; GLOBALS] {
    let x = state.to_act();
    let cut = |side: usize, reach: Bits| {
        crate::eval::exposed_cut(
            state.active(side),
            HQ[side],
            reach & state.active(side),
            crate::eval::CutUnits::of(state, side),
        )
        .min(80) as f32
            / 20.0
    };
    [
        state.gold(x).clamp(0, 120) as f32 / 20.0,
        state.gold(1 - x).clamp(0, 120) as f32 / 20.0,
        state.income(x) as f32 / 10.0,
        state.income(1 - x) as f32 / 10.0,
        state.game_turn().min(30) as f32 / 10.0,
        x as f32,
        1.0,
        margins[0].clamp(-200, 100) as f32 / 50.0,
        margins[1].clamp(-200, 100) as f32 / 50.0,
        cut(x, reaches[1]),
        cut(1 - x, reaches[0]),
    ]
}

thread_local! {
    static CURRENT: std::cell::Cell<Option<&'static Net>> = const { std::cell::Cell::new(None) };
    static ASKED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Plays with `net` on this thread from now on.
#[allow(dead_code)]
pub fn set(net: Option<&'static Net>) {
    ASKED.with(|a| a.set(true));
    CURRENT.with(|c| c.set(net));
}

/// The net in the file `path`, kept for good; none for `-`.
#[allow(dead_code)]
pub fn open(path: &str) -> Option<&'static Net> {
    (path != "-").then(|| &*Box::leak(Box::new(load(path))))
}

pub fn get() -> Option<&'static Net> {
    if !ASKED.with(|a| a.get()) {
        static NET: OnceLock<Option<Net>> = OnceLock::new();
        set(NET.get_or_init(|| std::env::var("CG_NET").ok().map(|p| load(&p))).as_ref());
    }
    CURRENT.with(|c| c.get())
}

fn lerp(t: &[f32; 8], turn: u32) -> f32 {
    let ph = ((turn as f32 - 4.0) / 2.0).clamp(0.0, 6.999);
    let i = ph as usize;
    let f = ph - i as f32;
    t[i] * (1.0 - f) + t[i + 1] * f
}

impl Net {
    /// The net's part, in the hand-made evaluation's points, for the side to
    /// act of `state`, the start of its turn, from both sides' margins and
    /// reaches (the side to act first).
    pub fn points(&self, state: &State, margins: [i64; 2], reaches: [Bits; 2]) -> i64 {
        self.points_and_spread(state, margins, reaches).0
    }

    /// [`Net::points`], and how far the averaged nets are from their mean, on average.
    pub fn points_and_spread(&self, state: &State, margins: [i64; 2], reaches: [Bits; 2]) -> (i64, i64) {
        let turn = state.game_turn();
        let logit = self.logit(state, margins, reaches) + lerp(&self.bias, turn);
        let mut points = logit * 100.0 / lerp(&self.e, turn).max(0.5);
        let mut spread = 0.0;
        if !self.others.is_empty() {
            let mut each = [points; MOST];
            for (i, net) in self.others.iter().enumerate() {
                let logit = net.logit(state, margins, reaches) + lerp(&net.bias, turn);
                each[i + 1] = logit * 100.0 / lerp(&net.e, turn).max(0.5);
                points += each[i + 1];
            }
            let n = 1 + self.others.len();
            points /= n as f32;
            spread = each[..n].iter().map(|x| (x - points).abs()).sum::<f32>() / n as f32;
        }
        let whole = |x: f32| (x * crate::search::knob(35) as f32).round() as i64;
        (whole(points), whole(spread))
    }

    pub fn logit(&self, state: &State, margins: [i64; 2], reaches: [Bits; 2]) -> f32 {
        let g = globals(state, margins, reaches);
        let new = planes(state, reaches, self.far);
        let me = state.to_act();
        let turned = |cell: usize| ORBIT[if me == 0 { cell } else { CELLS - 1 - cell }] as usize;
        let acc = LAST.with(|last| {
            let last = &mut last.borrow_mut()[self.place * 32 + AT.with(|a| a.get()) * 2 + me];
            if last.id != self.id {
                *last = Last { id: self.id, planes: [Bits::EMPTY; PLANES], acc: [0; H] };
            }
            for (p, (old, new)) in last.planes.iter_mut().zip(&new).enumerate() {
                if old == new {
                    continue;
                }

                BITS.with(|b| b.set(b.get() + u64::from((new.and_not(*old) | old.and_not(*new)).count())));
                for cell in new.and_not(*old).iter() {
                    let row = &self.w[p * ORBITS + turned(cell)];
                    for (a, w) in last.acc.iter_mut().zip(row) {
                        *a = a.wrapping_add(*w);
                    }
                }
                for cell in old.and_not(*new).iter() {
                    let row = &self.w[p * ORBITS + turned(cell)];
                    for (a, w) in last.acc.iter_mut().zip(row) {
                        *a = a.wrapping_sub(*w);
                    }
                }
                *old = *new;
            }
            let m = last.acc.iter().map(|a| a.unsigned_abs()).max().unwrap_or(0);
            TOP.with(|t| t.set(t.get().max(m)));
            last.acc
        });
        let mut hidden = self.hb;
        for (h, a) in hidden.iter_mut().zip(&acc) {
            *h += f32::from(*a) * (1.0 / ONE);
        }
        for (v, row) in g.iter().zip(&self.gw) {
            for (h, w) in hidden.iter_mut().zip(row) {
                *h += v * w;
            }
        }
        let edges: &[u32] = match self.d1.len() {
            1 => &[],
            2 => &[12],
            3 => &[10, 15],
            4 => &[9, 12, 17],
            _ => &[8, 10, 12, 15, 20],
        };
        let k = edges.iter().filter(|e| state.game_turn() >= **e).count();
        let mut dense = self.b0[k];
        let table = &self.d0[k];
        let mut add = |v: f32, row: &[f32; D]| {
            // A silent unit adds nothing.
            if v != 0.0 {
                for (o, w) in dense.iter_mut().zip(row) {
                    *o += v * w;
                }
            }
        };
        let on = hidden.map(|v| v.clamp(0.0, 1.0));
        match self.act {
            0 => on.iter().zip(table).for_each(|(v, row)| add(*v, row)),
            1 => on.iter().zip(table).for_each(|(v, row)| add(v * v, row)),
            2 => {
                for i in 0..H / 2 {
                    add(on[i] * on[H / 2 + i], &table[i]);
                    add(on[i], &table[H / 2 + i]);
                }
            }
            _ => {
                on.iter().zip(table).for_each(|(v, row)| add(*v, row));
                on.iter().zip(&table[H..]).for_each(|(v, row)| add(v * v, row));
            }
        }
        g.iter().zip(&table[table.len() - GLOBALS..]).for_each(|(v, row)| add(*v, row));
        if self.second {
            let mut next = self.b2[k];
            for (v, row) in dense.iter().zip(&self.d2[k]) {
                if *v > 0.0 {
                    for (o, w) in next.iter_mut().zip(row) {
                        *o += v * w;
                    }
                }
            }
            dense = next;
        }
        dense.iter().zip(&self.d1[k]).map(|(o, w)| o.max(0.0) * w).sum()
    }
}

/// The margins and the reaches of the side to act, then of the other.
fn both(state: &State) -> ([i64; 2], [Bits; 2]) {
    use crate::eval::{movers_from, MARGIN_MOVER_LEVEL};
    let of = |seat: usize| {
        ice_and_fire_tactics::eval::margin_and_reach(
            state,
            seat,
            movers_from(state, seat, MARGIN_MOVER_LEVEL),
        )
    };
    let me = state.to_act();
    let (a, b) = (of(me), of(1 - me));
    ([a.0, b.0], [a.1, b.1])
}

fn with(net: &Net, state: &State) -> i64 {
    let (margins, reaches) = both(state);
    net.points(state, margins, reaches)
}

/// The score for `seat` of `state`, the start of a turn.
pub fn leaf(net: &Net, state: &State, seat: usize) -> i64 {
    use crate::eval::{eval_key, EVAL_SLOTS};
    let (key, _) = eval_key(state, seat);
    let mut seed = net.id as u64 ^ crate::search::knobs_mark();
    let key = key.chunks(2).fold(0u64, |h, pair| {
        seed = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let (a, b) = (pair[0] ^ seed, pair.get(1).unwrap_or(&0) ^ seed.rotate_left(32));
        let product = u128::from(a) * u128::from(b);
        h.wrapping_add((product as u64) ^ (product >> 64) as u64)
    });
    let key = (key ^ (key >> 31)).wrapping_mul(0x517c_c1b7_2722_0a95);
    let key = key ^ (key >> 29);
    let slot = (key as usize) & (EVAL_SLOTS * 16 - 1);
    let hit = CACHE.with(|cache| {
        let (k, v) = &cache.borrow()[slot];
        (*k == key).then_some(*v)
    });
    if let Some(value) = hit {
        return value;
    }
    let value = fresh(net, state, seat);
    CACHE.with(|cache| cache.borrow_mut()[slot] = (key, value));
    value
}

type Slot = (u64, i64);

thread_local! {
    static CACHE: RefCell<Vec<Slot>> =
        RefCell::new(vec![(u64::MAX, 0); crate::eval::EVAL_SLOTS * 16]);
    pub static KEEP: RefCell<Option<Vec<State>>> = const { RefCell::new(None) };
    pub static FRESH: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

fn fresh(net: &Net, state: &State, seat: usize) -> i64 {
    FRESH.with(|c| c.set(c.get() + 1));
    KEEP.with(|k| {
        if let Some(kept) = k.borrow_mut().as_mut() {
            kept.push(state.clone());
        }
    });
    use ice_and_fire_tactics::eval::{can_take_hq_now, WIN};
    if net.ev || state.outcome().is_some() {
        let hand = crate::eval::eval(state, seat);
        if state.outcome().is_some() {
            return hand;
        }
        let points = with(net, state);
        return hand + if state.to_act() == seat { points } else { -points };
    }
    let me = state.to_act();
    let (margins, reaches) = both(state);
    let (mut score, spread) = net.points_and_spread(state, margins, reaches);
    // Knob 71: the share, in %, of the nets' disagreement taken off the score of the side that
    // searches, whose search picks what it overrates; 100 with two nets is the lower of the two.
    let doubt = spread * crate::search::knob(71) / 100;
    // Knobs 72 and 73: the share's own, in %, up to turn 8 and from turn 13.
    let share = crate::search::knob(20)
        * match state.game_turn() {
            0..=8 => crate::search::knob(72),
            13.. => crate::search::knob(73),
            _ => 100,
        }
        / 100;
    if share != 0 {
        score += crate::eval::eval_beside(state, me, margins, reaches) * share * crate::search::knob(35) / 100;
    }
    if can_take_hq_now(state, me) {
        score += crate::search::knob(15) * crate::search::knob(35);
    } else {
        let mut next = state.clone();
        next.end_turn();
        if next.outcome().is_none()
            && ice_and_fire_tactics::chain::cost_to_within(&next, 1 - me, true, HQ[me], next.gold(1 - me))
                != ice_and_fire_tactics::chain::UNREACHABLE
        {
            score -= WIN / 2;
        }
    }
    let score = if me == seat { score } else { -score };
    score - doubt
}

/// The score for `seat` of `end`, its turn played but not ended.
pub fn after(net: &Net, end: &State, seat: usize) -> i64 {
    if end.outcome().is_some() {
        return crate::eval::eval(end, seat);
    }
    let mut next = end.clone();
    next.end_turn();
    if next.outcome().is_some() {
        return crate::eval::eval(&next, seat);
    }
    if net.ev {
        return crate::eval::eval(end, seat) - with(net, &next);
    }
    leaf(net, &next, seat)
}

/// Leaves of the search drawn at random for datagen: slots 0 to 2 the worst
/// leaves of plans of our own search, near its best more often, slot 3 a leaf
/// of the opponent's climbs. Each slot: the weight seen and the leaf.
pub struct Draw {
    rng: u64,
    slots: [(f64, Option<State>); 4],
}

thread_local! {
    static DRAW: RefCell<Option<Draw>> = const { RefCell::new(None) };
}

/// Starts drawing.
#[allow(dead_code)]
pub fn sample(seed: u64) {
    DRAW.with(|s| *s.borrow_mut() = Some(Draw { rng: seed | 1, slots: [const { (0.0, None) }; 4] }));
}

/// The leaves drawn since [`sample`]; stops drawing.
#[allow(dead_code)]
pub fn sampled() -> [Option<State>; 4] {
    DRAW.with(|s| s.borrow_mut().take().map_or([const { None }; 4], |d| d.slots.map(|x| x.1)))
}

/// Offers a leaf to the slots of our plans, or to the opponent's, with its
/// score's distance to the score to beat.
pub fn offer(opponent: bool, off: i64, leaf: impl Fn() -> State) {
    DRAW.with(|s| {
        if let Some(draw) = s.borrow_mut().as_mut() {
            let off = off.clamp(-10_000, 10_000) as f64 / 30.0;
            let weight = 1.0 / (1.0 + off * off);
            for slot in if opponent { 3..4 } else { 0..3 } {
                draw.rng ^= draw.rng << 13;
                draw.rng ^= draw.rng >> 7;
                draw.rng ^= draw.rng << 17;
                let slot = &mut draw.slots[slot];
                slot.0 += weight;
                if (draw.rng >> 11) as f64 / (1u64 << 53) as f64 * slot.0 < weight {
                    let leaf = leaf();
                    if leaf.outcome().is_none() {
                        slot.1 = Some(leaf);
                    }
                }
            }
        }
    });
}

thread_local! {
    /// The leaves scored (bench).
    pub static CALLS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

pub fn observe(state: &State) {
    CALLS.with(|c| c.set(c.get() + 1));
    EVEN.with(|s| {
        if let Some((seen, rng, kept)) = s.borrow_mut().as_mut() {
            if state.outcome().is_some() {
                return;
            }
            *seen += 1;
            for slot in kept.iter_mut() {
                *rng ^= *rng << 13;
                *rng ^= *rng >> 7;
                *rng ^= *rng << 17;
                if (*rng >> 11) % *seen == 0 {
                    *slot = Some(state.clone());
                }
            }
        }
    });
}

type Even = (u64, u64, [Option<State>; 3]);
thread_local! {
    static EVEN: RefCell<Option<Even>> = const { RefCell::new(None) };
}

/// Starts to draw three leaves evenly among all those scored.
pub fn evenly(seed: u64) {
    EVEN.with(|s| *s.borrow_mut() = Some((0, seed | 1, [const { None }; 3])));
}

pub fn drawn() -> [Option<State>; 3] {
    EVEN.with(|s| s.borrow_mut().take().map_or([const { None }; 3], |x| x.2))
}

/// Times the parts of a leaf's score on `leaves`, in a search's order.
#[allow(dead_code)]
pub fn micro(net: &Net, leaves: &[State]) {
    use std::hint::black_box;
    use std::time::Instant;
    let time = |name: &str, f: &dyn Fn(&State)| {
        let mut best = f64::MAX;
        for _ in 0..5 {
            let now = Instant::now();
            for s in leaves {
                f(black_box(s));
            }
            best = best.min(now.elapsed().as_secs_f64());
        }
        println!("{name}: {:.3} us", 1e6 * best / leaves.len() as f64);
    };
    time("clone", &|s| {
        black_box(s.clone());
    });
    time("clone and end the turn", &|s| {
        let mut t = s.clone();
        t.end_turn();
        black_box(t);
    });
    time("both reaches", &|s| {
        black_box(both(s));
    });
    time("can win now", &|s| {
        black_box(ice_and_fire_tactics::eval::can_take_hq_now(s, s.to_act()));
    });
    time("points", &|s| {
        let (m, r) = both(s);
        black_box(net.points(s, m, r));
    });
    time("planes and reaches", &|s| {
        let (_, r) = both(s);
        black_box(planes(s, r, net.far));
    });
    time("globals and reaches", &|s| {
        let (m, r) = both(s);
        black_box(globals(s, m, r));
    });
    time("key", &|s| {
        black_box(crate::eval::eval_key(s, 0));
    });
    time("fresh", &|s| {
        black_box(fresh(net, s, s.to_act()));
    });
}
