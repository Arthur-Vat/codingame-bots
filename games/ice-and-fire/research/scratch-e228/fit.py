"""fit.py A.csv...: how much of what the short games say of a plan, beyond its score, simple measures of its end tell, within a turn"""
import numpy as np,sys
X=np.concatenate([np.loadtxt(f,delimiter=',',dtype=np.float32) for f in sys.argv[1:]]) if len(sys.argv)>2 else np.loadtxt(sys.argv[1],delimiter=',',dtype=np.float32)
turn,gt,pl=X[:,0].astype(int),X[:,1],X[:,2]; c=lambda v:np.clip(v,-300,300)
st,own,th,us=[c(X[:,k]) for k in (3,4,5,6)]; F=X[:,7:]; E=F.shape[1]//2
lk=lambda s:1/(1+np.exp(-s/50.)); deep=.35*th+.65*us
# order of the file: turns are written at once; games are mixed: hold out by blocks of turns
u,j,n=np.unique(turn,return_inverse=True,return_counts=True); keep=(n[j]>=2)&(np.abs(X[:,3])<400)&(np.abs(X[:,6])<100000)
u2,j2,n2=np.unique(turn[keep],return_inverse=True,return_counts=True); X=X[keep]; gt=gt[keep]; st,own,th,us,deep=[v[keep] for v in (st,own,th,us,deep)]; F=F[keep]; j=j2
cen=lambda v:(v-(np.stack([np.bincount(j,v[:,k])/n2 for k in range(v.shape[1])],1)[j] if v.ndim==2 else (np.bincount(j,v)/n2)[j]))
print(len(u2),'turns',len(X),'plans; within a turn sd of: score',cen(st).std().round(1),'own after answers',cen(own).std().round(1),'their search',cen(th).std().round(1),'our search',cen(us).std().round(1),'corr th/us',np.corrcoef(cen(th),cen(us))[0,1].round(2),'score/us',np.corrcoef(cen(st),cen(us))[0,1].round(2))
B=(j*50//len(u2))%5  # 50 blocks, 5 folds
def ridge(P,y,l): return np.linalg.solve(P.T@P+l*np.eye(P.shape[1]),P.T@y)
def r2(P,y,l=30.):
    P=P/ (P.std(0)+1e-6); o=np.zeros(len(y))
    for q in range(5): w=ridge(P[B!=q],y[B!=q],l); o[B==q]=P[B==q]@w
    return 1-((y-o)**2).sum()/(y**2).sum(),o
early=gt<=8
for name,y in (('our search',us),('their search',th),('mean',deep)):
    for ph,m in (('all',gt>0),('turns 1-8',early),('9-14',(gt>8)&(gt<=14)),('15-',gt>14)):
        yc=cen(y)*m; S=cen(st)[:,None]*m[:,None]; O=cen(np.stack([st,own],1))*m[:,None]
        sq=np.concatenate([F,F[:,:E]*F[:,E:]/10,F**2/10],1)
        a,_=r2(S,yc); b,_=r2(O,yc); d,_=r2(np.column_stack([S,cen(F)*m[:,None]]),yc); e,_=r2(np.column_stack([S,cen(sq)*m[:,None]]),yc); f,_=r2(np.column_stack([O,cen(F)*m[:,None]]),yc)
        print(f'{name:12s} {ph:9s} n {m.sum():6d}  score {a:.3f}  +own {b:.3f}  score+measures {d:.3f}  +squares {e:.3f}  score+own+measures {f:.3f}')
