"""Slides: losses whose decisive moment had no large miss before it (a real
reply 100 or more below the expected score) but an expected score of -50
or worse; and the median expected score by turns before the moment."""
import json,glob,collections,statistics
def decisive(v):
    """The ply of the first decisive moment against v038 in each lost game."""
    cut={}
    for sp in glob.glob(f'gf-{v}/*.summary.json'):
        s=json.load(open(sp)); me=s['players'].index('v038')
        m=[x for x in s['moments'] if x['favours']!=me and x['kind'] in ('large cut','HQ threat','debt')]
        if m: cut[s['name']]=int(m[0]['ply'])
    return cut
def load(v):
    plies=collections.defaultdict(list)
    for l in open(f'all-{v}.surprise'):
        f=l.rstrip().split('\t'); plies[f[0]].append((int(f[1]),int(f[2].split('=')[1]),int(f[3].split('=')[1])))
    cut=decisive(v)
    slides={}
    for name,cp in cut.items():
        ps=sorted(plies.get(name,[]))
        miss=[p for p,e,a in ps if a-e<=-100 and p<cp]
        bad=[p for p,e,a in ps if e<=-50 and p<cp]
        if not miss and bad: slides[name]=(cp,ps)
    return slides
if __name__=='__main__':
    for v in ('v015','v020','v025'):
        sl=load(v); by=collections.defaultdict(list); start=[]
        for name,(cp,ps) in sl.items():
            for p,e,a in ps:
                k=(cp-p+1)//2
                if 1<=k<=8: by[k].append(e)
            # slide start: last ply before cp with expected >= 0
            ok=[p for p,e,a in ps if e>=0 and p<cp]
            start.append((cp-ok[-1]+1)//2 if ok else None)
        print(v,len(sl),'slides; median expected score at our ply k turns before the decisive moment:',' '.join(f'{k}:{statistics.median(by[k]):+.0f}' for k in sorted(by,reverse=True)))
        st=[x for x in start if x]; print('   turns from the last ply expected >= 0 to the decisive moment: median',statistics.median(st),'quartiles',statistics.quantiles(st,n=4),'| never >= 0:',sum(x is None for x in start))
