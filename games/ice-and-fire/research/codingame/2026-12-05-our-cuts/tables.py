"""Prints the tables of the note on our cuts of zasmu's units.

Usage: python3 tables.py DATA OUT
DATA: the data branch's ice-and-fire folder (for index.jsonl).
OUT: the folder with route/, listed/, split-chosen/, split-cut/,
terms-chosen/ and terms-cut/ (see the note, "How it was made").
"""
import csv, glob, json, os, statistics as st, sys, collections

DATA, OUT = sys.argv[1], sys.argv[2]
opp = {}
for line in open(os.path.join(DATA, 'index.jsonl')):
    g = json.loads(line)
    if g.get('release') == 'ice-and-fire-v039':
        others = [p['name'] for p in g['players'] if not p.get('me')]
        opp[str(g['game_id'])] = (others[0] if others else None, g['our_seat'], g['ranking'])

def zasmu(game_id):
    return opp.get(str(game_id), (None,))[0] == 'zasmu'

def pct(n, d):
    return f"{100 * n / d:.0f}%" if d else "-"

# 1. Chances on both sides (route/chances.csv).
chances = {}
rows = []
for r in csv.DictReader(open(os.path.join(OUT, 'route/chances.csv'))):
    chances[(r['game_id'], int(r['ply']))] = r
    if not zasmu(r['game_id']) or not 7 <= int(r['turn']) <= 20:
        continue
    rows.append({k: (int(v) if k != 'game_id' else v) for k, v in r.items()})
games = len({r['game_id'] for r in rows})
print(f"## Chances ({games} games)\n")
print("| Game turns | Side | Plies | Gold | A cut is there | Its cost | Ply takes a unit, when a cut is there | Share of that cost taken | Cost taken per game |")
print("|---|---|---:|---:|---:|---:|---:|---:|---:|")
band = lambda t: '7–12' if t <= 12 else '13–20'
for b in ('7–12', '13–20'):
    for us, name in ((1, 'us'), (0, 'zasmu')):
        rs = [r for r in rows if band(r['turn']) == b and r['us'] == us]
        av = [r for r in rs if r['avail_units'] > 0]
        print(f"| {b} | {name} | {len(rs):,} | {st.mean(r['gold'] for r in rs):.0f} | {pct(len(av), len(rs))} | "
              f"{st.mean(r['avail_units'] for r in av):.1f} | {pct(sum(r['real_units'] > 0 for r in av), len(av))} | "
              f"{pct(sum(min(r['real_units'], r['avail_units']) for r in av), sum(r['avail_units'] for r in av))} | "
              f"{sum(r['real_units'] for r in rs) / games:.0f} |")
print("\nBy our result:\n")
print("| Our result | Games | Game turns | Ours: takes a unit, when a cut is there | zasmu's |")
print("|---|---:|---|---:|---:|")
for won, name in ((True, 'won'), (False, 'lost')):
    for b in ('7–12', '13–20'):
        line = []
        for us in (1, 0):
            rs = [r for r in rows if band(r['turn']) == b and r['us'] == us
                  and (opp[r['game_id']][2][opp[r['game_id']][1]] == 0) == won]
            av = [r for r in rs if r['avail_units'] > 0]
            line.append(pct(sum(r['real_units'] > 0 for r in av), len(av)))
        n = len({r['game_id'] for r in rows if (opp[r['game_id']][2][opp[r['game_id']][1]] == 0) == won})
        print(f"| {name} | {n} | {b} | {line[0]} | {line[1]} |")
print("\nThe cuts there at game turns 7 to 12, by the levels they need:\n")
print("| Side | Took a unit | Plies | Needs a level 2 or 3 | Needs a level 3 |")
print("|---|---|---:|---:|---:|")
for us, name in ((1, 'us'), (0, 'zasmu')):
    for took in (True, False):
        rs = [r for r in rows if r['us'] == us and r['turn'] <= 12 and r['bc_cost'] > 0 and (r['real_units'] > 0) == took]
        print(f"| {name} | {'yes' if took else 'no'} | {len(rs):,} | {pct(sum(r['bc_l2'] + r['bc_l3'] > 0 for r in rs), len(rs))} | {pct(sum(r['bc_l3'] > 0 for r in rs), len(rs))} |")

