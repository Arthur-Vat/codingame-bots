"""Where the threat behind a lost trade came from. With v038's search as the
judge, the damage it modeled from zasmu's worst reply (worst case less the
position before the reply, evaluation units, more negative = worse):
  A: start of our turn t-1 (had we passed then)
  B: after our move of turn t-1
  C: start of our turn t (had we passed), after zasmu's turn t-1 (its moves,
     trainings and the gold it kept)
  D: after our move of turn t; then the damage done.
Lost trades against other contact turns, material values only; intervals
from resampling games."""
import csv, pickle, random, collections, numpy as np
T = pickle.load(open('turns.pkl','rb'))
P = {(r['game_id'], int(r['turn'])): r for r in csv.DictReader(open('sur38/rows.csv'))}
W = {(r['game_id'], int(r['turn'])): r for r in csv.DictReader(open('sur38pass/rows.csv'))}
def ok(r): return r is not None and all(abs(int(r[k]))<2500 for k in ('expected','actual','pass'))
def dmg(r): return int(r['expected'])-int(r['pass'])
S=[o for o in T if 6<=o['turn']<=30 and (o['now']['red_contact']>0 or o['now']['blue_contact']>0)]
rows=[]
for o in S:
    g,t=o['game'],o['turn']
    rs=[W.get((g,t-1)),P.get((g,t-1)),W.get((g,t)),P.get((g,t))]
    if not all(ok(r) for r in rs): continue
    A,B,C,D=[dmg(r) for r in rs]
    done=int(P[(g,t)]['actual'])-int(P[(g,t)]['pass'])
    lost=(o['nxt']['red_exchange']-o['now']['red_exchange'])<=-20
    rows.append(dict(game=g,lost=lost,A=A,B=B,C=C,D=D,done=done,our=B-A,their=C-B,kept=o['now']['blue_kept_share']))
games=sorted({r['game'] for r in rows}); by=collections.defaultdict(list)
for r in rows: by[r['game']].append(r)
rng=random.Random(7); boots=[[by[rng.choice(games)] for _ in games] for _ in range(1000)]
def ci(sel,key,stat=np.mean):
    v=stat([r[key] for r in rows if sel(r)])
    bs=[stat([r[key] for g in b for r in g if sel(r)]) for b in boots]
    lo,hi=np.percentile(bs,[2.5,97.5]); return f'{v:.0f} [{lo:.0f}, {hi:.0f}]'
L=lambda r:r['lost']; N=lambda r:not r['lost']
print(f'turns: lost trades {sum(map(L,rows))}, other contact turns {sum(map(N,rows))} (both turns judged, material)')
print('| Damage modeled (mean, evaluation units) | Lost trades | Other contact turns |\n| --- | ---: | ---: |')
for lab,k in (('A: start of turn t-1','A'),('B: after our move of t-1','B'),('C: start of turn t, after zasmu\'s turn','C'),('D: after our move of t','D'),('damage done by zasmu\'s reply','done'),('our move of t-1 (B - A)','our'),('zasmu\'s turn t-1 (C - B)','their')):
    print(f'| {lab} | {ci(L,k)} | {ci(N,k)} |')
for lab,sel in (('lost trades',L),('other',N)):
    xs=[r for r in rows if sel(r)]
    print(f'{lab}: our t-1 move raised the threat (B < A - 20) in {100*np.mean([r["B"]<r["A"]-20 for r in xs]):.0f}%, lowered it (B > A + 20) in {100*np.mean([r["B"]>r["A"]+20 for r in xs]):.0f}%; zasmu\'s turn raised it (C < B - 20) in {100*np.mean([r["C"]<r["B"]-20 for r in xs]):.0f}%')
