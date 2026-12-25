"""Fits an evaluation on datagen's records.

Usage: train.py DATA[,DATA...] NAME key=val ...
  arch=base|emb|cnn  h=HIDDEN  d=DENSE  l=LAYERS  steps=N  b=BATCH  lr=RATE
  pos=1 pat=1 exp=1  which embeddings of `emb`   ev=1  add the hand-made evaluation
  lam=0  share of the search's score in the target   minutes=M  stop after
Writes OUT/NAME.npz and prints the held-out log loss by game turn.
"""
import sys, time, threading, queue, os
import numpy as np
import jax, jax.numpy as jnp, optax

DT = np.dtype([('p', 'u1', (15, 18)), ('g', '<i2', (2,)), ('inc', '<i2', (2,)), ('mar', '<i2', (2,)), ('cut', '<i2', (2,)), ('turn', 'u1'), ('seat', 'u1'),
               ('ev', '<i4'), ('score', '<i4'), ('game', '<u4'), ('res', 'i1'), ('exp', 'u1'), ('left', '<u2'),
               ('fl', 'u1'), ('k', 'u1'), ('m', '<i2')])
assert DT.itemsize == 308, DT.itemsize
TYPES = 19  # 0 void, 1 neutral, 2 neutral spot, 3-10 mine (active empty, spot, inactive, tower, mine, L1, L2, L3), 11-18 theirs

def planes(r):
    return np.unpackbits(r['p'], axis=-1, bitorder='little')

def types(p):
    valid, spots, ome, ame, oth, ath, ume, uth, l1, l2, l3, tw, mi, rme, rth = [p[:, i].astype(np.uint8) for i in range(15)]
    t = valid * (1 + spots)
    for own, act, unit, base in ((ome, ame, ume, 3), (oth, ath, uth, 11)):
        k = np.where(act == 0, 2, np.where(unit * l3, 7, np.where(unit * l2, 6, np.where(unit * l1, 5, np.where(mi, 4, np.where(tw, 3, spots))))))
        t = np.where(own == 1, base + k, t)
    return t.astype(np.int32), rme, rth

# Coarse class of a neighbour: 0 void or outside, 1 neutral, 2 mine plain, 3 mine strong (tower, L2, L3), 4 theirs plain, 5 theirs strong
CLS = np.array([0, 1, 1, 2, 2, 1, 3, 2, 2, 3, 3, 4, 4, 1, 5, 4, 4, 5, 5], np.int32)
C = 6
# multiset of 4 classes -> index
import itertools
MS = {m: i for i, m in enumerate(itertools.combinations_with_replacement(range(C), 4))}
PATS = len(MS)
LUT = np.zeros(C ** 4, np.int32)
for t in itertools.product(range(C), repeat=4):
    LUT[t[0] + C * t[1] + C * C * t[2] + C ** 3 * t[3]] = MS[tuple(sorted(t))]
# orbit of a cell under the transposition
ORB = np.zeros(144, np.int32); k = 0
for y in range(12):
    for x in range(y, 12):
        ORB[y * 12 + x] = ORB[x * 12 + y] = k; k += 1
ORBITS = k

def nb(b):
    """The number of set neighbours of each cell, b (N,144) of 0/1."""
    z = np.zeros((len(b), 14, 14), np.uint8); z[:, 1:13, 1:13] = b.reshape(-1, 12, 12)
    return (z[:, :-2, 1:-1] + z[:, 2:, 1:-1] + z[:, 1:-1, :-2] + z[:, 1:-1, 2:]).reshape(-1, 144)

def joints(b):
    """The cells of b whose removal might cut off others (eval.rs, possibly_cut)."""
    z = np.zeros((len(b), 14, 14), np.int8); z[:, 1:13, 1:13] = b.reshape(-1, 12, 12)
    n, s, w, e = z[:, :-2, 1:-1], z[:, 2:, 1:-1], z[:, 1:-1, :-2], z[:, 1:-1, 2:]
    nw, ne, sw, se = z[:, :-2, :-2], z[:, :-2, 2:], z[:, 2:, :-2], z[:, 2:, 2:]
    return b & ((n + s + w + e - (n & ne & e) - (e & se & s) - (s & sw & w) - (w & nw & n)) >= 2).reshape(-1, 144)