# 2. The search's 8 best plans (listed/close.csv).
def plans(path):
    P = collections.defaultdict(list)
    for r in csv.DictReader(open(path)):
        if not zasmu(r['game_id']):
            continue
        for c in ('ply', 'removed', 'score', 'gap', 'chosen', 'kill', 'worst_units', 'new'):
            r[c] = int(r[c])
        P[(r['game_id'], r['ply'])].append(r)
    return P
L = plans(os.path.join(OUT, 'listed/close.csv'))
print(f"\n## The search's 8 best plans ({len(L):,} positions)\n")
print("| Our ply | Positions | The search's plan takes a unit | One of its 8 best does | One within 10 does |")
print("|---|---:|---:|---:|---:|")
for name, f in (('took a unit', lambda p: p[0]['removed'] > 0), ('took none', lambda p: p[0]['removed'] == 0)):
    ps = [p for p in L.values() if f(p)]
    chosen = [next(r for r in p if r['chosen']) for p in ps]
    print(f"| {name} | {len(ps):,} | {pct(sum(c['kill'] > 0 for c in chosen), len(ps))} | "
          f"{pct(sum(max(r['kill'] for r in p) > 0 for p in ps), len(ps))} | "
          f"{pct(sum(max([r['kill'] for r in p if r['gap'] <= 10] or [0]) > 0 for p in ps), len(ps))} |")

# 3. The completed cuts and the split (split-chosen, split-cut).
def split(path):
    D = collections.defaultdict(dict)
    for r in csv.DictReader(open(path)):
        if not zasmu(r['game_id']):
            continue
        k = (r['game_id'], int(r['ply']))
        if r['rank'] == 'p':
            D[k]['quiet'] = int(r['score'])
        elif r['chosen'] == '1':
            D[k].update(rated=int(r['score']), kill=int(r['kill']), removed=int(r['removed']),
                        exposure=int(r['worst_units']), new=int(r['new']))
    return {k: v for k, v in D.items() if 'quiet' in v and 'rated' in v}
A = split(os.path.join(OUT, 'split-chosen/close.csv'))
B = split(os.path.join(OUT, 'split-cut/close.csv'))
K = [k for k in A if k in B]
print(f"\n## Completed cuts ({len(K):,} positions)\n")
print("| Our ply | Positions | Completed cut takes (cost) | Chosen plan takes (cost) | Completed cut below the chosen: median | 0 or above | 1 to 10 | 11 to 25 | 26 to 50 | more than 50 | Completed cut's exposure | Chosen plan's exposure |")
print("|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|")
for name, f in (('took a unit', lambda k: A[k]['removed'] > 0), ('took none', lambda k: A[k]['removed'] == 0),
                ('took none, cut of 20+', lambda k: A[k]['removed'] == 0 and B[k]['kill'] >= 20)):
    ks = [k for k in K if f(k)]
    d = [A[k]['rated'] - B[k]['rated'] for k in ks]
    n = len(ks)
    print(f"| {name} | {n:,} | {st.mean(B[k]['kill'] for k in ks):.1f} | {st.mean(A[k]['kill'] for k in ks):.1f} | {st.median(d):.0f} | "
          f"{pct(sum(x <= 0 for x in d), n)} | {pct(sum(0 < x <= 10 for x in d), n)} | {pct(sum(10 < x <= 25 for x in d), n)} | "
          f"{pct(sum(25 < x <= 50 for x in d), n)} | {pct(sum(x > 50 for x in d), n)} | "
          f"{st.mean(B[k]['exposure'] for k in ks):.1f} | {st.mean(A[k]['exposure'] for k in ks):.1f} |")
