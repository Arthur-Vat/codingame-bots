"""At the start of each slide (our first ply after the last one expected at
0 or better), ours less the opponent's, against wins at the same turns."""
import csv,glob,json,statistics,collections,sys,zlib
import slides
M=['gold','income','cells','units','level2','level3','mines','towers','material','spent_units','spent_buildings','max_cut','can_cut']
def row_at(name,gdir,turn,col,op,tag):
    for r in csv.DictReader(open(f'{gdir}/{name}.csv')):
        if int(r['turn'])==turn and r['to_act']==col: return {k:float(r[f'{col}_{k}'])-float(r[f'{op}_{k}']) for k in M} | {'our_gold':float(r[f'{col}_gold']),'their_gold':float(r[f'{op}_gold'])}
for v in sys.argv[1:]:
    sl=slides.load(v); L=collections.defaultdict(list); W=collections.defaultdict(list); turns=[]
    for name,(cp,ps) in sl.items():
        ok=[p for p,e,a in ps if e>=0 and p<cp]
        if not ok: continue
        t0=ok[-1]//2+1; turns.append(t0)
        s=json.load(open(f'gf-{v}/{name}.summary.json')); me=s['players'].index('v038'); col,op=['red','blue'][me],['red','blue'][1-me]
        r=row_at(name,f'gf-{v}',t0,col,op,'L')
        if r:
            for k,x in r.items(): L[k].append(x)
    # wins at the same turns
    for sp in glob.glob(f'gw-{v}/*.summary.json'):
        s=json.load(open(sp)); me=s['players'].index('v038'); col,op=['red','blue'][me],['red','blue'][1-me]
        t0=turns[zlib.crc32(sp.encode())%len(turns)]   # a slide start turn, drawn by name
        r=row_at(s['name'],f'gw-{v}',t0,col,op,'W')
        if r:
            for k,x in r.items(): W[k].append(x)
    print(f'{v}: {len(L["gold"])} slides, start at game turn median {statistics.median(turns)}; at our ply then, ours less theirs (median): slides | wins at the same turns')
    for k in list(M)+['our_gold','their_gold']:
        print(f'   {k:16s} {statistics.median(L[k]):+7.1f} | {statistics.median(W[k]):+7.1f}')
