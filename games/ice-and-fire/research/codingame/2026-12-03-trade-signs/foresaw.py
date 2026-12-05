"""Did v038's own search foresee the lost trades? Joins the lost trades of
signs.py (turns 5-30 with contact, zasmu's reply cost us 20 or more of unit
exchange more than we took) with codingame-surprise's rows (judge: v038's
analysis build) at our ply of that turn. Surprise = actual - expected, in
evaluation units; foreseen above -20, missed at -50 or below."""
import csv, pickle, collections, random, numpy as np
T = pickle.load(open('turns.pkl','rb'))
R = {}
for r in csv.DictReader(open('sur38/rows.csv')):
    R[(r['game_id'], int(r['turn']))] = r
S=[o for o in T if 5<=o['turn']<=30 and (o['now']['red_contact']>0 or o['now']['blue_contact']>0)]
for o in S:
    o['lost']=(o['nxt']['red_exchange']-o['now']['red_exchange'])<=-20
    o['r']=R.get((o['game'],o['turn']))
def cls(r):
    e,a=int(r['expected']),int(r['actual'])
    if abs(e)>=2500 or abs(a)>=2500: return 'HQ threat or beyond material'
    s=a-e
    return 'foreseen (surprise above -20)' if s>-20 else ('partly (-50 to -20)' if s>-50 else 'missed (-50 or below)')
for name,grp in (('lost trades',[o for o in S if o['lost']]),('other contact turns',[o for o in S if not o['lost']])):
    J=[o for o in grp if o['r']]
    c=collections.Counter(cls(o['r']) for o in J)
    print(f'{name}: {len(grp)}, judged {len(J)} (the rest: our ply not judged, e.g. a lethal plan)')
    for k in ('foreseen (surprise above -20)','partly (-50 to -20)','missed (-50 or below)','HQ threat or beyond material'):
        print(f'  {k}: {c[k]} ({100*c[k]/len(J):.0f}%)')
L=[o for o in S if o['lost'] and o['r'] and cls(o['r'])!='HQ threat or beyond material']
print('\nLost trades, judged, material values:', len(L))
print('  median expected (what the search thought the turn would cost, evaluation units):', np.median([int(o['r']['expected']) for o in L]))
print('  median actual:', np.median([int(o['r']['actual']) for o in L]), ' median surprise:', np.median([int(o['r']['actual'])-int(o['r']['expected']) for o in L]))
print('  real reply among those the search modeled:', sum(o['r']['same_reply']=='yes' for o in L))
# for missed: cause, by the README's order
def cause(r):
    taken,cut=int(r['taken']),int(r['cut'])
    if taken+cut==0: return 'no cell of ours removed'
    wm=int(r['without_moves'])
    if wm*2 < taken+cut: return 'moves needed'
    if int(r['finder'])>=taken+cut: return 'trainings alone; the search finder finds as many'
    if int(r['finder_wide'])>=taken+cut: return 'trainings alone; only the wide finder'
    return 'trainings alone; neither finder'
for lab in ('missed (-50 or below)','partly (-50 to -20)','foreseen (surprise above -20)'):
    xs=[o for o in L if cls(o['r'])==lab]
    print(f'\n{lab}: {len(xs)}; mean units lost {np.mean([int(o["r"]["units_lost"]) for o in xs]):.0f}, cells taken {np.mean([int(o["r"]["taken"]) for o in xs]):.1f}, cut {np.mean([int(o["r"]["cut"]) for o in xs]):.1f}, zasmu kept 90%+ before: {100*np.mean([o["now"]["blue_kept_share"]>=90 for o in xs]):.0f}%')
    for k,v in collections.Counter(cause(o['r']) for o in xs).most_common(): print(f'    {k}: {v}')
# what the search thought of the alternatives: the pass value
print('\nForeseen lost trades: the search\'s value of passing (WAIT) vs the turn played, median:', 
      np.median([int(o['r']['pass']) for o in L if cls(o['r']).startswith('foreseen')]), np.median([int(o['r']['expected']) for o in L if cls(o['r']).startswith('foreseen')]))
