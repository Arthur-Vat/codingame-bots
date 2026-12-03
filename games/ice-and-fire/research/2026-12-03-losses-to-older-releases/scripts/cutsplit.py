"""The opponent's first large cut, split by the plan bot's `surprise` on our
ply before it: missed (the real reply scored 50 or more below the expected
score) or foreseen; what the cut was made of in each group."""
import json,os,statistics,sys,glob
v=sys.argv[1]
sur={}
for l in open(f'cuts-{v}.surprise'):
    f=l.rstrip().split('\t'); kv=dict(x.split('=') for x in f[2:]); sur[f[0]]=(int(kv['expected']),int(kv['actual']),kv['same_reply'])
G={'missed':[], 'foreseen':[]}
for sp in glob.glob(f'gf-{v}/*.summary.json'):
    s=json.load(open(sp)); me=s['players'].index('v038')
    m=[x for x in s['moments'] if x['favours']!=me and x['kind']=='large cut']
    if not m or s['name'] not in sur: continue
    e,a,same=sur[s['name']]
    rec=json.load(open(f'loss-{v}/{s["name"]}.json')); cmds=rec['turns'][int(m[0]['ply'])][0]['lines'][0].split(';')
    tr=[c for c in cmds if c.startswith('TRAIN')]
    G['missed' if a-e<=-50 else 'foreseen'].append(dict(e=e,a=a,tr=len(tr),l3=sum(c.split()[1]=='3' for c in tr),mv=sum(c.startswith('MOVE') for c in cmds),same=same=='yes'))
for k,g in G.items():
    md=lambda f: statistics.median(f(x) for x in g)
    print(f'{v} {k:8s} {len(g):3d}: expected {md(lambda x:x["e"]):+.0f}, after the reply {md(lambda x:x["a"]):+.0f}; trainings {md(lambda x:x["tr"])}, with a level 3 {sum(x["l3"]>0 for x in g)}, moves {md(lambda x:x["mv"])}; real reply among the modeled {sum(x["same"] for x in g)}')
