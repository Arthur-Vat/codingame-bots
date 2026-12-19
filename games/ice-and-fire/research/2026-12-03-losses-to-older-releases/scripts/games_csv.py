"""One row per loss of v038: its class (classify.py's classes.json), its
decisive moment, and what `surprise` said before it; for games.csv."""
import csv,collections,glob,json,sys
import slides
w=csv.writer(sys.stdout); w.writerow(['game','opponent','seat','class','turning_point','last_turn','decisive_kind','decisive_ply','before_it','cut_ply','cut_surprise'])
for v in sys.argv[1:]:
    plies=collections.defaultdict(list)
    for l in open(f'all-{v}.surprise'):
        f=l.rstrip().split('\t'); plies[f[0]].append((int(f[1]),int(f[2].split('=')[1]),int(f[3].split('=')[1])))
    cs={}
    for l in open(f'cuts-{v}.surprise'):
        f=l.rstrip().split('\t'); e=int(f[2].split('=')[1]); a=int(f[3].split('=')[1]); cs[f[0]]='missed' if a-e<=-50 else 'foreseen'
    cls={r['name']:r for r in json.load(open(f'gf-{v}/classes.json'))}
    for sp in sorted(glob.glob(f'gf-{v}/*.summary.json')):
        s=json.load(open(sp)); me=s['players'].index('v038'); r=cls[s['name']]
        m=[x for x in s['moments'] if x['favours']!=me and x['kind'] in ('large cut','HQ threat','debt')]
        lc=[x for x in s['moments'] if x['favours']!=me and x['kind']=='large cut']
        kind,dp,before='','',''
        if m:
            kind,dp=m[0]['kind'],int(m[0]['ply']); ps=[x for x in plies.get(s['name'],[]) if x[0]<dp]
            before='large miss' if any(a-e<=-100 for p,e,a in ps) else 'slide' if any(e<=-50 for p,e,a in ps) else 'neither'
        w.writerow([s['name'],v,r['seat'],r['cls'],r['tp'] or '',r['last'],kind,dp,before,int(lc[0]['ply']) if lc else '',cs.get(s['name'],'')])
