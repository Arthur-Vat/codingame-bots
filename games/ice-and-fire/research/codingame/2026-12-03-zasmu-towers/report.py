"""Tables of towers.pkl: ours (v037, v034 to v036) against zasmu's, by seat and phase."""
import collections, pickle, statistics as st

T = pickle.load(open('towers.pkl', 'rb'))
R = pickle.load(open('rows.pkl', 'rb'))
SEAT = ['red', 'blue']


def grp(r):
    g = r['grp']
    if g == 'zasmu':
        return 'zasmu'
    if g == 'ice-and-fire-v037':
        return 'v037'
    if g in ('ice-and-fire-v034', 'ice-and-fire-v035', 'ice-and-fire-v036'):
        return 'v034-36'
    return None


# games, and games still going at each turn, per (group, seat)
games = collections.defaultdict(set)
going = collections.Counter()
last = {}
for r in R:
    g = grp(r)
    if g:
        games[(g, r['seat'])].add(r['game'])
        k = (g, r['seat'], r['game'])
        last[k] = max(last.get(k, 0), r['turn'])
for (g, s, gid), t in last.items():
    for u in range(1, t + 1):
        going[(g, s, u)] += 1

PH = [('1-8', 1, 8), ('9-14', 9, 14), ('15-20', 15, 20), ('21+', 21, 200)]
KEYS = [('zasmu', 0), ('v037', 0), ('v034-36', 0), ('zasmu', 1), ('v037', 1), ('v034-36', 1)]


def sel(g, s, lo=1, hi=200):
    return [t for t in T if t['grp'] == g and t['seat'] == s and lo <= t['turn'] <= hi]


def m(v):
    return sum(v) / len(v) if v else float('nan')


def pct(v):
    return f'{100 * m(v):.0f}%' if v else '-'


def f1(x):
    return f'{x:.2f}'


def row(name, fn):
    print(f'| {name} | ' + ' | '.join(fn(g, s) for g, s in KEYS) + ' |')


print('| | ' + ' | '.join(f'{g} {SEAT[s]} ({len(games[(g, s)])})' for g, s in KEYS) + ' |')
print('|---' * 7 + '|')
row('Towers per game', lambda g, s: f1(len(sel(g, s)) / len(games[(g, s)])))
for name, lo, hi in PH:
    def tp(g, s, lo=lo, hi=hi):
        n = len(sel(g, s, lo, hi))
        gt = sum(going[(g, s, u)] for u in range(lo, min(hi, 200) + 1))
        return f1(n / gt) if gt else '-'
    row(f'  a turn of a game still going, turns {name}', tp)
print()


def eff(t):
    return (t['reach_wo'] - t['reach_w'], t['cut_wo'] - t['cut_w'], min(t['hq_w'], 300) - min(t['hq_wo'], 300))


for name, lo, hi in [('all', 1, 200)] + PH:
    print(f'\n### Turns {name}\n')
    print('| | ' + ' | '.join(f'{g} {SEAT[s]}' for g, s in KEYS) + ' |')
    print('|---' * 7 + '|')
    S = {k: sel(*k, lo, hi) for k in KEYS}
    row('Towers', lambda g, s: str(len(S[(g, s)])))
    row('Gold at the start of the ply (median)', lambda g, s: f"{st.median([t['gold'] for t in S[(g,s)]]):.0f}" if S[(g, s)] else '-')
    row('Enemy gold next turn (median)', lambda g, s: f"{st.median([t['budget'] for t in S[(g,s)]]):.0f}" if S[(g, s)] else '-')
    row('Cells saved from the enemy reach', lambda g, s: f1(m([eff(t)[0] for t in S[(g, s)]])))
    row('Cells saved from its best chain cut', lambda g, s: f1(m([eff(t)[1] for t in S[(g, s)]])))
    row('Gold added to its chain to our HQ', lambda g, s: f"{m([eff(t)[2] for t in S[(g, s)]]):.1f}")
    row('No effect on the next turn', lambda g, s: pct([eff(t) == (0, 0, 0) for t in S[(g, s)]]))
    row('Zone cells the enemy could enter without it', lambda g, s: f1(m([t['zone_threat'] for t in S[(g, s)]])))
    row('On a frontier cell', lambda g, s: pct([t['frontier'] for t in S[(g, s)]]))
    row('2 steps from the enemy', lambda g, s: pct([t['d_enemy'] == 2 for t in S[(g, s)]]))
    row('4 steps or more', lambda g, s: pct([t['d_enemy'] >= 4 for t in S[(g, s)]]))
    row('Within 3 steps of own HQ', lambda g, s: pct([t['d_hq'] <= 3 for t in S[(g, s)]]))
    row('A joint in its zone', lambda g, s: pct([t['joint'] for t in S[(g, s)]]))
    row('3+ of its zone already protected', lambda g, s: pct([t['overlap'] >= 3 for t in S[(g, s)]]))
    row('Zone size (cells it protects)', lambda g, s: f1(m([t['zone'] for t in S[(g, s)]])))
    row('Two or more towers in the ply', lambda g, s: pct([t['built_this_ply'] >= 2 for t in S[(g, s)]]))
    for k, lab in ((0, 1), (2, 3), (4, 5)):
        row(f'Standing {lab} turn(s) later', lambda g, s, k=k: pct([t['fate'][k] in ('stand', 'stand-inactive') for t in S[(g, s)] if t['fate'][k]]))
    row('Taken within 1 turn', lambda g, s: pct([t['fate'][0] == 'taken' for t in S[(g, s)] if t['fate'][0]]))
    row('Zone kept 5 turns later', lambda g, s: pct([t['zone_kept5'] for t in S[(g, s)] if t['zone_kept5'] is not None]))
    row('Won the game', lambda g, s: pct([t['won'] for t in S[(g, s)]]))
