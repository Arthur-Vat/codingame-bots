//! A learned evaluation (prototype: weights read from the file CG_NET).

use std::sync::OnceLock;

use ice_and_fire_engine::{Bits, State, CELLS, HQ};

pub const TYPES: usize = 19;
const CLASSES: usize = 6;
const PATS: usize = 126;
const ORBITS: usize = 78;
const GLOBALS: usize = 7;

/// Coarse class of a cell type, as a neighbour.
const CLASS: [u8; TYPES] = [0, 1, 1, 2, 2, 1, 3, 2, 2, 3, 3, 4, 4, 1, 5, 4, 4, 5, 5];

pub struct Net {
    h: usize,
    d: usize,
    ev: bool,
    e: [f32; 8],
    bias: [f32; 8],
    gw: Vec<f32>,
    hb: Vec<f32>,
    pos: Vec<f32>,
    pat: Vec<f32>,
    exp: Vec<f32>,
    d0: Vec<f32>,
    d1: Vec<f32>,
    lut: Vec<u16>,
    orbit: [[usize; CELLS]; 2],
}

fn load(path: &str) -> Net {
    let bytes = std::fs::read(path).expect("CG_NET");
    let mut f = bytes
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let mut take = |n: usize| -> Vec<f32> { (0..n).map(|_| f.next().expect("short net")).collect() };
    let head = take(3);
    let (h, d, ev) = (head[0] as usize, head[1] as usize, head[2] != 0.0);
    let e = take(8);
    let bias = take(8);
    let gw = take(GLOBALS * h);
    let hb = take(h);
    let pos = take(ORBITS * TYPES * h);
    let pat = take(TYPES * PATS * h);
    let exp = take(TYPES * 4 * h);
    let d0 = take((h + GLOBALS) * d);
    let d1 = take(d);
    // Multisets of 4 classes in lexicographic order.
    let mut lut = vec![0u16; CLASSES.pow(4)];
    let mut index = 0u16;
    let mut sets = std::collections::HashMap::new();
    for a in 0..CLASSES {
        for b in a..CLASSES {
            for c in b..CLASSES {
                for d in c..CLASSES {
                    sets.insert([a, b, c, d], index);
                    index += 1;
                }
            }
        }
    }
    for (i, slot) in lut.iter_mut().enumerate() {
        let mut t = [i % 6, i / 6 % 6, i / 36 % 6, i / 216];
        t.sort_unstable();
        *slot = sets[&t];
    }
    let mut orbit = [[0; CELLS]; 2];
    let mut k = 0;
    for y in 0..12 {
        for x in y..12 {
            for (a, b) in [(x, y), (y, x)] {
                let cell = b * 12 + a;
                orbit[0][cell] = k;
                orbit[1][CELLS - 1 - cell] = k;
            }
            k += 1;
        }
    }
    Net { h, d, ev, e: e.try_into().unwrap(), bias: bias.try_into().unwrap(), gw, hb, pos, pat, exp, d0, d1, lut, orbit }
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
    pub fn with_hand(&self) -> bool {
        self.ev
    }

    /// The net's part, in the hand-made evaluation's points, for the side to
    /// act of `state`, the start of its turn. `reaches`: the cells the side
    /// to act, then the other, can take.
    pub fn points(&self, state: &State, reaches: [Bits; 2]) -> i64 {
        let turn = state.game_turn();
        let logit = self.logit(state, reaches) + lerp(&self.bias, turn);
        let scale = if self.ev { lerp(&self.e, turn) } else { 1.8 };
        (logit * 100.0 / scale.max(0.5)) as i64
    }

    pub fn logit(&self, state: &State, reaches: [Bits; 2]) -> f32 {
        const W: usize = 14;
        let me = state.to_act();
        let h = self.h;
        let mut types = [0u8; W * W];
        let at = |cell: usize| (cell / 12 + 1) * W + cell % 12 + 1;
        let valid = state.map().valid;
        let spots = state.map().spots;
        for cell in valid.iter() {
            types[at(cell)] = 1 + u8::from(spots.test(cell));
        }
        for (side, base) in [(me, 3u8), (1 - me, 11u8)] {
            let own = state.owned(side);
            let act = state.active(side);
            let units = state.units(side);
            for cell in own.iter() {
                types[at(cell)] = base + u8::from(spots.test(cell));
            }
            for (cells, kind) in [
                (state.towers(), 3u8),
                (state.mines(), 4),
                (units & state.units_of_level(1), 5),
                (units & state.units_of_level(2), 6),
                (units & state.units_of_level(3), 7),
            ] {
                for cell in (cells & act).iter() {
                    types[at(cell)] = base + kind;
                }
            }
            for cell in own.and_not(act).iter() {
                types[at(cell)] = base + 2;
            }
        }
        let mut acc = self.hb.clone();
        let g = [
            state.gold(me).clamp(0, 120) as f32 / 20.0,
            state.gold(1 - me).clamp(0, 120) as f32 / 20.0,
            state.income(me) as f32 / 10.0,
            state.income(1 - me) as f32 / 10.0,
            state.game_turn().min(30) as f32 / 10.0,
            me as f32,
            1.0,
        ];
        for (k, &v) in g.iter().enumerate() {
            for (a, w) in acc.iter_mut().zip(&self.gw[k * h..(k + 1) * h]) {
                *a += v * w;
            }
        }
        let orbit = &self.orbit[me];
        for cell in valid.iter() {
            let p = at(cell);
            let t = usize::from(types[p]);
            let c = |q: usize| usize::from(CLASS[usize::from(types[q])]);
            let pat = usize::from(self.lut[c(p - W) + 6 * c(p + W) + 36 * c(p - 1) + 216 * c(p + 1)]);
            let ex = usize::from(reaches[0].test(cell)) + 2 * usize::from(reaches[1].test(cell));
            let i = (orbit[cell] * TYPES + t) * h;
            let j = (t * PATS + pat) * h;
            let k = (t * 4 + ex) * h;
            let (a, b, c) = (&self.pos[i..i + h], &self.pat[j..j + h], &self.exp[k..k + h]);
            for (((acc, a), b), c) in acc.iter_mut().zip(a).zip(b).zip(c) {
                *acc += a + b + c;
            }
        }
        // Void cells: their types' rows, with no neighbours' pattern skipped.
        for cell in Bits::ALL.and_not(valid).iter() {
            let p = at(cell);
            let c = |q: usize| usize::from(CLASS[usize::from(types[q])]);
            let pat = usize::from(self.lut[c(p - W) + 6 * c(p + W) + 36 * c(p - 1) + 216 * c(p + 1)]);
            let i = (orbit[cell] * TYPES) * h;
            let j = pat * h;
            for (((acc, a), b), c) in acc.iter_mut().zip(&self.pos[i..i + h]).zip(&self.pat[j..j + h]).zip(&self.exp[..h]) {
                *acc += a + b + c;
            }
        }
        let mut out = 0.0;
        let mut dense = vec![0f32; self.d];
        for (k, v) in acc.iter().map(|x| x.clamp(0.0, 1.0)).chain(g).enumerate() {
            for (o, w) in dense.iter_mut().zip(&self.d0[k * self.d..(k + 1) * self.d]) {
                *o += v * w;
            }
        }
        for (o, w) in dense.iter().zip(&self.d1) {
            out += o.max(0.0) * w;
        }
        out
    }
}

