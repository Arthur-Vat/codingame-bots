"""Splits a match's records (the arena's --records folder) into v038's losses
(loss-<opponent>/, every one) and wins (win-<opponent>/, 200 drawn with seed 2)."""
import glob,json,os,random,sys
rec,opp=sys.argv[1],sys.argv[2]
os.makedirs(f'loss-{opp}',exist_ok=True); os.makedirs(f'win-{opp}',exist_ok=True)
random.seed(2); wins=[]
for p in sorted(glob.glob(f'{rec}/*.json')):
    d=json.load(open(p)); me=[x['name'] for x in d['players']].index('v038')
    q=os.path.basename(p)
    if d['winner']!=me: os.link(p,f'loss-{opp}/{q}') if not os.path.exists(f'loss-{opp}/{q}') else None
    else: wins.append(p)
for p in random.sample(wins,200):
    q=f'win-{opp}/'+os.path.basename(p)
    if not os.path.exists(q): os.link(p,q)
