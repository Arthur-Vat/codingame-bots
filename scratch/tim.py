#!/usr/bin/env python3
"""tim.py OUT.csv ROUNDS BIN...: CPU time of each program at 800 tries a turn on the recorded games, 4 at once as in the matches."""
import subprocess,sys,os
from concurrent.futures import ThreadPoolExecutor
out,n,bins=sys.argv[1],int(sys.argv[2]),sys.argv[3:]; d=os.path.dirname(os.path.abspath(__file__))+'/in'; g=sorted(os.listdir(d)); env=dict(os.environ,CG_FIXED_ITERS='800')
def run(b):
    t=0
    for f in g:
        p=subprocess.Popen([b],stdin=open(f'{d}/{f}'),stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,env=env); _,_,r=os.wait4(p.pid,0); t+=r.ru_utime+r.ru_stime
    return t
T={b:[] for b in bins}
def lane(k):
    for i in range(n):
        for j in range(len(bins)): b=bins[(i+j+2*k)%len(bins)]; T[b].append(run(b))
with ThreadPoolExecutor(4) as x: list(x.map(lane,range(4)))
b0=sorted(T[bins[0]])
with open(out,'w') as o:
    o.write('bot,least,median\n')
    for b in bins: v=sorted(T[b]); o.write(f'{os.path.basename(b)},{v[0]*1000:.0f},{v[len(v)//2]*1000:.0f}\n'); print(f'{os.path.basename(b)}: least {v[0]*1000:.0f} ms ({100*(v[0]/b0[0]-1):+.1f}%), median {v[len(v)//2]*1000:.0f} ms ({100*(v[len(v)//2]/b0[len(v)//2]-1):+.1f}%)')
