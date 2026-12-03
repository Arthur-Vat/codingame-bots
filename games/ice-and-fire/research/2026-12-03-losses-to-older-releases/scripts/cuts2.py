"""What the opponent's first large cut against v038 was made of: trainings,
moves, levels, the opponent's gold, and our land before it."""
import csv,glob,json,sys,collections,statistics,os
gdir,rdir=sys.argv[1],sys.argv[2]; ME='v038'
R=collections.defaultdict(list); lvl=collections.Counter()
for sp in sorted(glob.glob(gdir+'/*.summary.json')):
    s=json.load(open(sp)); me=s['players'].index(ME); col=['red','blue'][me]; op=['red','blue'][1-me]
    m=[x for x in s['moments'] if x['favours']!=me and x['kind']=='large cut']
    if not m: continue
    rec=json.load(open(os.path.join(rdir,s['name']+'.json')))
    k=int(m[0]['ply']); cmds=rec['turns'][k][0]['lines'][0].split(';')
    tr=[c for c in cmds if c.startswith('TRAIN')]; mv=[c for c in cmds if c.startswith('MOVE')]
    R['trainings'].append(len(tr)); R['moves'].append(len(mv))
    for c in tr: lvl[c.split()[1]]+=1
    plies=list(csv.DictReader(open(sp.replace('.summary.json','.csv'))))
    r=plies[k]; R['their_gold'].append(int(float(r[op+'_gold']))); R['our_max_cut'].append(int(float(r[col+'_max_cut'])))
    R['our_cells'].append(int(float(r[col+'_cells'])))
    # their gold two plies before the cut (at their previous ply's start) - did they bank?
    R['their_gold_prev'].append(int(float(plies[k-2][op+'_gold'])))
for k,v in R.items(): print(f'{k:16s} median {statistics.median(v):6.1f}  quartiles {statistics.quantiles(v,n=4)}')
t=R['trainings']; print('trainings:',dict(sorted(collections.Counter(min(x,10) for x in t).items())),'| more than 5:',sum(x>5 for x in t),'of',len(t)); print('levels trained:',dict(lvl))
