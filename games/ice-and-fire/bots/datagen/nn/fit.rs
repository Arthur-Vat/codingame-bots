//! Fits the small network on datagen's records: the same network, losses and
//! optimizer as nn/train.py (arch=bits, crelu, one bucket), on the cells that
//! are set alone. Usage: fit key=value ... (see `main`).
use std::fs::File;
use std::io::Read;
use std::sync::{Barrier, Mutex, RwLock};
use std::time::Instant;

const PLANES: usize = 51;
const RANKS: usize = 8;
const ROWS: usize = PLANES * RANKS;
const ORBITS: usize = 78;
const G: usize = 11;
const D: usize = 32;
const RECORD: usize = 308;
const LIMB: u64 = (1 << 48) - 1;

// Boards: 144 bits in three limbs of four rows.
type Board = [u64; 3];
fn map2(a: Board, b: Board, f: impl Fn(u64, u64) -> u64) -> Board {
    [f(a[0], b[0]), f(a[1], b[1]), f(a[2], b[2])]
}
fn and(a: Board, b: Board) -> Board { map2(a, b, |x, y| x & y) }
fn or(a: Board, b: Board) -> Board { map2(a, b, |x, y| x | y) }
fn less(a: Board, b: Board) -> Board { map2(a, b, |x, y| x & !y) }
const WEST: u64 = 0x001_001_001_001;
const EAST: u64 = 0x800_800_800_800;
/// The cells with at least 1, 2, 3 and 4 neighbours in `b`.
fn counts(b: Board) -> [Board; 4] {
    let n = [(b[0] << 12) & LIMB, ((b[1] << 12) | (b[0] >> 36)) & LIMB, ((b[2] << 12) | (b[1] >> 36)) & LIMB];
    let s = [(b[0] >> 12) | ((b[1] & 0xfff) << 36), (b[1] >> 12) | ((b[2] & 0xfff) << 36), b[2] >> 12];
    let e = b.map(|x| (x & !EAST) << 1);
    let w = b.map(|x| (x & !WEST) >> 1);
    let (a, bb, c, d) = (or(n, s), and(n, s), or(e, w), and(e, w));
    [or(a, c), or(or(bb, d), and(a, c)), or(and(bb, c), and(a, d)), and(bb, d)]
}

/// A position as kept in memory: 170 bytes for the record's 308.
#[derive(Clone, Copy)]
struct Pos {
    /// Owned by the side to act, by the other, active, the occupant's three bits (1 to 3 a unit's
    /// level, 4 a tower, 5 a mine), what each side can take.
    land: [[u8; 18]; 8],
    map: u32,
    numbers: [i16; 8],
    score: i16,
    taught: i16,
    turn: u8,
    /// 1 red's seat, 2 a sure win, 4 a sure loss, 8 no score, 16 not played (a search's leaf), 32 held out.
    flags: u8,
    result: i8,
}
type Map = [[u8; 18]; 2];

fn board(b: &[u8; 18]) -> Board {
    std::array::from_fn(|i| (0..6).fold(0, |v, j| v | u64::from(b[6 * i + j]) << (8 * j)))
}
fn bytes(b: Board) -> [u8; 18] {
    std::array::from_fn(|i| (b[i / 6] >> (8 * (i % 6))) as u8)
}