def bitplanes(p, sets):
    valid, spots, ox, ax, oy, ay, ux, uy, l1, l2, l3, tw, mi, rx, ry = [p[:, i] for i in range(15)]
    n = valid & ~(ox | oy) & 1
    x1, x2, x3 = ux & ax & l1, ux & ax & l2, ux & ax & l3
    y1, y2, y3 = uy & ay & l1, uy & ay & l2, uy & ay & l3
    tx, ty, mx, my = tw & ax, tw & ay, mi & ox, mi & oy
    out = dict(own=[n, ax, ox & ~ax & 1, ay, oy & ~ay & 1], units=[x1, x2, x3, y1, y2, y3], build=[tx, ty, mx, my, spots & ~mi & 1])
    out['reach'] = [ry & ax, rx & ay, rx & n, ry & n]
    out['strong'] = [ry & (x2 | x3), rx & (y2 | y3), ry & x1, rx & y1, ry & tx, rx & ty, ry & mx, rx & my]
    gx, gy = ax & (tx | (nb(tx) > 0)), ay & (ty | (nb(ty) > 0))
    out['guard'] = [gx, gy, gx & (nb(oy) > 0), gy & (nb(ox) > 0)]
    fx, fy = nb(ox), nb(oy)
    out['front'] = [ax & (fy >= 1), ax & (fy >= 2), ay & (fx >= 1), ay & (fx >= 2), n & (fx >= 1) & (fy >= 1), n & (fx >= 1) & (fy == 0), n & (fy >= 1) & (fx == 0)]
    axn, ayn = nb(ax), nb(ay)
    out['tips'] = [ax & (axn <= 1), ax & (axn == 2), ax & (axn == 4), ay & (ayn <= 1), ay & (ayn == 2), ay & (ayn == 4)]
    free = nb(valid & ~ox & 1), nb(valid & ~oy & 1)
    out['work'] = [x1 & (free[0] == 0), y1 & (free[1] == 0), x1 & (nb(ux) >= 1), y1 & (nb(uy) >= 1), (x2 | x3) & (free[0] == 0), (y2 | y3) & (free[1] == 0)]
    sx, sy = x2 | x3, y2 | y3
    if 'more' in sets:
        jx, jy = joints(ax), joints(ay)
        out['more'] = [jx, jy, ry & jx, rx & jy, x1 & (fy >= 1), y1 & (fx >= 1), sx & (fy >= 1), sy & (fx >= 1), ax & spots & ~mi & 1, ay & spots & ~mi & 1,
                       ax & (fy >= 1) & ~gx & ~ux & 1, ay & (fx >= 1) & ~gy & ~uy & 1]
    if 'closer' in sets or 'ring' in sets:
        # Steps over the map from each side's active land: the cells a side does
        # not own and is closer to (closer), those 2, 3 and 4 or 5 steps away (ring).
        grow = lambda r: (r | (nb(r) > 0)) & valid
        rx, ry = [ax], [ay]
        while len(rx) < 6 or 'closer' in sets and len(rx) < 30 and (valid & ~(rx[-1] | ry[-1]) & 1).any():
            rx.append(grow(rx[-1])); ry.append(grow(ry[-1]))
        cx = cy = np.zeros_like(ax)
        for a, b in zip(rx, ry): cx, cy = cx | (a & ~b & 1), cy | (b & ~a & 1)
        out['closer'] = [cx & ~ox & 1, cy & ~oy & 1]
        far = lambda r, i, j: r[j] & ~r[i] & 1
        out['ring'] = [far(rx, 1, 2), far(rx, 2, 3), far(rx, 3, 5), far(ry, 1, 2), far(ry, 2, 3), far(ry, 3, 5)]
    return np.stack([np.asarray(b, np.uint8) for k in sets.split('+') for b in out[k]], 1)

def feats(r, cnn=False, sets=None):
    p = planes(r); t, rme, rth = types(p)
    if sets: return finish(r, dict(b=bitplanes(p, sets)))
    c = CLS[t].reshape(-1, 12, 12); z = np.zeros((len(t), 14, 14), np.int32); z[:, 1:13, 1:13] = c
    pat = LUT[z[:, :-2, 1:-1] + C * z[:, 2:, 1:-1] + C * C * z[:, 1:-1, :-2] + C ** 3 * z[:, 1:-1, 2:]].reshape(-1, 144)
    ipos = ORB[None] * TYPES + t
    ipat = t * PATS + pat
    iexp = t * 4 + rme.astype(np.int32) + 2 * rth
    x = np.zeros((1, 1), np.float32)
    if cnn:
        x = np.concatenate([(t[..., None] == np.arange(TYPES)), rme[..., None], rth[..., None]], -1).astype(np.float32).reshape(-1, 12, 12, TYPES + 2)
        x = np.where((rng.random(len(r)) < .5)[:, None, None, None], x.transpose(0, 2, 1, 3), x)
    return finish(r, dict(ipos=ipos, ipat=ipat, iexp=iexp, x=x))

