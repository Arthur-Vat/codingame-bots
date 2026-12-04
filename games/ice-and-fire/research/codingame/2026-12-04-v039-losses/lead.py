"""Our active cells less the opponent's at the start of game turns 8 to 14, by our
seat and the result: the mean, and the share of games 5 or more behind or ahead.
Usage as by_seat.py: python3 lead.py G..."""
import csv,glob,json,os,sys,collections
SIDES=('red','blue')
def load(grp):
    out=[]
    for path in sorted(glob.glob(f'gf{grp}/*.csv')):
        rec=json.load(open(f'rec{grp}/'+os.path.basename(path)[:-4]+'.json'))
        seat=next(i for i,p in enumerate(rec['players']) if p['name']=='Tarleya')
        opp=[p['name'] for p in rec['players'] if p['name']!='Tarleya'][0]
        first={}
        for r in csv.DictReader(open(path)): first.setdefault(int(r['turn']),r)
        out.append((seat, rec['winner']==seat, opp, first))
    return out
for grp in sys.argv[1:]:
    g=load(grp); print(f'\n## {grp}')
    for t in (8,10,12,14):
        for seat in (0,1):
            for won in (False,True):
                h=[x for x in g if x[0]==seat and x[1]==won and t in x[3]]
                us,th=SIDES[seat],SIDES[1-seat]
                d=[float(x[3][t][f'{us}_cells'])-float(x[3][t][f'{th}_cells']) for x in h]
                if not d: continue
                b=sum(1 for v in d if v<=-5); a=sum(1 for v in d if v>=5)
                print(f't{t} {us:4s} {"win " if won else "loss"} n={len(d):3d} mean lead {sum(d)/len(d):+5.1f}  behind>=5: {100*b/len(d):3.0f}%  ahead>=5: {100*a/len(d):3.0f}%')