fn pack(r: &[u8], maps: &mut std::collections::HashMap<Map, u32>, o: &Options) -> Option<Pos> {
    let plane = |i: usize| -> [u8; 18] { r[18 * i..18 * i + 18].try_into().unwrap() };
    let short = |at: usize| i16::from_le_bytes([r[at], r[at + 1]]);
    let int = |at: usize| i32::from_le_bytes(r[at..at + 4].try_into().unwrap());
    // p 0..270, g 270, inc 274, mar 278, cut 282, turn 286, seat 287, ev 288, score 292, game 296,
    // res 300, exp 301, left 302, fl 304, k 305, m 306.
    let (turn, seat, fl, k) = (r[286], r[287], r[304], r[305]);
    if (o.drop && k != 0) || turn < o.lo { return None; }
    let b: [Board; 15] = std::array::from_fn(|i| board(&plane(i)));
    let [_, _, ox, ax, oy, ay, ux, uy, l1, l2, l3, tw, mi, rx, ry] = b;
    let unit = or(ux, uy);
    let (u1, u2, u3) = (and(unit, l1), and(unit, l2), and(unit, l3));
    let bit0 = or(or(u1, u3), mi);
    let bit1 = or(u2, u3);
    let bit2 = or(tw, mi);
    let map = [plane(0), plane(1)];
    let next = maps.len() as u32;
    let map = *maps.entry(map).or_insert(next);
    let clip = |v: i16, a: i16, b: i16| v.clamp(a, b);
    let big = if fl & 1 != 0 { 2 } else if fl & 2 != 0 { 4 } else { 0 };
    let game = u32::from_le_bytes(r[296..300].try_into().unwrap());
    Some(Pos {
        land: [ox, oy, or(ax, ay), bit0, bit1, bit2, rx, ry].map(bytes),
        map,
        numbers: [clip(short(270), 0, 120), clip(short(272), 0, 120), short(274), short(276),
            clip(short(278), -200, 100), clip(short(280), -200, 100), short(282).min(80), short(284).min(80)],
        score: int(292).clamp(-900, 900) as i16,
        taught: short(306),
        turn,
        flags: (seat & 1) | big | if fl & 4 == 0 { 8 } else { 0 } | if fl & 8 != 0 { 16 } else { 0 } | if game % 25 == 0 { 32 } else { 0 },
        result: r[300] as i8,
    })
}

/// The bitboards of the network, in train.py's order.
#[rustfmt::skip]
fn planes(p: &Pos, map: &[Board; 2]) -> [Board; PLANES] {
    let [valid, spots] = *map;
    let [ox, oy, active, b0, b1, b2, rx, ry] = p.land.map(|b| board(&b));
    let (ax, ay) = (and(ox, active), and(oy, active));
    let unit = less(or(b0, b1), b2);
    let (l1, l2, l3) = (less(unit, b1), less(unit, b0), and(unit, and(b0, b1)));
    let (tw, mi) = (less(b2, b0), and(b2, b0));
    let (ux, uy) = (and(unit, ox), and(unit, oy));
    let n = less(valid, or(ox, oy));
    let [x1, x2, x3] = [l1, l2, l3].map(|l| and(l, ax));
    let [y1, y2, y3] = [l1, l2, l3].map(|l| and(l, ay));
    let (tx, ty, mx, my) = (and(tw, ax), and(tw, ay), and(mi, ox), and(mi, oy));
    let (sx, sy) = (or(x2, x3), or(y2, y3));
    let (gx, gy) = (and(ax, or(tx, counts(tx)[0])), and(ay, or(ty, counts(ty)[0])));
    let (fx, fy, axn, ayn) = (counts(ox), counts(oy), counts(ax), counts(ay));
    let (wx, wy) = (counts(less(valid, ox))[0], counts(less(valid, oy))[0]);
    [
        n, ax, less(ox, ax), ay, less(oy, ay), x1, x2, x3, y1, y2, y3, tx, ty, mx, my, less(spots, mi),
        and(ry, ax), and(rx, ay), and(rx, n), and(ry, n),
        and(ry, sx), and(rx, sy), and(ry, x1), and(rx, y1), and(ry, tx), and(rx, ty), and(ry, mx), and(rx, my),
        gx, gy, and(gx, fy[0]), and(gy, fx[0]),
        and(ax, fy[0]), and(ax, fy[1]), and(ay, fx[0]), and(ay, fx[1]),
        and(and(n, fx[0]), fy[0]), less(and(n, fx[0]), fy[0]), less(and(n, fy[0]), fx[0]),
        less(ax, axn[1]), less(and(ax, axn[1]), axn[2]), and(ax, axn[3]),
        less(ay, ayn[1]), less(and(ay, ayn[1]), ayn[2]), and(ay, ayn[3]),
        less(x1, wx), less(y1, wy), and(x1, counts(ux)[0]), and(y1, counts(uy)[0]), less(sx, wx), less(sy, wy),
    ]
}

