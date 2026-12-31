"""fit2.py R.csv: within a turn, how well the networks alone, with the formula at its share, with it at a fitted share, and with tiny estimators of simple measures foretell what a deeper search says of random plans"""
import numpy as np,sys
X=np.loadtxt(sys.argv[1],delimiter=',',dtype=np.float64)
turn=X[:,0].astype(int); gt,be,st,own,th,us=X[:,1:7].T; F=X[:,7:]; E=F.shape[1]//2
ok=(np.abs(st)<350)&(np.abs(us)<100000)&(np.abs(th)<100000); T=np.where(ok,turn,-1)
u,j,n=np.unique(T,return_inverse=True,return_counts=True); k=ok&(n[j]>=2)
gt,be,st,own,th,us,F=[v[k] for v in (gt,be,st,own,th,us,F)]; u,j,n=np.unique(turn[k],return_inverse=True,return_counts=True)
c=lambda v:np.clip(v,-300,300); deep=(c(th)+2*c(us))/3; net=st-be
cen=lambda v:(v-(np.stack([np.bincount(j,v[:,i])/n for i in range(v.shape[1])],1)[j] if v.ndim==2 else (np.bincount(j,v)/n)[j]))
fold=(j*60//len(u))%6; rng=np.random.default_rng(1)
print(len(u),'turns',len(us),'plans; sd within a turn: networks',cen(net).std().round(1),'formula part',cen(be).std().round(1),'deeper',cen(deep).std().round(1),'our search',cen(us).std().round(1))
def ridge(P,y,l=100.):
    s=P.std(0)+1e-9; P=P/s; return np.linalg.solve(P.T@P+l*np.eye(P.shape[1]),P.T@y)/s
def cv(P,y,m):
    o=np.zeros(len(y))
    for q in range(6): a=m&(fold!=q); b=m&(fold==q); o[b]=P[b]@ridge(P[a],y[a])
    return o
def mlp(cols,y,m,H=8,steps=3000,l=3e-3):
    """the difference within a turn of a tiny layer of H units on the measures, beside a share of the networks"""
    o=np.zeros(len(y)); mu,sd=cols.mean(0),cols.std(0)+1e-6; Z=np.column_stack([(cols-mu)/sd]); base=cen(net)
    for q in range(6):
        A=np.flatnonzero(m&(fold!=q)); W=rng.normal(0,.3,(Z.shape[1],H)); b=np.zeros(H); v=np.zeros(H); L=np.zeros(Z.shape[1]); a=np.array([1.]); P=[W,b,v,L,a]; M=[np.zeros_like(p) for p in P]; V=[np.zeros_like(p) for p in P]
        ts=np.unique(j[A]); start=np.searchsorted(j_sorted,ts); 
        for s in range(steps):
            t=rng.choice(ts,256); idx=np.concatenate([order[first[x]:first[x]+n[x]] for x in t]); g=np.repeat(np.arange(256),n[t]); nn=n[t]
            z=Z[idx]; h=np.maximum(z@W+b,0); f=h@v+z@L; f_=f-(np.bincount(g,f)/nn)[g]; r=a[0]*base[idx]+f_-y[idx]/1.; r=r/ len(idx)
            rc=r-(np.bincount(g,r)/nn)[g]; dh=np.outer(rc,v)*(h>0); G=[z.T@dh+l*W/100,dh.sum(0),h.T@rc,z.T@rc,np.array([(r*base[idx]).sum()])]
            lr=.03*(1-s/steps)+1e-4
            for i,(p,gr) in enumerate(zip(P,G)): M[i]=.9*M[i]+.1*gr; V[i]=.99*V[i]+.01*gr*gr; p-=lr*(M[i]/(1-.9**(s+1)))/(np.sqrt(V[i]/(1-.99**(s+1)))+1e-8)
        Bq=m&(fold==q); h=np.maximum(Z@W+b,0); f=cen(h@v+Z@L); o[Bq]=(a[0]*base+f)[Bq]
    return o
order=np.argsort(j,kind='stable'); first=np.concatenate([[0],np.cumsum(n)[:-1]]); j_sorted=j[order]
def pairs(o,y,m):  # of two plans of a turn that the deeper search tells apart by 10 points, the share put in its order
    a=order[:-1]; b=order[1:]; k=(j[a]==j[b])&m[a]&(np.abs(y[a]-y[b])>10); return np.mean(np.sign(o[a]-o[b])[k]==np.sign(y[a]-y[b])[k]),k.sum()
y=cen(deep)
for ph,m in (('turns 1-8',gt<=8),('turns 9-',gt>8)):
    var=(y[m]**2).mean()
    P={'networks alone':cen(net)[:,None],'with the formula at its share':cen(st)[:,None],'with it at a fitted share':cen(np.column_stack([net,be])),'networks + measures, linear':cen(np.column_stack([net,F])),'networks + formula + measures':cen(np.column_stack([net,be,F]))}
    R={k:cv(p,y,m) for k,p in P.items()}
    if len(us)>20000: R['networks + 8 units on the measures']=mlp(F,y,m)
    w=ridge(P['with it at a fitted share'][m],y[m]); print(ph,m.sum(),'plans; fitted: networks x',w[0].round(2),'formula x',w[1].round(2),'of its share')
    ref=(y-R['with the formula at its share'])**2
    for k,o in R.items():
        d=((y-o)**2-ref)[m]; s=np.bincount(j[m],d-d.mean(),minlength=len(u)); p,nn=pairs(o,y,m); print(f'  {k:38s} told {1-((y-o)[m]**2).mean()/var:.4f}  ({-d.mean()/var:+.4f} ± {1.96*np.sqrt((s**2).sum())/m.sum()/var:.4f})  in order {100*p:.1f}% of {nn}')
