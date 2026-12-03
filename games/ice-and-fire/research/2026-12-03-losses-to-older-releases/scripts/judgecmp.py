"""Compares the plan bot's `judge` at 600 and 6,000 tries on the slide plies:
how much better a plan ten times the search finds than the plan v038 played."""
import statistics,sys
def load(p):
    d={}
    for l in open(p):
        f=l.rstrip('\n').split('\t'); kv=dict(x.split('=',1) for x in f[2:])
        d[(f[0],f[1])]=(int(kv['ours_score']),int(kv['played_score']),kv['same'])
    return d
for v in sys.argv[1:]:
    a,b=load(f'slide-{v}-600.judge'),load(f'slide-{v}-6000.judge')
    g10=[b[k][0]-b[k][1] for k in b]; g1=[a[k][0]-a[k][1] for k in a]
    more=[b[k][0]-a[k][0] for k in b if k in a]
    print(f'{v}: 6,000 tries find a plan 50+ better than 600 tries do on {sum(x>=50 for x in more)} of {len(more)} plies ({sum(x>=50 for x in more)/len(more):.0%}), median {statistics.median(more)}')
    print(f'{v}: {len(b)} plies; 6,000 tries better than played by 50+: {sum(x>=50 for x in g10)} ({sum(x>=50 for x in g10)/len(g10):.0%}), median gain {statistics.median(g10)}; same plan: {sum(b[k][2]!="no" for k in b)}; 600 tries better by 50+: {sum(x>=50 for x in g1)}')