fn numbers(p: &Pos) -> [f32; G] {
    let n = p.numbers.map(f32::from);
    [n[0] / 20., n[1] / 20., n[2] / 10., n[3] / 10., f32::from(p.turn.min(30)) / 10., f32::from(p.flags & 1), 1.,
        n[4] / 50., n[5] / 50., n[6] / 20., n[7] / 20.]
}

/// Where each part of a network with `h` units starts in its weights.
struct At { gw: usize, hb: usize, b: usize, dh: usize, dg: usize, d1: usize, bias: usize, bigw: usize, len: usize }
const fn at(h: usize) -> At {
    let gw = ROWS * h;
    let hb = gw + G * h;
    let b = hb + h;
    let dh = b + ORBITS * RANKS;
    let dg = dh + h * D;
    let d1 = dg + G * D;
    let bias = d1 + D;
    At { gw, hb, b, dh, dg, d1, bias, bigw: bias + 8, len: bias + 10 }
}

fn rows<const N: usize>(w: &[f32], from: usize, count: usize) -> &[[f32; N]] {
    w[from..from + count * N].as_chunks::<N>().0
}
fn rows_mut<const N: usize>(w: &mut [f32], from: usize, count: usize) -> &mut [[f32; N]] {
    w[from..from + count * N].as_chunks_mut::<N>().0
}

fn dot<const N: usize>(a: &[f32; N], b: &[f32; N]) -> f32 {
    let mut s = [0f32; 16];
    for (x, y) in a.as_chunks::<16>().0.iter().zip(b.as_chunks::<16>().0) {
        for k in 0..16 { s[k] = x[k].mul_add(y[k], s[k]); }
    }
    s.iter().sum()
}
fn axpy<const N: usize>(a: &mut [f32; N], k: f32, b: &[f32; N]) {
    for (x, y) in a.iter_mut().zip(b) { *x = k.mul_add(*y, *x); }
}
/// `a` and the eight rows of `b`, each times its number of `k`.
fn add8<const N: usize>(a: &mut [f32; N], k: &[f32; 8], b: [&[f32; N]; 8]) {
    for i in 0..N {
        let mut x = a[i];
        for r in 0..8 { x = k[r].mul_add(b[r][i], x); }
        a[i] = x;
    }
}

const ORB: [u8; 144] = {
    let mut t = [0; 144];
    let (mut y, mut k) = (0, 0);
    while y < 12 {
        let mut x = y;
        while x < 12 { t[y * 12 + x] = k; t[x * 12 + y] = k; k += 1; x += 1; }
        y += 1;
    }
    t
};
fn cells(b: Board, mut f: impl FnMut(usize)) {
    for (i, mut w) in b.into_iter().enumerate() {
        while w != 0 { f(ORB[48 * i + w.trailing_zeros() as usize] as usize); w &= w - 1; }
    }
}

/// What a sample leaves for its gradient.
struct Seen<const H: usize> { planes: [Board; PLANES], z: [[f32; 8]; PLANES], g: [f32; G], h: [f32; H], dense: [f32; D], at: (usize, f32), out: f32 }

fn forward<const H: usize>(w: &[f32], p: &Pos, map: &[Board; 2]) -> Seen<H> {
    let o = at(H);
    let planes = planes(p, map);
    let g = numbers(p);
    let table = rows::<8>(w, o.b, ORBITS);
    let v = rows::<H>(w, 0, ROWS);
    let mut z = [[0f32; 8]; PLANES];
    let mut h: [f32; H] = w[o.hb..o.hb + H].try_into().unwrap();
    for (k, row) in g.iter().zip(rows::<H>(w, o.gw, G)) { axpy(&mut h, *k, row); }
    for (i, plane) in planes.iter().enumerate() {
        if plane[0] | plane[1] | plane[2] == 0 { continue; }
        let mut s = [0f32; 8];
        cells(*plane, |c| for r in 0..8 { s[r] += table[c][r]; });
        z[i] = s;
        add8(&mut h, &s, std::array::from_fn(|r| &v[8 * i + r]));
    }
    let mut dense = [0f32; D];
    for (u, row) in h.iter().zip(rows::<D>(w, o.dh, H)) { if *u > 0. { axpy(&mut dense, u.min(1.), row); } }
    for (k, row) in g.iter().zip(rows::<D>(w, o.dg, G)) { axpy(&mut dense, *k, row); }
    let on = dense.map(|x| x.max(0.));
    let ph = ((f32::from(p.turn) - 4.) / 2.).clamp(0., 6.999);
    let (i, fr) = (ph as usize, ph.fract());
    let bias = &w[o.bias..o.bias + 8];
    let mut out = dot(&on, w[o.d1..o.d1 + D].try_into().unwrap()) + bias[i] * (1. - fr) + bias[i + 1] * fr;
    if p.flags & 2 != 0 { out += w[o.bigw]; }
    if p.flags & 4 != 0 { out += w[o.bigw + 1]; }
    Seen { planes, z, g, h, dense, at: (i, fr), out }
}

