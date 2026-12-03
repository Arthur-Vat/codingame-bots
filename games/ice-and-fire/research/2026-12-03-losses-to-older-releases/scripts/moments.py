"""Splits the first decisive moment against v038 in each lost game (a large
cut, an HQ threat or a debt, from the game files' moments) by what the plan
bot's `surprise` said on v038's plies before it: after a large miss (actual
score 100 or more below the expected one), in a slide (no large miss, but an
expected score of -50 or less), or neither."""
import collections,sys
import slides
for v in sys.argv[1:]:
    plies=collections.defaultdict(list)
    for l in open(f'all-{v}.surprise'):
        f=l.rstrip().split('\t'); plies[f[0]].append((int(f[1]),int(f[2].split('=')[1]),int(f[3].split('=')[1])))
    cut=slides.decisive(v); c=collections.Counter()
    for name,cp in cut.items():
        ps=[x for x in plies.get(name,[]) if x[0]<cp]
        if any(a-e<=-100 for p,e,a in ps): c['after a large miss']+=1
        elif any(e<=-50 for p,e,a in ps): c['slide']+=1
        else: c['neither']+=1
    print(v,len(cut),dict(c))
