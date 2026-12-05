"""Lost-trade rate by zasmu's kept share in its last turn, with 95% intervals
from resampling games; and how the lost trades lost (cut off or taken)."""
import pickle, random, collections, numpy as np
T = pickle.load(open('turns.pkl','rb'))
S=[o for o in T if 5<=o['turn']<=30 and (o['now']['red_contact']>0 or o['now']['blue_contact']>0) and o['mid']]
for o in S: o['lost']=(o['nxt']['red_exchange']-o['now']['red_exchange'])<=-20
def band(o):
    k=o['now']['blue_kept_share']
    return 'kept under 50%' if k<50 else ('kept 50% to 89%' if k<90 else 'kept 90% or more')
games=sorted({o['game'] for o in S}); by=collections.defaultdict(list)
for o in S: by[o['game']].append(o)
rng=random.Random(3); B=[[by[rng.choice(games)] for _ in games] for _ in range(1000)]
print('| zasmu in its last turn | Turns | Lost trades [95%] | Their gold at our turn (median) |\n| --- | ---: | --- | ---: |')
for b in ('kept under 50%','kept 50% to 89%','kept 90% or more'):
    xs=[o for o in S if band(o)==b]; r=np.mean([o['lost'] for o in xs])
    bs=[]
    for bt in B:
        f=[o['lost'] for g in bt for o in g if band(o)==b]
        if f: bs.append(np.mean(f))
    lo,hi=np.percentile(bs,[2.5,97.5])
    print(f'| {b} | {len(xs)} | {100*r:.0f}% [{100*lo:.0f}, {100*hi:.0f}] | {np.median([o["now"]["blue_gold"] for o in xs]):.0f} |')
L=[o for o in S if o['lost']]
cut=sum(o['nxt']['blue_cum_killed_cut']-o['mid']['blue_cum_killed_cut'] for o in L); fight=sum(o['nxt']['blue_cum_killed_fight']-o['mid']['blue_cum_killed_fight'] for o in L)
none=sum(o['nxt']['red_cum_killed']==o['now']['red_cum_killed'] for o in L)
print(f'\nLost trades in which we removed no unit that turn: {none} of {len(L)} ({100*none/len(L):.0f}%)')
print(f'\nLost trades: {len(L)}; our units lost on zasmu\'s ply: {100*cut/(cut+fight):.0f}% cut off, {100*fight/(cut+fight):.0f}% taken in fights (training cost)')
for b in ('kept under 50%','kept 90% or more'):
    xs=[o for o in L if band(o)==b]
    c=sum(o['nxt']['blue_cum_killed_cut']-o['mid']['blue_cum_killed_cut'] for o in xs); f=sum(o['nxt']['blue_cum_killed_fight']-o['mid']['blue_cum_killed_fight'] for o in xs)
    sp=np.median([o['nxt']['blue_spent_units'] for o in xs])
    print(f'  after zasmu {b}: {len(xs)} lost trades, {100*c/max(1,c+f):.0f}% of the loss cut off, median lost {np.median([o["now"]["red_exchange"]-o["nxt"]["red_exchange"] for o in xs]):.0f}, zasmu spent on units in that reply (median) {sp:.0f}')
# is the share of turns where zasmu kept >=90% different in wins and losses?
for w in (True,False):
    xs=[o for o in S if o['won']==w]
    print(f'{"won" if w else "lost"} games: zasmu kept 90% or more in {100*np.mean([band(o)=="kept 90% or more" for o in xs]):.0f}% of contact turns')
