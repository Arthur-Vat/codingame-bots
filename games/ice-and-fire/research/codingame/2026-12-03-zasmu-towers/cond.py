"""Towers at game turns 7 to 14 by the material lead at build and by placement."""
import pickle, collections
T = pickle.load(open('towers.pkl', 'rb')); R = pickle.load(open('rows.pkl', 'rb'))
lead = {(r['game'], r['ply']): r['material'] - r['op_material'] for r in R}
for t in T: t['lead'] = lead.get((t['game'], t['ply']))
def m(v): return sum(v)/len(v) if v else float('nan')
def show(name, S):
    if not S: return
    st5 = [t['fate'][4] in ('stand','stand-inactive') for t in S if t['fate'][4]]
    zk = [t['zone_kept5'] for t in S if t['zone_kept5'] is not None]
    print(f"| {name} | {len(S)} | {100*m(st5):.0f}% | {100*m(zk):.0f}% | {m([t['cut_wo']-t['cut_w'] for t in S]):.2f} | {m([t['reach_wo']-t['reach_w'] for t in S]):.2f} | {100*m([t['won'] for t in S]):.0f}% |")
G = {'zasmu': lambda t: t['grp']=='zasmu', 'us (v034-v037)': lambda t: t['grp']!='zasmu'}
for lo, hi in ((7, 10), (11, 14)):
    print(f'\n### Built at game turns {lo} to {hi}\n')
    print('| Group, lead, placement | Towers | Standing 5 turns later | Zone kept 5 turns later | Cut cells saved | Reach cells saved | Won |')
    print('| --- | ---: | ---: | ---: | ---: | ---: | ---: |')
    for gn, gf in G.items():
        for ln, l0, l1 in (('lead -30 or less', -999, -30), ('lead -29 to +29', -29, 29), ('lead +30 or more', 30, 999)):
            for pn, pf in (('frontier', lambda t: t['frontier']), ('2 steps', lambda t: t['d_enemy']==2), ('3+ steps', lambda t: t['d_enemy']>=3)):
                S = [t for t in T if gf(t) and lo <= t['turn'] <= hi and t['lead'] is not None and l0 <= t['lead'] <= l1 and pf(t)]
                show(f'{gn}, {ln}, {pn}', S)
