"""zasmu's mines against ours, by seat: held, built, and the share of
affordable plies that build one; means at the start of the side's ply."""
import collections
from common import rows,G,SEAT,mean
games=collections.defaultdict(set)
for x in rows: games[(x['g'],x['seat'])].add(x['game'])
print('games by group and seat:',{k:len(v) for k,v in sorted(games.items())})
def med(v): return st.median(v) if v else float('nan')
# 1. mines held at the start of the side's ply, and mines built by then
print('\n## Mines on active cells at the start of the ply (mean)')
for seat in (0,1):
    print(SEAT[seat])
    for g in G:
        rr=[x for x in rows if x['g']==g and x['seat']==seat]
        by={}
        for t in (6,7,8,9,10,11,12,13,15,18): by[t]=[x['mines'] for x in rr if x['turn']==t]
        print(f'  {g:8s} '+' '.join(f'{t}:{mean(v):.2f}' for t,v in by.items()))
# 2. builds per game turn
print('\n## Mines built a ply (mean) by game turn')
for seat in (0,1):
    print(SEAT[seat])
    for g in G:
        rr=[x for x in rows if x['g']==g and x['seat']==seat]
        print(f'  {g:8s} '+' '.join(f"{t}:{mean([len(x['mine_cmds']) for x in rr if x['turn']==t]):.2f}" for t in range(3,19)))
# 3. decision at 8-15: gold>=15, free spot
print('\n## Game turns 8 to 15, plies with 15+ gold and a free spot at home: share that build a mine, by gold')
B=[(15,30),(30,50),(50,80),(80,10**9)]
for seat in (0,1):
    print(SEAT[seat])
    for g in G:
        rr=[x for x in rows if x['g']==g and x['seat']==seat and 8<=x['turn']<=15 and x['gold']>=15 and x['free_spots']>=1]
        out=[]
        for a,b in B:
            v=[x for x in rr if a<=x['gold']<b]
            out.append(f"{a}-{b if b<10**9 else '':}: {mean([len(x['mine_cmds'])>0 for x in v]):.2f} (n={len(v)})")
        print(f'  {g:8s} all {mean([len(x["mine_cmds"])>0 for x in rr]):.2f} (n={len(rr)}) | '+' | '.join(out))
# 4. free spots and income
print('\n## Game turns 8 to 15 (means at the start of the ply): free spots at home, income, cells, gold, upkeep')
for seat in (0,1):
    print(SEAT[seat])
    for g in G:
        for t in (8,10,12,14):
            rr=[x for x in rows if x['g']==g and x['seat']==seat and x['turn']==t]
            print(f'  {g:8s} t{t}: spots {mean([x["free_spots"] for x in rr]):.2f} mines {mean([x["mines"] for x in rr]):.2f} income {mean([x["income"] for x in rr]):.1f} cells {mean([x["cells"] for x in rr]):.1f} gold {mean([x["gold"] for x in rr]):.1f} upkeep {mean([x["upkeep"] for x in rr]):.1f} units {mean([x["units"] for x in rr]):.1f}')
