"""Lost trades: the search's worst modeled reply value for the turn played
against the same for a pass (WAIT), both by v038's search (codingame-surprise
and codingame-surprise --pass). Material values only."""
import csv, pickle, numpy as np, collections, random
T = pickle.load(open('turns.pkl','rb'))
P = {(r['game_id'], int(r['turn'])): r for r in csv.DictReader(open('sur38/rows.csv'))}
W = {(r['game_id'], int(r['turn'])): r for r in csv.DictReader(open('sur38pass/rows.csv'))}
S=[o for o in T if 5<=o['turn']<=30 and (o['now']['red_contact']>0 or o['now']['blue_contact']>0)]
def ok(r): return all(abs(int(r[k]))<2500 for k in ('expected','actual','pass'))
out={}
for lab,f in (('lost trades',lambda o:(o['nxt']['red_exchange']-o['now']['red_exchange'])<=-20),('other contact turns',lambda o:(o['nxt']['red_exchange']-o['now']['red_exchange'])>-20)):
    xs=[o for o in S if f(o) and (o['game'],o['turn']) in P and (o['game'],o['turn']) in W and ok(P[(o['game'],o['turn'])]) and ok(W[(o['game'],o['turn'])])]
    d=np.array([int(P[(o['game'],o['turn'])]['expected'])-int(W[(o['game'],o['turn'])]['expected']) for o in xs])
    dmg_play=np.array([int(P[(o['game'],o['turn'])]['expected'])-int(P[(o['game'],o['turn'])]['pass']) for o in xs])
    dmg_wait=np.array([int(W[(o['game'],o['turn'])]['expected'])-int(W[(o['game'],o['turn'])]['pass']) for o in xs])
    print(f'{lab}: {len(xs)}')
    print(f'  played turn better than a pass by the search\'s own worst case: {100*np.mean(d>0):.0f}%, equal {100*np.mean(d==0):.0f}%, worse {100*np.mean(d<0):.0f}%; median difference {np.median(d):+.0f}')
    print(f'  damage modeled from the reply (worst case less the position after our turn), median: played {np.median(dmg_play):.0f}, pass {np.median(dmg_wait):.0f}')
