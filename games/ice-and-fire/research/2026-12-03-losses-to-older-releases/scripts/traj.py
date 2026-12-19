"""Prints the median material lead of v038 by game turn in its losses, and
when and how large the first large cut against it was."""
import csv,glob,json,sys,collections,statistics,re
gdir=sys.argv[1]; ME='v038'
traj=collections.defaultdict(list); cutt=[]; sizes=[]
for sp in sorted(glob.glob(gdir+'/*.summary.json')):
    s=json.load(open(sp)); me=s['players'].index(ME); col=['red','blue'][me]; op=['red','blue'][1-me]
    if s['end'].startswith(col) and 'timed out' in s['end']: continue
    plies=list(csv.DictReader(open(sp.replace('.summary.json','.csv'))))
    by={}
    for r in plies: by[int(r['turn'])]=r
    for t in range(4,17):
        if t in by: traj[t].append(float(by[t][col+'_material'])-float(by[t][op+'_material']))
    m=[x for x in s['moments'] if x['favours']!=me and x['kind']=='large cut']
    if m:
        cutt.append(int(m[0]['ply'])//2+1)
        a,b=map(int,re.findall(r'from (\d+) to (\d+)',m[0]['text'])[0]); sizes.append(a-b)
print('median material lead (ours less theirs) at the start of the last ply of each game turn:')
print('  '+'  '.join(f'{t}:{statistics.median(v):+.0f}' for t,v in sorted(traj.items())))
print('first large cut: game turn median',statistics.median(cutt),'quartiles',statistics.quantiles(cutt,n=4),'cells lost median',statistics.median(sizes))