const KT: [f32; 9] = [2.78, 2.45, 2.25, 1.99, 1.79, 1.62, 1.45, 1.33, 1.25];
const BT: [f32; 9] = [0.44, 0.24, 0.04, -0.03, -0.09, -0.10, -0.09, -0.06, -0.14];
const CT: [f32; 9] = [-0.23, -0.20, -0.22, -0.22, -0.21, -0.18, -0.16, -0.12, -0.03];
fn tau(x: f32) -> f32 { (x / 3.).tanh() }
fn bce(z: f32, y: f32) -> f32 { z.max(0.) - z * y + (-z.abs()).exp().ln_1p() }

/// The loss of a position and its slope in the output.
fn loss(z: f32, p: &Pos, o: &Options) -> (f32, f32) {
    let big = p.flags & 6 != 0;
    let y = (f32::from(p.result) + 1.) / 2.;
    let played = p.flags & 16 == 0 && !big && p.result != 0;
    let (mut l, mut d) = (0., 0.);
    if o.taught {
        if !big {
            let e = z - f32::from(p.taught) / 2000.;
            if e.abs() < 1. { l = e * e / 2.; d = e } else { l = e.abs() - 0.5; d = e.signum() }
        }
    } else if !big && p.flags & 8 == 0 {
        let e = tau(z) - tau(f32::from(p.score) / 100.);
        let k = 10. * if played { o.rk } else { 1. };
        l = k * e * e;
        d = 2. * k * e * (1. - tau(z).powi(2)) / 3.;
    }
    if played && o.rt != 0. {
        let i = (usize::from(p.turn)).saturating_sub(6).min(8);
        let q = KT[i] * z + BT[i] + if p.flags & 1 != 0 { CT[i] } else { -CT[i] };
        l += o.rt * bce(q, y);
        d += o.rt * KT[i] * (1. / (1. + (-q).exp()) - y);
    }
    (l, d)
}

