"""Shared loading and cluster-bootstrap code for the level-one study.

Sides: 'Z' is zasmu, 'U' is us (Tarleya). All statistics resample whole games.
"""
import json
import numpy as np

import os
S = os.path.join(os.environ.get('LEVELONE_ROOT', '.'), '')
OUT = S + 'levelone/out/'
INDEX = S + 'data2/ice-and-fire/index.jsonl'
B = 1000
SEED = 20261128
MIN_CELL = 20          # a stratum counts in a matched comparison only with this many rows on each side

PHASES = ['1-4', '5-8', '9-14', '15-20', '21+']
LEAD_BANDS = ['<=-5', '-4..-1', '0..3', '>=4']
GOLD_BANDS = ['<20', '20-39', '40-79', '80+']
DBANDS = ['0-1', '2-3', '4-5', '6+']


def phase_of(gt):
    gt = np.asarray(gt)
    return np.select([gt <= 4, gt <= 8, gt <= 14, gt <= 20], [0, 1, 2, 3], 4)


def lead_band(l):
    l = np.asarray(l)
    return np.select([l <= -5, l <= -1, l <= 3], [0, 1, 2], 3)


def gold_band(g):
    g = np.asarray(g)
    return np.select([g < 20, g < 40, g < 80], [0, 1, 2], 3)


def dband(d):
    d = np.asarray(d)
    return np.select([d <= 1, d <= 3, d <= 5], [0, 1, 2], 3)


def load_csv(name, ncol):
    a = np.loadtxt(OUT + name + '.csv', delimiter=',', dtype=np.int64, ndmin=2)
    assert a.shape[1] == ncol, (name, a.shape)
    return a


class Meta:
    """Per-game facts: zasmu's seat, outcome, release group, kind, level at turn 8."""

    def __init__(self):
        idx = {}
        for l in open(INDEX):
            d = json.loads(l)
            idx[d['game_id']] = d
        games = np.loadtxt(OUT + 'games.csv', delimiter=',', dtype=str, ndmin=2)
        self.ids = np.array([int(g) for g in games[:, 0]])
        self.pos = {g: i for i, g in enumerate(self.ids)}
        G = len(self.ids)
        self.G = G
        self.zseat = np.zeros(G, int)
        self.zwon = np.zeros(G, int)       # 1 zasmu won, 0 lost, -1 draw
        self.release = []
        self.group = np.zeros(G, int)      # 0 older (labelled < v030), 1 v030-v032, 2 unlabelled, 3 v033+
        self.kind = []
        self.turns = np.zeros(G, int)
        for i, gid in enumerate(self.ids):
            d = idx[int(gid)]
            zs = [p['seat'] for p in d['players'] if p['name'].lower() == 'zasmu'][0]
            self.zseat[i] = zs
            r = d['ranking']
            self.zwon[i] = -1 if r[0] == r[1] else int(r[zs] == 0)
            rel = d.get('release')
            self.release.append(rel)
            self.kind.append(d['kind'])
            self.turns[i] = int(games[i, 2])
            if rel is None:
                self.group[i] = 2
            elif rel.startswith('ice-and-fire-v') and int(rel[len('ice-and-fire-v'):]) >= 33:
                self.group[i] = 3
            elif rel.startswith('ice-and-fire-v') and int(rel[len('ice-and-fire-v'):]) >= 30:
                self.group[i] = 1
            else:
                self.group[i] = 0
        self.kind = np.array(self.kind)
        # ADR 0063: exact copies of an earlier game (both sides' moves) are left
        # out, and the bootstrap resamples maps (game_options).
        import hashlib
        global BASE, MAPOF
        seen, maps = set(), {}
        BASE = np.ones(G)
        MAPOF = np.zeros(G, int)
        for i, gid in enumerate(self.ids):
            d = idx[int(gid)]
            MAPOF[i] = maps.setdefault(d['game_options'], len(maps))
            g = json.load(open(S + 'data2/ice-and-fire/logs/%d.json' % int(gid)))
            h = hashlib.sha1('\n'.join(str(f.get('agent')) + ':' + f['stdout'] for f in g['frames'] if 'stdout' in f).encode()).hexdigest()
            if h in seen:
                BASE[i] = 0
            seen.add(h)
        print('# games', G, 'maps', len(maps), 'exact copies left out', int(G - BASE.sum()))
        self.lead8 = np.full(G, 999)       # red's land lead at the start of game turn 8 (red's turn)

    def set_lead8(self, plies):
        m = (plies[:, 1] == 0) & (plies[:, 2] == 8)
        for r in plies[m]:
            self.lead8[self.pos[r[0]]] = r[5]
        self.level8 = np.abs(self.lead8) <= 2

    def gidx(self, gids):
        return np.fromiter((self.pos[g] for g in gids), int, count=len(gids))


def side_of(meta, gi, seat):
    """1 for zasmu rows (Z), 0 for ours (U)."""
    return (meta.zseat[gi] == seat).astype(int)


_rng = np.random.default_rng(SEED)
_W = None


BASE = None    # 1 for a game kept, 0 for an exact copy of an earlier game (set by Meta, ADR 0063)
MAPOF = None   # each game's map index (set by Meta)


def weights(G):
    """Bootstrap weights resampling whole maps (all the games on a map together), copies left out."""
    global _W
    if _W is None or _W.shape[1] != G:
        M = int(MAPOF.max()) + 1
        Wm = _rng.multinomial(M, np.full(M, 1.0 / M), size=B).astype(np.float64)
        _W = Wm[:, MAPOF] * BASE[None, :]
    return _W


