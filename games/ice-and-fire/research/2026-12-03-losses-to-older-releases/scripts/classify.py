"""Classifies v038's losses as the CodinGame lost-games study did
(research/codingame/2026-11-30-lost-games.md): the turning point is the first
game turn at whose end our material lead is -40 or less and stays below -20;
classes by the 3 turns before it."""
import csv,glob,json,sys,collections,statistics
gdir=sys.argv[1]; ME='v038'
rows=[]
for sp in sorted(glob.glob(gdir+'/*.summary.json')):
    s=json.load(open(sp)); me=s['players'].index(ME); col=['red','blue'][me]; op=['red','blue'][1-me]
    plies=list(csv.DictReader(open(sp.replace('.summary.json','.csv'))))
    if 'timed out' in s['end'] and s['end'].startswith(col):
        rows.append(dict(name=s['name'],seat=col,cls='T',tp=None,last=s['last_turn'])); continue
    # lead at the start of the last ply of each game turn (blue's)
    by_turn={}
    for r in plies:
        t=int(r['turn']); by_turn[t]=r   # last ply of the turn
    turns=sorted(by_turn)
    lead={t:float(by_turn[t][col+'_material'])-float(by_turn[t][op+'_material']) for t in turns}
    cells={t:float(by_turn[t][col+'_cells']) for t in turns}
    tp=None
    for t in turns:
        if lead[t]<=-40 and all(lead[u]<-20 for u in turns if u>=t): tp=t; break
    # largest loss of our cells in one opponent ply, 3 turns before tp through tp;
    # a row holds the metrics at the start of its ply, so the opponent's ply
    # shows in the row after it, where we are to act
    def cut_in(a,b):
        best=0; prev=None
        for r in plies:
            t=int(r['turn']); c=float(r[col+'_cells'])
            if prev is not None and r['to_act']==col and a<=t<=b: best=max(best,prev-c)
            prev=c
        return best
    if tp is None: cls='D'; before=None; cut=0
    else:
        before=lead.get(tp-3, 0); cut=cut_in(tp-3,tp)
        if tp<=11: cls='A'
        elif before>=-10 and cut>=8: cls='B'
        elif cut<5: cls='C'
        else: cls="C'"
    moments=[m for m in s['moments'] if m['favours']!=me and m['kind'] in ('large cut','HQ threat','debt')]
    first=moments[0] if moments else None
    rows.append(dict(name=s['name'],seat=col,cls=cls,tp=tp,last=s['last_turn'],before=before,cut=cut,
        lead8=lead.get(8),cells8=cells.get(8),first=(first['kind'],int(first['ply'])//2) if first else None))
c=collections.Counter(r['cls'] for r in rows); print('losses',len(rows),dict(sorted(c.items())))
print('by seat',dict(collections.Counter((r['cls'],r['seat']) for r in rows)))
tps=[r['tp'] for r in rows if r['tp']]; print('turning point turn: median',statistics.median(tps) if tps else None, 'quartiles',statistics.quantiles(tps,n=4) if len(tps)>3 else tps)
l8=[r['lead8'] for r in rows if r.get('lead8') is not None]; print('our material lead at turn 8: median',statistics.median(l8), 'share behind by 20+', round(sum(x<=-20 for x in l8)/len(l8),2))
print('first decisive moment against us:',dict(collections.Counter(r['first'][0] for r in rows if r.get('first'))))
json.dump(rows,open(gdir+'/classes.json','w'),indent=0)