/// Adds the gradient of the mean loss over `n` positions of the block `ps` to `grad`; the loss' sum.
fn block<const H: usize>(w: &[f32], ps: &[(&Pos, &[Board; 2])], n: f32, grad: &mut [f32], opt: &Options) -> f32 {
    let o = at(H);
    let seen: Vec<Seen<H>> = ps.iter().map(|(p, m)| forward::<H>(w, p, m)).collect();
    let mut total = 0.;
    let mut dh = vec![[0f32; H]; ps.len()];
    let v = rows::<H>(w, 0, ROWS);
    let dw = rows::<D>(w, o.dh, H);
    let d1: &[f32; D] = w[o.d1..o.d1 + D].try_into().unwrap();
    for ((s, (p, _)), dh) in seen.iter().zip(ps).zip(&mut dh) {
        let (l, slope) = loss(s.out, p, opt);
        total += l;
        if slope == 0. { continue; }
        let k = slope / n;
        let (i, fr) = s.at;
        grad[o.bias + i] += k * (1. - fr);
        grad[o.bias + i + 1] += k * fr;
        if p.flags & 2 != 0 { grad[o.bigw] += k; }
        if p.flags & 4 != 0 { grad[o.bigw + 1] += k; }
        let on = s.dense.map(|x| x.max(0.));
        axpy::<D>((&mut grad[o.d1..o.d1 + D]).try_into().unwrap(), k, &on);
        let mut dd = [0f32; D];
        for j in 0..D { dd[j] = if s.dense[j] > 0. { k * d1[j] } else { 0. }; }
        for (g, row) in s.g.iter().zip(rows_mut::<D>(grad, o.dg, G)) { axpy(row, *g, &dd); }
        for ((u, row), (dh, weights)) in s.h.iter().zip(rows_mut::<D>(grad, o.dh, H)).zip(dh.iter_mut().zip(dw)) {
            if *u > 0. { axpy(row, u.min(1.), &dd); if *u < 1. { *dh = dot(weights, &dd); } }
        }
        for (g, row) in s.g.iter().zip(rows_mut::<H>(grad, o.gw, G)) { axpy(row, *g, dh); }
        axpy::<H>((&mut grad[o.hb..o.hb + H]).try_into().unwrap(), 1., dh);
        let table = rows_mut::<8>(grad, o.b, ORBITS);
        for (i, plane) in s.planes.iter().enumerate() {
            if plane[0] | plane[1] | plane[2] == 0 { continue; }
            let dz: [f32; 8] = std::array::from_fn(|r| dot(&v[8 * i + r], dh));
            cells(*plane, |c| for r in 0..8 { table[c][r] += dz[r]; });
        }
    }
    let gv = rows_mut::<H>(grad, 0, ROWS);
    for (seen, dh) in seen.chunks_exact(8).zip(dh.chunks_exact(8)) {
        let dh: [&[f32; H]; 8] = std::array::from_fn(|s| &dh[s]);
        for i in 0..PLANES {
            if seen.iter().all(|s| s.planes[i] == [0; 3]) { continue; }
            for r in 0..8 { add8(&mut gv[8 * i + r], &std::array::from_fn(|s| seen[s].z[i][r]), dh); }
        }
    }
    total
}

struct Options { taught: bool, rt: f32, rk: f32, drop: bool, lo: u8 }

fn read_raw(path: &str) -> Vec<f32> {
    std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}")).as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect()
}

fn load(paths: &[&str], threads: usize, o: &Options) -> (Vec<Pos>, Vec<[Board; 2]>) {
    let next = Mutex::new(0);
    let all: Mutex<Vec<(usize, Vec<Pos>, Vec<Map>)>> = Mutex::new(Vec::new());
    std::thread::scope(|s| for _ in 0..threads { s.spawn(|| loop {
        let i = { let mut n = next.lock().unwrap(); *n += 1; *n - 1 };
        let Some(path) = paths.get(i) else { break };
        let mut file = File::open(path).unwrap();
        let mut out = Vec::with_capacity(file.metadata().unwrap().len() as usize / RECORD);
        let mut maps = std::collections::HashMap::new();
        let mut buffer = vec![0u8; RECORD * 20_000];
        loop {
            let mut n = 0;
            while n < buffer.len() { let k = file.read(&mut buffer[n..]).unwrap(); if k == 0 { break } n += k; }
            out.extend(buffer[..n].as_chunks::<RECORD>().0.iter().filter_map(|r| pack(r, &mut maps, o)));
            if n < buffer.len() { break; }
        }
        let mut list = vec![[[0; 18]; 2]; maps.len()];
        for (m, k) in maps { list[k as usize] = m; }
        out.shrink_to_fit();
        all.lock().unwrap().push((i, out, list));
    }); });
    let mut parts = all.into_inner().unwrap();
    parts.sort_by_key(|p| p.0);
    let mut maps = Vec::new();
    let mut out = Vec::with_capacity(parts.iter().map(|p| p.1.len()).sum());
    for (_, part, list) in parts {
        let from = maps.len() as u32;
        maps.extend(list.iter().map(|m| [board(&m[0]), board(&m[1])]));
        out.extend(part.into_iter().map(|p| Pos { map: p.map + from, ..p }));
    }
    (out, maps)
}

/// Writes in `taught` the mean output of the nets, times 2000, of every position.
fn label(ps: &mut [Pos], maps: &[[Board; 2]], nets: &[(usize, Vec<f32>)], threads: usize) {
    let size = ps.len().div_ceil(threads);
    std::thread::scope(|s| for part in ps.chunks_mut(size) { s.spawn(move || for p in part {
        let m = &maps[p.map as usize];
        let sum: f32 = nets.iter().map(|(h, w)| match h { 64 => forward::<64>(w, p, m).out, 128 => forward::<128>(w, p, m).out, _ => forward::<256>(w, p, m).out }).sum();
        p.taught = (sum / nets.len() as f32 * 2000.).round().clamp(-32767., 32767.) as i16;
    }); });
}

