"""zasmu's mines in won and lost games, what rich plies spend on, the
mines lost, and the trainings by level, at game turns 8 to 15."""
import collections
from common import rows,G,SEAT,mean
by=collections.defaultdict(dict)
for x in rows: by[(x['game'],x['seat'])][x['turn']]=x
# a. mines in wins and losses
print('## Mines at the start of game turn 12 and 15, in won and lost games')
for seat in (0,1):
    for g in G:
        for won in (True,False):
            v12=[d[12]['mines'] for (gm,s),d in by.items() if s==seat and 12 in d and d[12]['g']==g and d[12]['won']==won]
            v15=[d[15]['mines'] for (gm,s),d in by.items() if s==seat and 15 in d and d[15]['g']==g and d[15]['won']==won]
            print(f"  {SEAT[seat]} {g:8s} {'won ' if won else 'lost'}: t12 {mean(v12):.2f} (n={len(v12)})  t15 {mean(v15):.2f} (n={len(v15)})")
# b. what the gold was for, turns 8-15, 50+ gold and a free spot, no mine
print('\n## Turns 8-15, 50+ gold and a free spot: share of plies that build a mine, train or build a tower, the gold spent, whether a strike on the HQ was affordable (hq_gap 0)')
for seat in (0,1):
    for g in G:
        rr=[x for x in rows if x['g']==g and x['seat']==seat and 8<=x['turn']<=15 and x['gold']>=50 and x['free_spots']>=1]
        if not rr: continue
        spent=lambda x: 15*len(x['mine_cmds'])+15*x['towers_built']+10*sum(x['trains'])
        print(f"  {SEAT[seat]} {g:8s} n={len(rr)}: mine {mean([len(x['mine_cmds'])>0 for x in rr]):.2f} train {mean([len(x['trains'])>0 for x in rr]):.2f} tower {mean([x['towers_built']>0 for x in rr]):.2f} gold spent {mean([spent(x) for x in rr]):.0f} of {mean([x['gold'] for x in rr]):.0f}; hq_gap 0: {mean([x['hq_gap']==0 for x in rr]):.2f}; their gold {mean([x['op_gold'] for x in rr]):.0f}; exposed30 {mean([x['exposed30'] for x in rr]):.1f}")
# c. mines lost: a side's mine count drops between its plies
print('\n## Mines lost (count falls from one ply of the side to its next), game turns 8-20, per game')
for seat in (0,1):
    for g in G:
        lost=0; n=0
        for (gm,s),d in by.items():
            if s!=seat or 8 not in d or d[8]['g']!=g: continue
            n+=1
            for t in range(8,20):
                if t in d and t+1 in d: lost+=max(0,d[t]['mines']+len(d[t]['mine_cmds'])-d[t+1]['mines'])
        print(f'  {SEAT[seat]} {g:8s}: {lost/n:.2f} a game (n={n})')
# d. levels trained 8-15 and upkeep
print('\n## Trainings at turns 8-15 a ply, by level')
for seat in (0,1):
    for g in G:
        rr=[x for x in rows if x['g']==g and x['seat']==seat and 8<=x['turn']<=15]
        c=collections.Counter(l for x in rr for l in x['trains'])
        print(f"  {SEAT[seat]} {g:8s}: L1 {c[1]/len(rr):.2f} L2 {c[2]/len(rr):.2f} L3 {c[3]/len(rr):.2f}; towers {mean([x['towers_built'] for x in rr]):.2f}; mines {mean([len(x['mine_cmds']) for x in rr]):.2f}")
