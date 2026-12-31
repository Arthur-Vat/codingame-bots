"""pick.py R.csv: which measure, alone or for either side, adds most to the networks and the formula within a turn"""
import numpy as np,sys
X=np.loadtxt(sys.argv[1],delimiter=',',dtype=np.float64); lo=int(sys.argv[2]) if len(sys.argv)>2 else 9; X=X[X[:,1]>=lo]
if lo<9: X=X[X[:,1]<=8]
turn=X[:,0].astype(int); gt,be,st,own,th,us=X[:,1:7].T; F=X[:,7:]; E=F.shape[1]//2
N='gold income cells inactive L1 L2 L3 towers mines margin exposed cut band threes weak idle flank'.split(); assert len(N)==E
ok=(np.abs(st)<350)&(np.abs(us)<100000)&(np.abs(th)<100000); T=np.where(ok,turn,-1); u,j,n=np.unique(T,return_inverse=True,return_counts=True); k=ok&(n[j]>=2)
be,st,th,us,F=[v[k] for v in (be,st,th,us,F)]; u,j,n=np.unique(turn[k],return_inverse=True,return_counts=True); c=lambda v:np.clip(v,-300,300)
cen=lambda v:v-(np.bincount(j,v)/n)[j]
y=cen((c(th)+2*c(us))/3); net=cen(st-be); b=cen(be); G=np.stack([cen(F[:,i]) for i in range(2*E)],1); var=(y**2).mean(); fold=(j*60//len(u))%6
def cv(P,l=100.):
    s=P.std(0)+1e-9; P=P/s; o=np.zeros(len(y))
    for q in range(6): a=fold!=q; w=np.linalg.solve(P[a].T@P[a]+l*np.eye(P.shape[1]),P[a].T@y[a]); o[~a]=P[~a]@w
    w=np.linalg.solve(P.T@P+l*np.eye(P.shape[1]),P.T@y)/s; return o,w
base,w=cv(np.column_stack([net,b])); ref=(y-base)**2; print(len(y),'plans',w.round(2)); out=[]
def say(P):
    o,w=cv(P); d=(y-o)**2-ref; s=np.bincount(j,d-d.mean()); return -d.mean()/var,1.96*np.sqrt((s**2).sum())/len(y)/var,w
for i in range(E):
    for name,cols in ((N[i]+' ours',[i]),(N[i]+' theirs',[E+i]),(N[i]+' both',[i,E+i])):
        g,e,w=say(np.column_stack([net,b,G[:,cols]])); out.append((g,e,name,(w[2:]/w[0]).round(2)))
for g,e,name,w in sorted(out,reverse=True,key=lambda t:t[0])[:14]: print(f'{name:16s} {g:+.4f} ± {e:.4f}  points each (networks = 1): {w}')
g,e,w=say(np.column_stack([net,b,G])); print('all',round(g,4),'±',round(e,4)); print({(N[i%E]+(' ours' if i<E else ' theirs')):round(x,1) for i,x in enumerate(w[2:]/w[0]) if abs(x/w[0])*G[:,i].std()>3})