/// The cells the side to act, then the other, can take at their next turns.
fn reaches(state: &State) -> [Bits; 2] {
    use crate::eval::{movers_from, MARGIN_MOVER_LEVEL};
    let of = |seat: usize| {
        ice_and_fire_tactics::eval::margin_and_reach(
            state,
            seat,
            movers_from(state, seat, MARGIN_MOVER_LEVEL),
        )
        .1
    };
    let me = state.to_act();
    [of(me), of(1 - me)]
}

/// The score for `seat` of `state`, the start of a turn.
pub fn leaf(net: &Net, state: &State, seat: usize) -> i64 {
    use ice_and_fire_tactics::eval::{can_take_hq_now, WIN};
    if net.ev || state.outcome().is_some() {
        let hand = crate::eval::eval(state, seat);
        if state.outcome().is_some() {
            return hand;
        }
        let points = net.points(state, reaches(state));
        return hand + if state.to_act() == seat { points } else { -points };
    }
    let me = state.to_act();
    let mut score = net.points(state, reaches(state));
    if can_take_hq_now(state, me) {
        score += 1000;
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
    if me == seat {
        score
    } else {
        -score
    }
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
        return crate::eval::eval(end, seat) - net.points(&next, reaches(&next));
    }
    leaf(net, &next, seat)
}

thread_local! {
    /// A leaf of the search drawn at random (datagen's side positions): the
    /// leaves seen since it was reset, a generator's state and the leaf.
    static SAMPLE: std::cell::RefCell<Option<(u64, u64, Option<State>)>> = const { std::cell::RefCell::new(None) };
}

/// Starts drawing one leaf at random among those the search scores.
#[allow(dead_code)]
pub fn sample(seed: u64) {
    SAMPLE.with(|s| *s.borrow_mut() = Some((0, seed | 1, None)));
}

/// The leaf drawn since [`sample`]; stops drawing.
#[allow(dead_code)]
pub fn sampled() -> Option<State> {
    SAMPLE.with(|s| s.borrow_mut().take().and_then(|x| x.2))
}

pub fn observe(state: &State) {
    SAMPLE.with(|s| {
        if let Some((seen, rng, kept)) = s.borrow_mut().as_mut() {
            if state.outcome().is_some() {
                return;
            }
            *seen += 1;
            *rng ^= *rng << 13;
            *rng ^= *rng >> 7;
            *rng ^= *rng << 17;
            if (*rng >> 11) % *seen == 0 {
                *kept = Some(state.clone());
            }
        }
    });
}
