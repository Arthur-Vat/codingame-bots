"""Our largest cut and the opponent's gold at the start of its plies of game
turns 8 to 11, in losses (first folder) and wins (second folder)."""
import csv,glob,json,sys,statistics
def stats(gdir):
    out={t:{'maxcut':[], 'share':[], 'gold':[], 'cancut':[]} for t in (8,9,10,11)}
    for sp in glob.glob(gdir+'/*.summary.json'):
        s=json.load(open(sp)); me=s['players'].index('v038'); col=['red','blue'][me]; op=['red','blue'][1-me]
        for r in csv.DictReader(open(sp.replace('.summary.json','.csv'))):
            t=int(r['turn'])
            if t in out and r['to_act']==op:   # start of the opponent's ply: what it can do to us
                c=float(r[col+'_cells']); mc=float(r[col+'_max_cut'])
                out[t]['maxcut'].append(mc); out[t]['share'].append(mc/max(c,1)); out[t]['gold'].append(float(r[op+'_gold'])); out[t]['cancut'].append(float(r[op+'_can_cut']))
    return out
L,W=stats(sys.argv[1]),stats(sys.argv[2])
print('at the start of the opponent'"'"'s ply, medians: losses | wins')
for t in (8,9,10,11):
    f=lambda d,k: statistics.median(d[t][k]) if d[t][k] else float('nan')
    print(f' turn {t}: our largest cut {f(L,"maxcut"):.0f} | {f(W,"maxcut"):.0f}; as a share of our cells {f(L,"share"):.2f} | {f(W,"share"):.2f}; their gold {f(L,"gold"):.0f} | {f(W,"gold"):.0f}; their can_cut {f(L,"cancut"):.0f} | {f(W,"cancut"):.0f}')
