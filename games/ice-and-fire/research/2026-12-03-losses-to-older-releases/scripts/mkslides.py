"""The slide bank: in each slide (slides.load), our plies from the last one
the search expected at 0 or better (or the first) to the decisive moment,
from the all-plies bank, without `reply` lines, for the plan bot's `judge`."""
import sys
import slides
v=sys.argv[1]
sl=slides.load(v); want=set()
for name,(cp,ps) in sl.items():
    ok=[p for p,e,a in ps if e>=0 and p<cp]; lo=ok[-1] if ok else min(p for p,_,_ in ps)
    for p,e,a in ps:
        if lo<=p<cp: want.add((name,p))
o=open(f'slide-{v}.bank','w'); n=0
for b in open(f'all-{v}.bank').read().split('position ')[1:]:
    h=b.split('\n',1)[0].split()
    if (h[0],int(h[1])) in want:
        b='\n'.join(l for l in b.split('\n') if not l.startswith('reply ')); o.write('position '+b); n+=1
print(v,n)