decided = lambda k: max(abs(A[k]['rated']), abs(A[k]['quiet']), abs(B[k]['rated']), abs(B[k]['quiet'])) >= 100000
K2 = [k for k in K if not decided(k) and k in chances]
print(f"\nThe split ({len(K2):,} positions, {len(K) - len(K2)} with a decided score left out; means):\n")
print("| Our ply | The cut needs | Positions | Cut's cost | Gap in the rated score | Gap if zasmu does nothing | Gap in what his worst reply takes | Cut lower if zasmu does nothing |")
print("|---|---|---:|---:|---:|---:|---:|---:|")
levels = (('a level-3 unit', lambda c: int(c['bc_l3']) > 0),
          ('level 2, no level 3', lambda c: int(c['bc_l3']) == 0 and int(c['bc_l2']) > 0),
          ('level 1 only', lambda c: int(c['bc_l3']) + int(c['bc_l2']) == 0))
for name, f in (('took none', lambda k: A[k]['removed'] == 0), ('took a unit', lambda k: A[k]['removed'] > 0)):
    for lv, g in levels:
        ks = [k for k in K2 if f(k) and g(chances[k])]
        if len(ks) < 10:
            continue
        rg = [A[k]['rated'] - B[k]['rated'] for k in ks]
        qg = [A[k]['quiet'] - B[k]['quiet'] for k in ks]
        lg = [(B[k]['quiet'] - B[k]['rated']) - (A[k]['quiet'] - A[k]['rated']) for k in ks]
        print(f"| {name} | {lv} | {len(ks):,} | {st.mean(int(chances[k]['bc_cost']) for k in ks):.1f} | {st.mean(rg):.0f} | "
              f"{st.mean(qg):.0f} | {st.mean(lg):.0f} | {pct(sum(x > 0 for x in qg), len(ks))} |")

# 4. The terms (terms-chosen, terms-cut).
NAMES = ["gold", "income", "cells", "units", "towers", "pressure", "standing", "debt", "shape", "strong",
         "idle", "threatened", "mines", "wall", "goal", "voronoi", "flank"]
def terms(d):
    T = {}
    for f in glob.glob(os.path.join(OUT, d, 'terms-*.tsv')):
        for line in open(f):
            name, ply, ev, fixed, w = line.rstrip('\n').split('\t')
            T[(name, int(ply))] = (int(ev), int(fixed), [int(x) for x in w.split(',')])
    return T
TA, TB = terms('terms-chosen'), terms('terms-cut')
pairs = [(k, TA[k], TB[k]) for k in TA if k in TB and zasmu(k[0]) and k in chances and k in A
         and max(abs(TA[k][0]), abs(TB[k][0])) < 100000]
print(f"\n## Terms, if zasmu does nothing ({len(pairs):,} positions; chosen plan less completed cut, means, weighted)\n")
groups = (('took none, the cut needs a level 3', lambda k: A[k]['removed'] == 0 and int(chances[k]['bc_l3']) > 0),
          ('took none, level 2, no level 3', lambda k: A[k]['removed'] == 0 and int(chances[k]['bc_l3']) == 0 and int(chances[k]['bc_l2']) > 0),
          ('took a unit, the cut needs a level 3', lambda k: A[k]['removed'] > 0 and int(chances[k]['bc_l3']) > 0))
cols = []
for name, f in groups:
    sel = [(a, b) for k, a, b in pairs if f(k)]
    cols.append((name, len(sel), st.mean(a[0] - b[0] for a, b in sel),
                 [st.mean(a[2][i] - b[2][i] for a, b in sel) for i in range(len(NAMES))],
                 st.mean(a[1] - b[1] for a, b in sel)))
print("| Term | " + " | ".join(f"{c[0]} ({c[1]:,})" for c in cols) + " |")
print("|---|" + "---:|" * len(cols))
print("| evaluation | " + " | ".join(f"{c[2]:+.0f}" for c in cols) + " |")
order = sorted(range(len(NAMES)), key=lambda i: -abs(cols[0][3][i]))
for i in order:
    if max(abs(c[3][i]) for c in cols) >= 1:
        print(f"| {NAMES[i]} | " + " | ".join(f"{c[3][i]:+.0f}" for c in cols) + " |")
print("| unweighted rest | " + " | ".join(f"{c[4]:+.0f}" for c in cols) + " |")