def agg(gi, stratum, K, vals, G):
    """Per (game, stratum) sums of vals -> array G x K."""
    return np.bincount(gi * K + stratum, weights=vals, minlength=G * K).reshape(G, K)


def ci(x):
    return np.percentile(x, [2.5, 97.5])


def ratio(num, den):
    return np.where(den > 0, num / np.where(den > 0, den, 1), np.nan)


def compare(G, gi, side, stratum, K, num, den=None, mask=None, minc=MIN_CELL):
    """Z versus U for a rate = sum(num)/sum(den) over rows (den defaults to 1).

    Returns a dict with raw and strata-standardised rates for both sides, their
    difference, and 95% cluster-bootstrap intervals; nz/nu are row counts and
    gz/gu the numbers of games with rows. The standardised comparison weights
    each stratum by its pooled row count (both sides), over strata with at least
    `minc` rows on each side, recomputed inside every resample.
    """
    weight_den = den is not None
    if den is None:
        den = np.ones(len(num))
    if mask is None:
        mask = np.ones(len(num), bool)
    gi, side, stratum, num, den = gi[mask], side[mask], stratum[mask], num[mask].astype(float), den[mask].astype(float)
    W = weights(G)
    res = {}
    arr = {}
    for s in (0, 1):
        m = side == s
        arr[s] = (agg(gi[m], stratum[m], K, np.ones(m.sum()), G),
                  agg(gi[m], stratum[m], K, num[m], G),
                  agg(gi[m], stratum[m], K, den[m], G))
        res['n%d' % s] = int((BASE @ arr[s][0]).sum())
        res['g%d' % s] = int(((arr[s][0].sum(1) > 0) & (BASE > 0)).sum())
    out = {}
    raw = {}
    for s in (0, 1):
        n, x, d = arr[s]
        bx = (W @ x).sum(1)
        bd = (W @ d).sum(1)
        raw[s] = ratio(bx, bd)
        out['raw%d' % s] = float(ratio((BASE @ x).sum(), (BASE @ d).sum()))
    out['rawdiff'] = out['raw1'] - out['raw0']
    bd_raw = raw[1] - raw[0]
    out['rawdiff_ci'] = tuple(ci(bd_raw[~np.isnan(bd_raw)])) if np.isfinite(bd_raw).any() else (np.nan, np.nan)
    out['raw1_ci'] = tuple(ci(raw[1][~np.isnan(raw[1])])) if np.isfinite(raw[1]).any() else (np.nan, np.nan)
    out['raw0_ci'] = tuple(ci(raw[0][~np.isnan(raw[0])])) if np.isfinite(raw[0]).any() else (np.nan, np.nan)

    def std(Wm):
        n = [Wm @ arr[s][0] for s in (0, 1)]
        x = [Wm @ arr[s][1] for s in (0, 1)]
        d = [Wm @ arr[s][2] for s in (0, 1)]
        ok = (n[0] >= minc) & (n[1] >= minc) & (d[0] > 0) & (d[1] > 0)
        w = np.where(ok, (d[0] + d[1]) if weight_den else (n[0] + n[1]), 0.0)
        r = [np.where(ok, x[s] / np.where(d[s] > 0, d[s], 1), 0.0) for s in (0, 1)]
        tot = w.sum(1)
        cover = (np.where(ok, n[0] + n[1], 0.0)).sum(1) / np.maximum(n[0].sum(1) + n[1].sum(1), 1)
        z = (w * r[1]).sum(1) / np.where(tot > 0, tot, np.nan)
        u = (w * r[0]).sum(1) / np.where(tot > 0, tot, np.nan)
        return z, u, cover, w, r

    z, u, cover, w, r = std(W)
    z0, u0, c0, w0, r0 = std(BASE[None, :].astype(np.float64))
    out['std1'], out['std0'], out['cover'] = float(z0[0]), float(u0[0]), float(c0[0])
    out['stddiff'] = out['std1'] - out['std0']
    dd = z - u
    ok = ~np.isnan(dd)
    out['stddiff_ci'] = tuple(ci(dd[ok])) if ok.any() else (np.nan, np.nan)
    out['std1_ci'] = tuple(ci(z[~np.isnan(z)])) if (~np.isnan(z)).any() else (np.nan, np.nan)
    out['std0_ci'] = tuple(ci(u[~np.isnan(u)])) if (~np.isnan(u)).any() else (np.nan, np.nan)
    # Share of matched weight on strata whose difference has the overall sign.
    sign = np.sign(out['stddiff'])
    agree = (w0[0] * ((r0[1][0] - r0[0][0]) * sign > 0)).sum() / max(w0[0].sum(), 1)
    out['agree'] = float(agree)
    out.update(res)
    return out


def fmt(x, p=3):
    return 'n/a' if x is None or (isinstance(x, float) and np.isnan(x)) else f'{x:.{p}f}'


def fci(c, p=3, pct=False):
    if pct:
        return '[%s, %s]' % (fmt(100 * c[0], 1), fmt(100 * c[1], 1))
    return '[%s, %s]' % (fmt(c[0], p), fmt(c[1], p))


def sig(c):
    """+ or - if the interval excludes zero, else 0."""
    if np.isnan(c[0]):
        return '0'
    return '+' if c[0] > 0 else '-' if c[1] < 0 else '0'
