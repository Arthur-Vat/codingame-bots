"""Turns 7 to 10, lead -29 to +29: what tells towers that fall from those that stand."""
import pickle, collections, json, statistics as st
import towers as TW
T = pickle.load(open('towers.pkl', 'rb')); R = pickle.load(open('rows.pkl', 'rb'))
rows = {(r['game'], r['ply']): r for r in R}
for t in T:
    r = rows.get((t['game'], t['ply'])); t['lead'] = r['material'] - r['op_material'] if r else None
    t['op_income'] = r['op_income'] if r else None; t['op_gold'] = r['op_gold'] if r else None
S = [t for t in T if 7 <= t['turn'] <= 10 and t['lead'] is not None and -29 <= t['lead'] <= 29 and t['fate'][4]]
# board features
cache = {}
def B(g):
    if g not in cache: cache.clear(); cache[g] = TW.boards(f'gf/{g}.md')
    return cache[g]
S.sort(key=lambda t: t['game'])
for t in S:
    b = B(t['game']); q = b[t['ply'] + 1]; L, E = ('R', 'B') if t['seat'] == 0 else ('B', 'R')
    x, y = t['x'], t['y']; nb = list(TW.nbrs(q, x, y))
    t['enemy_nb'] = sum(q[v][u][0] == E for u, v in nb)
    t['enemy_units2'] = sum(1 for v in range(12) for u in range(12) if q[v][u][0] == E and q[v][u][1] in '123' and abs(u-x)+abs(v-y) <= 2)
    t['own_units_zone'] = sum(q[v][u][0] == L and q[v][u][1] in '123' for u, v in nb)
    # enemy level 3 trained at the next enemy ply anywhere / within 2 steps
    nxt = b.get(t['ply'] + 2)
    t['l3_near_next'] = sum(1 for v in range(12) for u in range(12) if nxt and nxt[v][u][0] == E and nxt[v][u][1] == '3' and abs(u-x)+abs(v-y) <= 2) if nxt else 0
def m(v): return sum(v)/len(v) if v else float('nan')
def md(v): return st.median(v) if v else float('nan')
F = [('enemy gold at its next ply (median)', lambda S: md([t['budget'] for t in S])),
     ('enemy income (median)', lambda S: md([t['op_income'] for t in S])),
     ('our gold at build (median)', lambda S: md([t['gold'] for t in S])),
     ('enemy cells next to the tower', lambda S: m([t['enemy_nb'] for t in S])),
     ('enemy units within 2 steps', lambda S: m([t['enemy_units2'] for t in S])),
     ('own units in its zone', lambda S: m([t['own_units_zone'] for t in S])),
     ('zone cells the enemy could enter without it', lambda S: m([t['zone_threat'] for t in S])),
     ('a joint in its zone', lambda S: m([t['joint'] for t in S])),
     ('enemy level 3 within 2 steps after its next ply', lambda S: m([t['l3_near_next'] > 0 for t in S]))]
for pn, pf in (('frontier', lambda t: t['frontier']), ('2 steps', lambda t: t['d_enemy'] == 2)):
    print(f'\n### {pn}\n')
    groups = []
    for gn, gf in (('zasmu', lambda t: t['grp'] == 'zasmu'), ('us', lambda t: t['grp'] != 'zasmu')):
        for fn, ff in (('not taken', lambda t: t['fate'][4] != 'taken'), ('taken', lambda t: t['fate'][4] == 'taken')):
            groups.append((f'{gn} {fn}', [t for t in S if gf(t) and pf(t) and ff(t)]))
    print('| | ' + ' | '.join(f'{n} ({len(g)})' for n, g in groups) + ' |')
    print('|---' * (len(groups) + 1) + '|')
    for fn, f in F:
        print(f'| {fn} | ' + ' | '.join(f'{f(g):.2f}' for n, g in groups) + ' |')
pickle.dump(S, open('early.pkl', 'wb'))