def finish(r, d):
    s = r['turn'].astype(np.float32)
    g = np.stack([np.clip(r['g'][:, 0], 0, 120) / 20, np.clip(r['g'][:, 1], 0, 120) / 20, r['inc'][:, 0] / 10, r['inc'][:, 1] / 10,
                  np.minimum(s, 30) / 10, r['seat'], np.ones(len(r)),
                  np.clip(r['mar'][:, 0].astype(np.float32), -200, 100) / 50, np.clip(r['mar'][:, 1].astype(np.float32), -200, 100) / 50,
                  np.minimum(r['cut'][:, 0], 80) / 20, np.minimum(r['cut'][:, 1], 80) / 20], 1).astype(np.float32)
    ev = np.clip(r['ev'], -600, 600).astype(np.float32) / 100
    big = np.stack([r['fl'] & 1, (r['fl'] >> 1) & 1 & ~(r['fl'] & 1)], 1).astype(np.float32)
    y = (r['res'].astype(np.float32) + 1) / 2; side = (r['fl'] & 8) > 0
    sc = np.where(r['fl'] & 4, np.clip(r['score'], -900, 900) / 100., np.nan).astype(np.float32)
    w = np.where(r['left'] > 0, r['left'] / 65535., y).astype(np.float32)
    return dict(d, m=r['m'].astype(np.float32) / 2000, w=w, side=side, g=g, ev=ev, big=big, y=y, s=s, sc=sc)

G = 11
# Of the positions played, by game turn 6 to 14 (then the last): the slope,
# the offset and blue's offset of the result's log odds in the search's score
# over 100 (logistic fits on run 51477363796, calib.py)
KT = np.array([2.78, 2.45, 2.25, 1.99, 1.79, 1.62, 1.45, 1.33, 1.25], np.float32)
BT = np.array([.44, .24, .04, -.03, -.09, -.10, -.09, -.06, -.14], np.float32)
CT = np.array([-.23, -.20, -.22, -.22, -.21, -.18, -.16, -.12, -.03], np.float32)

def odds(z, s, seat):
    """The log odds of a win of a position played, from its score over 100."""
    i = jnp.clip(s.astype(int) - 6, 0, 8); return jnp.array(KT)[i] * z + jnp.array(BT)[i] + jnp.array(CT)[i] * jnp.where(seat == 1, 1., -1.)

def crelu(x): return jnp.clip(x, 0, 1)

def units(h, act):
    if act == 'sq': return crelu(h) ** 2
    if act == 'pair': a = crelu(h); n = a.shape[1] // 2; return jnp.concatenate([a[:, :n] * a[:, n:], a[:, :n]], 1)
    if act == 'both': a = crelu(h); return jnp.concatenate([a, a ** 2], 1)
    return crelu(h)

# The dense layers' bucket of a game turn, for 1, 2, 3, 4 and 6 buckets
EDGES = {1: [], 2: [12], 3: [10, 15], 4: [9, 12, 17], 6: [8, 10, 12, 15, 20]}