struct Rng(u64);
impl Rng { fn next(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9); z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb); z ^ (z >> 31) }
    fn below(&mut self, n: usize) -> usize { ((u128::from(self.next()) * n as u128) >> 64) as usize } }

struct Fit { steps: usize, batch: usize, lr: f32, wd: f32, ema: f32, seed: u64, threads: usize }

fn train<const H: usize>(ps: &[Pos], maps: &[[Board; 2]], mut w: Vec<f32>, f: &Fit, o: &Options, check: bool) -> Vec<f32> {
    let n = w.len();
    assert_eq!(n, at(H).len, "the weights of {H} units");
    let (test, train): (Vec<u32>, Vec<u32>) = (0..ps.len() as u32).partition(|&i| ps[i as usize].flags & 32 != 0);
    let mut test = test;
    if test.len() > 60_000 { let mut r = Rng(7); for i in 0..60_000 { let j = i + r.below(test.len() - i); test.swap(i, j); } test.truncate(60_000); }
    println!("{} positions to train on, {} kept aside, {n} weights", train.len(), test.len());
    let of = |i: u32| { let p = &ps[i as usize]; (p, &maps[p.map as usize]) };
    let measure = |w: &[f32]| -> String {
        let size = test.len().div_ceil(f.threads).max(1);
        let sums = Mutex::new([0f64; 5]);
        std::thread::scope(|s| for part in test.chunks(size) { let sums = &sums; s.spawn(move || {
            let mut a = [0f64; 5];
            for &i in part { let (p, m) = of(i); let z = forward::<H>(w, p, m).out; let big = p.flags & 6 != 0;
                a[0] += f64::from(loss(z, p, o).0);
                if !big && p.flags & 8 == 0 { a[1] += f64::from(10. * (tau(z) - tau(f32::from(p.score) / 100.)).powi(2)); }
                if !big { a[2] += f64::from(z - f32::from(p.taught) / 2000.).powi(2); a[3] += 1.; }
                if !big && p.flags & 16 == 0 { a[4] += f64::from(bce(2. * z, (f32::from(p.result) + 1.) / 2.)); } }
            let mut s = sums.lock().unwrap(); for k in 0..5 { s[k] += a[k]; }
        }); });
        let a = sums.into_inner().unwrap(); let n = test.len() as f64;
        format!("loss {:.4} score {:.4} bce {:.4} from the masters {:.2} points", a[0] / n, a[1] / n, a[4] / n, (a[2] / a[3]).sqrt() * 80.)
    };
    if check {
        let all: Vec<_> = train.iter().take(f.batch).map(|&i| of(i)).collect();
        let mut g = vec![0f32; n]; let mut l = 0.;
        for b in all.chunks(32) { l += block::<H>(&w, b, all.len() as f32, &mut g, o); }
        println!("check loss {:.6}", l / all.len() as f32);
        std::fs::write("grad.raw", g.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>()).unwrap();
    }
    let shared = RwLock::new(std::mem::take(&mut w));
    let grads: Vec<Mutex<(Vec<f32>, f32)>> = (0..f.threads).map(|_| Mutex::new((vec![0f32; n], 0.))).collect();
    let (start, done) = (Barrier::new(f.threads + 1), Barrier::new(f.threads + 1));
    let share = (f.batch / f.threads).div_ceil(32) * 32;
    let mut mean = shared.read().unwrap().clone();
    let (mut m, mut v) = (vec![0f32; n], vec![0f32; n]);
    let clock = Instant::now();
    std::thread::scope(|s| {
        for (t, grad) in grads.iter().enumerate() { let (shared, start, done, train) = (&shared, &start, &done, &train); s.spawn(move || {
            let mut r = Rng(f.seed.wrapping_mul(1_000_003) + t as u64);
            for _ in 0..f.steps {
                start.wait();
                { let w = shared.read().unwrap(); let mut g = grad.lock().unwrap(); let (g, l) = &mut *g; g.fill(0.); *l = 0.;
                    for _ in 0..share / 32 { let b: [_; 32] = std::array::from_fn(|_| of(train[r.below(train.len())])); *l += block::<H>(&w, &b, (share * f.threads) as f32, g, o); } }
                done.wait();
            }
        }); }
        let mut average = 0.;
        for i in 0..f.steps {
            start.wait(); done.wait();
            let mut w = shared.write().unwrap();
            let mut parts: Vec<_> = grads.iter().map(|g| g.lock().unwrap()).collect();
            let (first, rest) = parts.split_first_mut().unwrap();
            for p in rest { for (a, b) in first.0.iter_mut().zip(&p.0) { *a += b; } first.1 += p.1; }
            let l = first.1 / (share * f.threads) as f32;
            average = if i == 0 { l } else { 0.995 * average + 0.005 * l };
            let t = (i + 1) as i32;
            let lr = f.lr * 0.5 * (1. + (std::f32::consts::PI * i as f32 / f.steps as f32).cos());
            let (c1, c2) = (1. / (1. - 0.9f32.powi(t)), 1. / (1. - 0.999f32.powi(t)));
            for (((w, g), (m, v)), mean) in w.iter_mut().zip(&first.0).zip(m.iter_mut().zip(&mut v)).zip(&mut mean) {
                *m = 0.9 * *m + 0.1 * g; *v = 0.999 * *v + 0.001 * g * g;
                *w -= lr * (*m * c1 / ((*v * c2).sqrt() + 1e-8) + f.wd * *w);
                *mean = f.ema * *mean + (1. - f.ema) * *w;
            }
            if (i + 1) % (f.steps / 5).max(1) == 0 { println!("step {} {:.0}s train {average:.4} test {}", i + 1, clock.elapsed().as_secs_f32(), measure(&w)); }
        }
    });
    println!("mean {}", measure(&mean));
    mean
}

