"""Means at the start of chosen game turns, our side / the opponent's, by our seat
and the result. Usage, in a folder that holds recG/ (the records, `ice-and-fire-review
codingame --out recG`) and gfG/ (their game files, `ice-and-fire-review games --out gfG`)
for each group G given: python3 by_seat.py G... (for example 039r 038r)."""
import collections, csv, glob, json, os, sys
SIDES=('red','blue'); TURNS=(8,10,12,14,16,20)
COLS=('cells','income','gold','mines','level1','level2','level3','army','cum_captured','cum_killed_cut','max_cut','exposed30')
def load(grp):
    out=[]
    for path in sorted(glob.glob(f'gf{grp}/*.csv')):
        rec=json.load(open(f'rec{grp}/'+os.path.basename(path)[:-4]+'.json'))
        seat=next(i for i,p in enumerate(rec['players']) if p['name']=='Tarleya')
        rows=list(csv.DictReader(open(path))); first={}
        for r in rows: first.setdefault(int(r['turn']),r)
        out.append((seat, rec['winner']==seat, first))
    return out
for grp in sys.argv[1:]:
    games=load(grp)
    for seat in (0,1):
      for won in (False,True):
        g=[x for x in games if x[0]==seat and x[1]==won]
        print(f'\n### {grp} as {SIDES[seat]}, {"wins" if won else "losses"} ({len(g)})')
        print('| turn | n | '+' | '.join(COLS)+' |')
        for t in TURNS:
            h=[x[2][t] for x in g if t in x[2]]
            if not h: continue
            us,th=SIDES[seat],SIDES[1-seat]
            cells=[f"{sum(float(r[f'{us}_{c}'] or 0) for r in h)/len(h):.1f}/{sum(float(r[f'{th}_{c}'] or 0) for r in h)/len(h):.1f}" for c in COLS]
            print(f'| {t} | {len(h)} | '+' | '.join(cells)+' |')