def init(key, o):
    ks = iter(jax.random.split(key, 64)); H = o['h']; D = o['d']
    n = lambda shape, s: s * jax.random.normal(next(ks), shape)
    P = dict(e=jnp.full(8, 2. * o['ev']), bias=jnp.zeros(8), bigw=jnp.array([4., -4.]))
    if o['arch'] == 'emb':
        P['gw'] = n((G, H), .1); P['hb'] = jnp.full(H, .5)
        if o['pos']: P['pos'] = n((ORBITS * TYPES, H), .05)
        if o['pat']: P['pat'] = n((TYPES * PATS, H), .05)
        if o['exp']: P['exp'] = n((TYPES * 4, H), .05)
        P['d0'] = n((H + G, D), 1.4 / (H + G) ** .5); P['d1'] = n((D,), .1 / D ** .5)
    if o['arch'] == 'bits':
        P['gw'] = n((G, H), .1); P['hb'] = jnp.full(H, .5); R = o['r']; NP = bitplanes(np.zeros((1, 15, 144), np.uint8), o['sets']).shape[1]
        P['B'] = jnp.concatenate([jnp.ones((ORBITS, 1)), n((ORBITS, R - 1), .3)], 1); P['V'] = n((NP, R, H), .03)
        Q = (2 * H if o['act'] == 'both' else H) + G; K = o['bk']
        if o['act'] != 'crelu' or K > 1 or o['e2']:
            P['d0'] = jnp.repeat(n((1, Q, D), 1.4 / Q ** .5), K, 0); E = o['e2'] or D
            if E != D or o['e2']: P['d2'] = jnp.repeat(n((1, D, E), 1.4 / D ** .5), K, 0); P['b2'] = jnp.zeros((K, E))
            P['b0'] = jnp.zeros((K, D)); P['d1'] = jnp.repeat(n((1, E), .1 / E ** .5), K, 0)
        elif D: P['d0'] = n((H + G, D), 1.4 / (H + G) ** .5); P['d1'] = n((D,), .1 / D ** .5)
        else: P['d1'] = n((H + G,), .1 / (H + G) ** .5)
    if o['arch'] == 'cnn':
        P['gw'] = n((G, H), .3); P['c0'] = n((3, 3, TYPES + 2, H), .3)
        for i in range(1, o['l']): P[f'c{i}'] = n((3, 3, H, H), 1. / (3 * H ** .5))
        P['d0'] = n((3 * H + G, 64), 1.4 / (3 * H + G) ** .5); P['d1'] = n((64,), .1 / 8)
    return P

def net(P, f, o):
    f = dict(f, g=f['g'] * o['gm'])
    ph = jnp.clip((f['s'] - 4) / 2, 0, 6.999); i = ph.astype(int); fr = ph - i
    lerp = lambda t: t[i] * (1 - fr) + t[i + 1] * fr
    out = lerp(P['bias']) + f['big'] @ P['bigw']
    if o['ev']: out = out + lerp(P['e']) * f['ev']
    if o['he']: out = out + o['he'] * f['ev']  # he: the share of the hand-made evaluation the bot adds, times 100/80
    if o['arch'] == 'emb':
        h = f['g'] @ P['gw'] + P['hb']
        for k in ('pos', 'pat', 'exp'):
            if o[k]: h = h + P[k][f['i' + k]].sum(1)
        q = jnp.concatenate([crelu(h), f['g']], 1)
        out = out + jax.nn.relu(q @ P['d0']) @ P['d1']
    if o['arch'] == 'bits':
        N, NP, _ = f['b'].shape
        z = f['b'].astype(jnp.float32).reshape(-1, 144) @ P['B'][ORB]
        h = f['g'] @ P['gw'] + P['hb'] + z.reshape(N, -1) @ P['V'].reshape(-1, P['V'].shape[-1])
        u = units(h, o['act'])
        # dp: the share of the first layer's units left out at random at each training step, the others counting for them.
        if 'dk' in f: u = u * jax.random.bernoulli(f['dk'], 1 - o['dp'], u.shape) / (1 - o['dp'])
        q = jnp.concatenate([u, f['g']], 1)
        if P['d1'].ndim == 2:
            k = jnp.searchsorted(jnp.array(EDGES[o['bk']] + [1000]), f['s'], side='right')
            a = jax.nn.relu(jnp.einsum('nq,nqd->nd', q, P['d0'][k]) + P['b0'][k]) if o['bk'] > 1 else jax.nn.relu(q @ P['d0'][0] + P['b0'][0])
            if 'd2' in P: a = jax.nn.relu(jnp.einsum('nd,nde->ne', a, P['d2'][k]) + P['b2'][k])
            out = out + (a * P['d1'][k]).sum(1)
        else: out = out + (jax.nn.relu(q @ P['d0']) if o['d'] else q) @ P['d1']
    if o['arch'] == 'cnn':
        x = f['x']; v = 1 - x[..., :1]; h = x
        for l in range(o['l']):
            z = jax.lax.conv_general_dilated(h, P[f'c{l}'], (1, 1), 'SAME', dimension_numbers=('NHWC', 'HWIO', 'NHWC'))
            if l == 0: z = z + (f['g'] @ P['gw'])[:, None, None]
            z = jax.nn.relu(z) * v; h = z if l == 0 else h + z
        own = x[..., 3:11].sum(-1, keepdims=True); oth = x[..., 11:19].sum(-1, keepdims=True)
        q = jnp.concatenate([h.mean((1, 2)), (h * own).sum((1, 2)) / 30, (h * oth).sum((1, 2)) / 30, f['g']], 1)
        out = out + jax.nn.relu(q @ P['d0']) @ P['d1']
    return out