fn main() {
    let args: std::collections::HashMap<String, String> = std::env::args().skip(1).map(|a| { let (k, v) = a.split_once('=').expect("key=value"); (k.into(), v.into()) }).collect();
    let get = |k: &str, d: &str| args.get(k).cloned().unwrap_or(d.into());
    let num = |k: &str, d: f32| args.get(k).map_or(d, |v| v.parse().unwrap());
    let threads = num("threads", 4.) as usize;
    let teach = get("teach", "");
    let o = Options { taught: !teach.is_empty(), rt: num("rt", 3.), rk: num("rk", 0.2), drop: num("drop", 1.) != 0., lo: num("lo", 1.) as u8 };
    let clock = Instant::now();
    let data = get("data", "");
    let (mut ps, maps) = load(&data.split(',').collect::<Vec<_>>(), threads, &o);
    println!("{} positions of {} maps read in {:.1}s, {} bytes each", ps.len(), maps.len(), clock.elapsed().as_secs_f32(), size_of::<Pos>());
    if o.taught && teach != "file" {
        let clock = Instant::now();
        let nets: Vec<_> = teach.split('+').map(|t| { let (p, h) = t.rsplit_once(':').expect("FILE:UNITS"); (h.parse().unwrap(), read_raw(p)) }).collect();
        label(&mut ps, &maps, &nets, threads);
        println!("scored by {} nets in {:.1}s", nets.len(), clock.elapsed().as_secs_f32());
    }
    let f = Fit { steps: num("steps", 1000.) as usize, batch: num("b", 4096.) as usize, lr: num("lr", 0.003), wd: num("wd", 1e-4), ema: num("ema", 0.9995), seed: num("seed", 1.) as u64, threads };
    let w = read_raw(&get("init", ""));
    let check = num("check", 0.) != 0.;
    let w = match num("h", 64.) as usize { 64 => train::<64>(&ps, &maps, w, &f, &o, check), 128 => train::<128>(&ps, &maps, w, &f, &o, check), 256 => train::<256>(&ps, &maps, w, &f, &o, check), h => panic!("{h} units") };
    std::fs::write(get("out", "fit.raw"), w.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>()).unwrap();
}
