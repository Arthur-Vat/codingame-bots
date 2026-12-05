"""Signs before lost trades: among v038's turns 5-30 against zasmu with units
in contact, the share of turns whose full turn (our ply, zasmu's reply) lost
20 or more of unit exchange (training cost), by each metric at the start of
our ply; AUC per metric with a 95% interval from resampling games."""
import pickle, random, collections
import numpy as np
T = pickle.load(open('turns.pkl', 'rb'))
S = [o for o in T if 5 <= o['turn'] <= 30 and (o['now']['red_contact'] > 0 or o['now']['blue_contact'] > 0)]
for o in S:
    o['dx'] = o['nxt']['red_exchange'] - o['now']['red_exchange']
    o['lost'] = o['dx'] <= -20
n = o_now = None
F = {
 'zasmu gold': lambda o: o['now']['blue_gold'],
 'our cells zasmu can take or cut with its gold (blue_can_cut)': lambda o: o['now']['blue_can_cut'],
 'our cells exposed to 30 gold': lambda o: o['now']['red_exposed30'],
 'our cells exposed to 50 gold': lambda o: o['now']['red_exposed50'],
 'zasmu units next to our cells': lambda o: o['now']['red_contact'],
 'our units next to its cells': lambda o: o['now']['blue_contact'],
 'zasmu level 3 units': lambda o: o['now']['blue_level3'],
 'our level 3 units': lambda o: o['now']['red_level3'],
 'zasmu level 2+3 minus ours': lambda o: o['now']['blue_level2'] + o['now']['blue_level3'] - o['now']['red_level2'] - o['now']['red_level3'],
 'our frontier joints': lambda o: o['now']['red_frontier_joints'],
 'our empty joints': lambda o: o['now']['red_empty_joints'],
 'our largest single cut': lambda o: o['now']['red_max_cut'],
 'our units on the frontier': lambda o: o['now']['red_frontier_units'],
 'our gold': lambda o: o['now']['red_gold'],
 'zasmu kept share last turn': lambda o: o['now']['blue_kept_share'],
 'zasmu gold rise since our last turn': lambda o: o['now']['blue_gold'] - o['prev']['blue_gold'] if o['prev'] else 0,
 'our cells zasmu could cut, rise since last turn': lambda o: o['now']['blue_can_cut'] - o['prev']['blue_can_cut'] if o['prev'] else 0,
 'what we can take or cut (red_can_cut)': lambda o: o['now']['red_can_cut'],
 'our tower cover': lambda o: o['now']['red_tower_cover'],
 'material lead': lambda o: o['now']['red_material'] - o['now']['blue_material'],
 'income lead': lambda o: o['now']['red_income'] - o['now']['blue_income'],
 'game turn': lambda o: o['turn'],
}
games = sorted({o['game'] for o in S})
by = collections.defaultdict(list)
for o in S: by[o['game']].append(o)

def auc(xs, ys):
    xs = np.asarray(xs, float); ys = np.asarray(ys, bool)
    p, q = xs[ys], xs[~ys]
    if len(p) == 0 or len(q) == 0: return float('nan')
    r = np.argsort(np.argsort(np.r_[p, q], kind='mergesort'), kind='mergesort').astype(float)
    # average ranks for ties
    allv = np.r_[p, q]; order = np.argsort(allv, kind='mergesort'); ranks = np.empty(len(allv))
    i = 0
    while i < len(allv):
        j = i
        while j + 1 < len(allv) and allv[order[j + 1]] == allv[order[i]]: j += 1
        ranks[order[i:j + 1]] = (i + j) / 2 + 1; i = j + 1
    return (ranks[:len(p)].sum() - len(p) * (len(p) + 1) / 2) / (len(p) * len(q))

rng = random.Random(1)
B = 1000
boots = [[by[g] for g in (rng.choice(games) for _ in games)] for _ in range(B)]
print(f'{len(S)} turns with contact, turns 5-30, {len(games)} games; lost trades {sum(o["lost"] for o in S)} ({100*np.mean([o["lost"] for o in S]):.0f}%)')
print('| Sign at the start of our turn | AUC [95%] | lost-trade rate: lowest third / highest third |')
print('| --- | --- | --- |')
for name, f in F.items():
    xs = [f(o) for o in S]; ys = [o['lost'] for o in S]
    a = auc(xs, ys)
    bs = []
    for bt in boots:
        flat = [o for g in bt for o in g]
        bs.append(auc([f(o) for o in flat], [o['lost'] for o in flat]))
    lo, hi = np.percentile(bs, [2.5, 97.5])
    q1, q2 = np.percentile(xs, [33.3, 66.7])
    low = [y for x, y in zip(xs, ys) if x <= q1]; high = [y for x, y in zip(xs, ys) if x > q2]
    hr = f'{100*np.mean(high):.0f}%' if high else '-'
    print(f'| {name} | {a:.2f} [{lo:.2f}, {hi:.2f}] | {100*np.mean(low):.0f}% / {hr} |')
