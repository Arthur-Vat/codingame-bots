"""Joins the units each of zasmu's replies cut off (kills.csv) with what our search expected (surprise rows.csv). Usage: python3 replies.py DIR"""
import csv,statistics as st,collections,sys,os
D=sys.argv[1]  # the folder with route/kills.csv and surprise/rows.csv
K={}
for r in csv.DictReader(open(os.path.join(D,'route/kills.csv'))):
    K[(r['game_id'],int(r['side']),int(r['turn']))]=r
rows=[]
for r in csv.DictReader(open(os.path.join(D,'surprise/rows.csv'))):
    if r['opponent']!='zasmu': continue
    seat=int(r['seat']); t=int(r['turn'])
    k=K.get((r['game_id'],1-seat,t if seat==0 else t+1))
    if not k: continue
    r['killed']=sum(int(k[f'killed_l{i}']) for i in (1,2,3)); r['cutu']=sum(int(k[f'cut_l{i}']) for i in (1,2,3))
    for c in ('surprise','taken','cut','units_lost','moves','without_moves','finder','finder_wide','train1','train2','train3','expected','actual','modeled','wall','wall_moves','wall_front'):
        r[c]=int(r[c])
    r['same']=r['same_reply']=='true'
    rows.append(r)
print('zasmu replies joined:',len(rows))
def b(t): return '7-12' if t<=12 else ('13-20' if t<=20 else '21+')
def desc(name,rs):
    if not rs: return
    n=len(rs)
    dmg=lambda r:r['taken']+r['cut']
    print(f"\n{name}: {n} plies")
    print(f"  units cut off {st.mean(r['cutu'] for r in rs):.2f}, killed {st.mean(r['killed'] for r in rs):.2f}; cells taken {st.mean(r['taken'] for r in rs):.1f}, cells cut off {st.mean(r['cut'] for r in rs):.1f}")
    print(f"  surprise mean {st.mean(r['surprise'] for r in rs):.1f}; <=-50 {100*sum(r['surprise']<=-50 for r in rs)/n:.0f}%; >=0 {100*sum(r['surprise']>=0 for r in rs)/n:.0f}%")
    print(f"  real reply among modeled {100*sum(r['same'] for r in rs)/n:.0f}%; replies modeled {st.mean(r['modeled'] for r in rs):.1f}")
    print(f"  reply had moves {100*sum(r['moves']>0 for r in rs)/n:.0f}%; damage without its moves < damage {100*sum(r['without_moves']<dmg(r) for r in rs)/n:.0f}%")
    print(f"  narrow finder >= damage {100*sum(r['finder']>=dmg(r) for r in rs)/n:.0f}%; wide >= damage {100*sum(r['finder_wide']>=dmg(r) for r in rs)/n:.0f}%; wall with one front move >= damage {100*sum(r['wall_front']>=dmg(r) for r in rs)/n:.0f}%")
    print(f"  trainings {st.mean(r['train1']+r['train2']+r['train3'] for r in rs):.2f} (l2 {st.mean(r['train2'] for r in rs):.2f}, l3 {st.mean(r['train3'] for r in rs):.2f}), moves {st.mean(r['moves'] for r in rs):.2f}")
for bk in ('7-12','13-20','21+'):
    rs=[r for r in rows if b(int(r['turn']))==bk]
    desc(f'turns {bk}, a reply that cut off our units', [r for r in rs if r['cutu']>0])
    desc(f'turns {bk}, killed only', [r for r in rs if r['cutu']==0 and r['killed']>0])
    desc(f'turns {bk}, no unit lost', [r for r in rs if r['cutu']==0 and r['killed']==0])

print('\n=== units cut off, turns 7-20, by what the search expected ===')
rs=[r for r in rows if 7<=int(r['turn'])<=20 and r['cutu']>0]
tot=sum(r['cutu'] for r in rs)
dmg=lambda r:r['taken']+r['cut']
groups=collections.OrderedDict()
groups['surprise >= 0 (a reply at least as bad was modeled)']=[r for r in rs if r['surprise']>=0]
groups['-50 < surprise < 0']=[r for r in rs if -50<r['surprise']<0]
groups['surprise <= -50']=[r for r in rs if r['surprise']<=-50]
for g,x in groups.items():
    u=sum(r['cutu'] for r in x)
    print(f"{g}: plies {len(x)}, units cut off {u} ({100*u/tot:.0f}%), needs its moves {100*sum(r['without_moves']<dmg(r) for r in x)/max(1,len(x)):.0f}%, narrow finder covers {100*sum(r['finder']>=dmg(r) for r in x)/max(1,len(x)):.0f}%, wide {100*sum(r['finder_wide']>=dmg(r) for r in x)/max(1,len(x)):.0f}%")
print('total units cut off', tot, 'in', len(rs), 'plies; zasmu plies turns 7-20:', sum(1 for r in rows if 7<=int(r['turn'])<=20))
# won/lost games
for w in ('true','false'):
    x=[r for r in rs if r['won']==w]
    print('our result',w,': plies with cut-offs',len(x),'units',sum(r['cutu'] for r in x), 'games', len({r['game_id'] for r in rows if r['won']==w}))