def label(paths, masters, sets):
    """Writes in `m` of every position the mean output of the nets `masters`, times 2000."""
    from concurrent.futures import ThreadPoolExecutor
    o = dict(arch='bits', ev=0, he=0., gm=np.ones(G, np.float32), act='crelu', bk=1, d=32); B = 8192; t = time.time(); n = 0
    mean = jax.jit(lambda f: sum(net(M, f, o) for M in masters) / len(masters))
    keys = ('b', 'g', 's', 'big')
    for path in paths:
        a = np.memmap(path, DT, 'r+', shape=(os.path.getsize(path) // DT.itemsize,))
        def read(at):
            f = feats(np.array(a[at:at + B]), False, sets); k = len(f['s'])
            return at, k, {x: np.concatenate([f[x], np.zeros((B - k,) + f[x].shape[1:], f[x].dtype)]) for x in keys}
        starts = list(range(0, len(a), B))
        with ThreadPoolExecutor(3) as ex:
            for i in range(0, len(starts), 24):
                for at, k, f in ex.map(read, starts[i:i + 24]):
                    a['m'][at:at + k] = np.clip(np.round(np.array(mean(f))[:k] * 2000), -32767, 32767); n += k
        a.flush()
    print(f'{n} positions scored by {len(masters)} nets in {time.time() - t:.0f}s', flush=True)

def main():
    global rng
    paths = sys.argv[1].split(','); name = sys.argv[2]
    o = dict(arch='emb', h=32, d=16, l=4, steps=3000, b=1024, lr=2e-3, pos=1, pat=1, exp=1, ev=1, lam=0., lo=6, minutes=100., seed=0, out='.', wd=1e-4, test=60000, pool=24., tgt='score', tau=3., gmask='', init='', act='crelu', bk=1, e2=0, drop=0, over=1., side=0, rt=0., up=1., td=0, rhi=10, rk=1., hi=999, grp=0., r=6, ema=0., he=0., lrend=0., teach='', pre=0, tw=1., th=0., dp=0., sets='own+units+build+reach+strong+guard+front+tips+work')
    for a in sys.argv[3:]:
        k, v = a.split('='); o[k] = type(o[k])(v) if not isinstance(o[k], str) else v
    rng = np.random.default_rng(o['seed']); o['gm'] = np.ones(G, np.float32)
    # pre=1: the nets of teach score every position once, before the training, not at every step.
    if o['pre']: label(paths, [{k: jnp.array(v, jnp.float32) for k, v in np.load(a).items()} for a in o['teach'].split('+')], o['sets'])
    fs = [np.memmap(p, dtype=DT, mode='r', shape=(os.path.getsize(p) // 308,)) for p in paths]
    tr = []; te = []; trg = []; teg = []
    big = sum(len(a) for a in fs) > o['pool'] * 1.6e6
    for i, a in enumerate(fs):
        if big: a = np.array(a[:200_000])
        g = np.array(a['game']); keep = (np.array(a['turn']) >= o['lo']) & (np.array(a['turn']) <= o['hi'])
        if o['drop']: keep &= np.array(a['k']) == 0
        hold = (g % 25 == 0)
        tr.append(np.stack([np.full((~hold & keep).sum(), i), np.flatnonzero(~hold & keep)], 1)); te.append(np.stack([np.full((hold & keep).sum(), i), np.flatnonzero(hold & keep)], 1))
        for side, to in ((~hold, trg), (hold, teg)):
            at = np.flatnonzero(side & (np.array(a['k']) == 1)); to.append(np.stack([np.full(len(at), i), at], 1))
    tr = np.concatenate(tr); te = np.concatenate(te); trg = np.concatenate(trg); teg = np.concatenate(teg)[:20000]
    grouped = len(trg) > 1000 and not o['drop']
    def triple(g): return np.stack([g, g + [0, 1], g + [0, 2]], 1).reshape(-1, 2)
    if len(te) > o['test']: te = te[np.sort(rng.choice(len(te), o['test'], replace=False))]
    cnn = o['arch'] == 'cnn'
    def get(ix):
        order = np.lexsort((ix[:, 1], ix[:, 0])); sx = ix[order]
        parts = [np.array(fs[i][sx[sx[:, 0] == i, 1]]) for i in range(len(fs)) if (sx[:, 0] == i).any()]
        rows = np.concatenate(parts); back = np.empty(len(rows), DT); back[order] = rows
        return feats(back, cnn, o['sets'] if o['arch'] == 'bits' else None)
    P = init(jax.random.PRNGKey(o['seed']), o)
    tau = lambda x: jnp.tanh(x / o['tau']) * o['tau'] / 3
    # teach: nets (files, separated by +, FILE:SHARE for one fitted beside SHARE of the hand-made evaluation) whose
    # mean score is the target of every position, tw times, beside the other losses (rt, rk); th: the share of the
    # hand-made evaluation added to that target.
    masters = [({k: jnp.array(v, jnp.float32) for k, v in np.load(a.split(':')[0]).items()}, float((a.split(':') + ['0'])[1])) for a in o['teach'].split('+') if a]
    def master(f):
        if o['pre']: return f['m']
        return sum(net(M, {k: v for k, v in f.items() if k != 'dk'}, dict(o, he=0.)) + h * f['ev'] for M, h in masters) / len(masters) + o['th'] * f['ev']
    def loss(P, f):
        z = net(P, f, o); y = f['y']
        if masters:
            e = jnp.abs(z - jax.lax.stop_gradient(master(f))); sq = jnp.where(f['big'].sum(1) == 0, jnp.where(e < 1, e ** 2 / 2, e - .5), 0.) * o['tw']
            if o['rt']:
                played = ~f['side'] & (f['s'] <= o['rhi']) & (f['big'].sum(1) == 0) & (f['y'] != .5)
                sq = sq + jnp.where(played, o['rt'] * optax.sigmoid_binary_cross_entropy(odds(z, f['s'], f['g'][:, 5]), y), 0.)
            return sq
        if o['tgt'] == 'score':
            ok = (f['big'].sum(1) == 0) & ~jnp.isnan(f['sc'])
            err = tau(z) - tau(jnp.nan_to_num(f['sc']))
            sq = jnp.where(ok, err ** 2 * jnp.where(err > 0, o['over'], 1.), 0.) * 10
            # Results of the positions played, up to the turn rhi: rt times their loss, rk times that of their score.
            if o['rt']:
                played = ~f['side'] & (f['s'] <= o['rhi']) & (f['big'].sum(1) == 0) & (f['y'] != .5)
                sq = jnp.where(played, o['rk'] * sq + o['rt'] * optax.sigmoid_binary_cross_entropy(odds(z, f['s'], f['g'][:, 5]), f['w'] if o['td'] else y), sq)
            if o['side']: sq = sq * jnp.where(f['side'], 1., 1. / o['side'])
            if grouped and o['grp'] > 0:
                n = o['b'] // 6 * 3; e3 = err[:n].reshape(-1, 3); k3 = ok[:n].reshape(-1, 3).all(1)
                w = jnp.where(k3, ((e3 - e3.mean(1, keepdims=True)) ** 2).sum(1), 0.) * 10
                sq = sq + o['grp'] * w.mean()
            if o['lam'] < 0: return sq
            return (1 - o['lam']) * sq + o['lam'] * jnp.where(f['side'], 0., optax.sigmoid_binary_cross_entropy(P['kz'] * z, y))
        if o['lam'] > 0:
            t = jax.nn.sigmoid(1.6 * jnp.nan_to_num(f['sc'])); y = jnp.where(jnp.isnan(f['sc']), y, (1 - o['lam']) * y + o['lam'] * t)
        return optax.sigmoid_binary_cross_entropy(z, y)
    gm = np.ones(G, np.float32)
    for k in o['gmask'].split('+'):
        if k: gm[int(k)] = 0
    o['gm'] = gm
    if o['tgt'] == 'score':
        P['kz'] = jnp.array(2.); P['e'] = P['e'] / 2
        base = lambda f, z: jnp.where((f['big'].sum(1) == 0) & ~jnp.isnan(f['sc']), (tau(z) - tau(jnp.nan_to_num(f['sc']))) ** 2, 0.) * 10
        tl = jax.jit(lambda P, f: jnp.stack([base(f, net(P, f, o)), base(f, 1.35 * f['ev']), jnp.where((f['big'].sum(1) == 0) & ~f['side'], optax.sigmoid_binary_cross_entropy(P['kz'] * net(P, f, o), f['y']), 0.)]))
    else:
        tl = jax.jit(lambda P, f: optax.sigmoid_binary_cross_entropy(net(P, f, o), f['y']))
    if o['init']: P = {k: jnp.array(v, jnp.float32) for k, v in np.load(o['init']).items()}
    tx = optax.adamw(optax.cosine_decay_schedule(o['lr'], o['steps'], o['lrend']), weight_decay=o['wd']); st = tx.init(P)
    @jax.jit
    def step(P, st, f):
        l, g = jax.value_and_grad(lambda P: loss(P, f).mean())(P); u, st = tx.update(g, st, P); return optax.apply_updates(P, u), st, l
    def within():
        a = b = c = 0.
        for i in range(0, len(teg) - 699, 700):
            f = get(triple(teg[i:i + 700])); z = tau(np.array(jnet(P, f))); t = tau(np.nan_to_num(f['sc'])); h = tau(1.35 * f['ev'])
            ok = ((f['big'].sum(1) == 0) & ~np.isnan(f['sc'])).reshape(-1, 3).all(1)
            d = lambda x: (np.array(x).reshape(-1, 3) - np.array(x).reshape(-1, 3).mean(1, keepdims=True))[ok]
            a += (d(z - t) ** 2).sum(); b += (d(h - t) ** 2).sum(); c += (d(t) ** 2).sum()
        return f' within r2 {1 - a / b:.3f} (hand {1 - b / c:.3f} net {1 - a / c:.3f})'
    jnet = jax.jit(lambda P, f: net(P, f, o))
    tr_ = jax.jit(lambda P, f: jnp.stack([optax.sigmoid_binary_cross_entropy(odds(net(P, f, o), f['s'], f['g'][:, 5]), f['y']), optax.sigmoid_binary_cross_entropy(odds(jnp.nan_to_num(f['sc']), f['s'], f['g'][:, 5]), f['y'])]))
    def results():
        """The loss of the results of the positions played, by turn: the net's, the score's."""
        rows = np.concatenate([np.array(a[:600_000]) for a in fs]) if not big else np.concatenate([np.array(a[:200_000]) for a in fs])
        rows = rows[(rows['game'] % 25 == 0) & (rows['fl'] & 15 == 4) & (rows['res'] != 0) & (rows['turn'] >= 6) & (rows['turn'] <= 12)]
        ls = []; ss = []
        for i in range(0, len(rows) - 999, 1000):
            f = feats(rows[i:i + 1000], cnn, o['sets'] if o['arch'] == 'bits' else None); ls.append(np.array(tr_(P, f))); ss.append(f['s'])
        l = np.concatenate(ls, 1); s = np.concatenate(ss)
        return ' results ' + ' '.join(f'{t}:{l[0][s == t].mean():.4f}/{l[1][s == t].mean():.4f}' for t in range(6, 13) if (s == t).sum() > 100) + f' n {len(s)}'
    apart = jax.jit(lambda P, f: jnp.where(f['big'].sum(1) == 0, net(P, f, o) - master(f), jnp.nan))
    def test():
        ls = []; ss = []
        if masters: print('  from the masters, in points:', np.sqrt(np.nanmean(np.concatenate([np.array(apart(P, get(te[i:i + 2000]))) for i in range(0, min(len(te), 40000) - 1999, 2000)]) ** 2)) * 80, flush=True)
        for i in range(0, len(te) - 1999, 2000):
            f = get(te[i:i + 2000]); ls.append(np.array(tl(P, f))); ss.append(f['s'])
        l = np.concatenate(ls, -1); s = np.concatenate(ss); out = [f'{l.mean():.4f}']
        if l.ndim == 2:
            out = [f'{l[0].mean():.4f} r2 {1 - l[0].mean() / l[1].mean():.3f} bce {l[2].mean():.4f}']
            for a, b in [(5, 6), (7, 8), (9, 10), (11, 13), (14, 18), (19, 99)]:
                m = (s >= a) & (s <= b); out.append(f'{a}-{b}:{l[0][m].mean():.4f}/{l[1][m].mean():.4f}')
            return ' '.join(out)
        for a, b in [(5, 6), (7, 8), (9, 10), (11, 13), (14, 18), (19, 99)]:
            m = (s >= a) & (s <= b); out.append(f'{a}-{b}:{l[m].mean():.4f}')
        return ' '.join(out)
    q = queue.Queue(16)
    # With more positions than the memory holds, batches come from a pool of
    # chunks of consecutive positions, replaced one after the other.
    total = sum(len(a) for a in fs); L = 100_000; C = int(o['pool'] * 1e6 / L)
    pool = [None] * C
    # Files of games alone, without leaves of the searches, count up times more.
    share = np.array([len(a) * (1. if (np.array(a['fl'][:20_000]) & 8).any() else o['up']) for a in fs]); share = share / share.sum()
    def chunk(r):
        i = r.choice(len(fs), p=share); at = int(r.integers(0, max(1, len(fs[i]) - L)))
        with open(paths[i], 'rb') as h: h.seek(at * 308); a = np.fromfile(h, DT, L)
        ok = (a['game'] % 25 != 0); g = np.flatnonzero(ok & (a['k'] == 1)); g = g[g < len(a) - 2]
        return a, np.flatnonzero(ok & (a['turn'] >= o['lo']) & (a['turn'] <= o['hi']) & ((a['k'] == 0) | (not o['drop']))), g[:0] if o['drop'] else g
    def renew():
        r = np.random.default_rng(o['seed'] + 99)
        while True:
            for c in r.permutation(C): pool[c] = chunk(r); gate.acquire()
    def feed_pool():
        n = o['b'] // 8; used = 0
        while True:
            parts = []
            for c in rng.choice(C, 8, replace=False):
                a, t, g = pool[c]; k = n // 6 * 3 if len(g) > 100 else 0
                ix = t[rng.integers(0, len(t), n - k)]
                if k: ix = np.concatenate([(g[rng.integers(0, len(g), k // 3)][:, None] + np.arange(3)).reshape(-1), ix])
                parts.append(a[ix])
            q.put(feats(np.concatenate(parts), cnn, o['sets'] if o['arch'] == 'bits' else None)); used += o['b']
            # A chunk gives about two batches' worth of its own size, then goes.
            if used >= 2 * L: used -= 2 * L; gate.release()
    gate = threading.Semaphore(0)
    def feed():
        while True:
            ix = tr[rng.integers(0, len(tr), o['b'] - (o['b'] // 6 * 3 if grouped else 0))]
            if grouped: ix = np.concatenate([triple(trg[rng.integers(0, len(trg), o['b'] // 6)]), ix])
            q.put(get(ix))
    if big:
        r0 = np.random.default_rng(o['seed'] + 98)
        for c in range(C): pool[c] = chunk(r0)
        threading.Thread(target=renew, daemon=True).start(); threading.Thread(target=feed_pool, daemon=True).start()
    else: threading.Thread(target=feed, daemon=True).start()
    print(name, {k: v for k, v in o.items() if k != 'gm'}, 'train', len(tr), 'test', len(te), 'params', sum(v.size for v in jax.tree.leaves(P)), flush=True)
    # ema: the weights kept are a moving average of the last steps', at this decay.
    t = time.time(); av = None; mean = P if o['ema'] else None
    blend = jax.jit(lambda a, b: jax.tree.map(lambda x, y: o['ema'] * x + (1 - o['ema']) * y, a, b))
    for i in range(o['steps']):
        f = q.get()
        if o['dp']: f = dict(f, dk=jax.random.fold_in(jax.random.PRNGKey(o['seed'] + 7), i))
        P, st, l = step(P, st, f); l = float(l); av = l if av is None else .995 * av + .005 * l
        late = time.time() - t > o['minutes'] * 60
        if o['ema']: mean = blend(mean, P)
        if (i + 1) % max(1, o['steps'] // 5) == 0 or late: print(name, i + 1, f'{time.time() - t:.0f}s train {av:.4f} test', test() + (within() if grouped else '') + (results() if o['rt'] or o['rhi'] != 10 else ''), flush=True)
        if late: break
    if o['ema']: P = mean; print(name, 'mean', test() + (results() if o['rt'] else ''), flush=True)
    np.savez(os.path.join(o['out'], name + '.npz'), **{k: np.array(v).astype(np.float16) for k, v in P.items()})

if __name__ == '__main__': main()
