"""Capacity diagnostic (E155): linear vs tapered by turn vs a small MLP, on the
same features, held-out games and CodinGame test rows; loss on sigmoid(k*value)."""
import csv, random, sys
import numpy as np
NAMES=["gold","income","cells","units","towers","pressure","standing","debt","shape","strong","idle","threatened","mines","wall","goal","voronoi","flank"]
BASE=[82,110,124,86,81,97,123,92,96,107,126,121,109,88,100,100,100]
K=0.02
def load(p):
    g,x,f,t,y,tod=[],[],[],[],[],[]
    for r in csv.DictReader(open(p)):
        d,td=int(r['deep']),int(r['today'])
        if int(r['turn'])<7 or r['threat']=='1' or abs(d)>=250000 or abs(td)>=250000 or r['candidates']=='0': continue
        g.append(r['name']); x.append([int(r[n])*b/100 for n,b in zip(NAMES,BASE)]); f.append(int(r['fixed'])); t.append(int(r['turn'])); y.append(d); tod.append(td)
    return g,np.array(x),np.array(f,float),np.array(t,float),np.array(y,float),np.array(tod,float)
sig=lambda z:1/(1+np.exp(-np.clip(z,-50,50)))
g,X,F,T,Y,TOD=load(sys.argv[1]); _,tX,tF,tT,tY,tTOD=load(sys.argv[2])
names=sorted(set(g)); random.Random(155).shuffle(names); held=set(names[:len(names)//5]); H=np.array([n in held for n in g]); TR=~H
def adam(params, grad_fn, steps=4000, rate=0.01):
    m=[np.zeros_like(p) for p in params]; v=[np.zeros_like(p) for p in params]
    for s in range(1,steps+1):
        gs=grad_fn(params)
        for i,(p,gr) in enumerate(zip(params,gs)):
            m[i]=0.9*m[i]+0.1*gr; v[i]=0.999*v[i]+0.001*gr*gr
            p-= rate*(m[i]/(1-0.9**s))/(np.sqrt(v[i]/(1-0.999**s))+1e-12)
    return params
def lossv(pred,y): return float(np.mean((sig(K*pred)-sig(K*y))**2))
# features scaled to ~unit for the MLP and tapered fits
def phase(t): return np.clip((t-7)/(20-7),0,1)
def lin_pred(p,x,f,t,tapered):
    w,b=p[0],p[1]
    if tapered:
        a=phase(t)[:,None]; ww=(1-a)*w[:17]+a*w[17:]
        return b[0]+f+(x*ww).sum(1)
    return b[0]+f+x@w
def fit_lin(tapered):
    w=np.ones(34 if tapered else 17); b=np.zeros(1)
    x,f,t,y=X[TR],F[TR],T[TR],Y[TR]; tgt=sig(K*y); n=len(y)
    def grad(p):
        pred=lin_pred(p,x,f,t,tapered); s=sig(K*pred); gp=2*(s-tgt)*s*(1-s)*K/n
        if tapered:
            a=phase(t)[:,None]; gw=np.concatenate([(x*(1-a)).T@gp,(x*a).T@gp])
        else: gw=x.T@gp
        return [gw+2e-4*(p[0]-1), np.array([gp.sum()])*50]
    p=adam([w,b],grad)
    return p
mu=X[TR].std(0)+1e-9
def mlp_in(x,f,t): return np.column_stack([x/mu, f/50, (t-12)/6])
def fit_mlp(h=16,seed=0):
    rng=np.random.default_rng(seed); xi=mlp_in(X[TR],F[TR],T[TR]); y=Y[TR]; tgt=sig(K*y); n=len(y)
    lin=X[TR].sum(1)+F[TR]  # the bot's eval as a skip input
    W1=rng.normal(0,0.3,(xi.shape[1],h)); b1=np.zeros(h); W2=np.zeros(h); c=np.zeros(1)
    def fwd(p,xi,lin):
        W1,b1,W2,c=p; z=xi@W1+b1; a=np.maximum(z,0); return lin+c[0]+50*(a@W2), z, a
    def grad(p):
        pred,z,a=fwd(p,xi,lin); s=sig(K*pred); gp=2*(s-tgt)*s*(1-s)*K/n
        gW2=50*(a.T@gp); gc=np.array([gp.sum()])
        ga=50*np.outer(gp,p[2])*(z>0); gW1=xi.T@ga; gb1=ga.sum(0)
        return [gW1+1e-4*p[0],gb1,gW2+1e-4*p[2],gc*50]
    p=adam([W1,b1,W2,c],grad,steps=4000,rate=0.005)
    return lambda x,f,t: fwd(p,mlp_in(x,f,t),x.sum(1)+f)[0]
base_b=np.mean(Y[TR]-(X[TR].sum(1)+F[TR]))
print("| Model | params | held-out | CG test |")
print("|---|---|---|---|")
bp=lambda x,f: x.sum(1)+f+base_b
print(f"| bot's weights | 0 | {lossv(bp(X[H],F[H]),Y[H]):.5f} | {lossv(bp(tX,tF),tY):.5f} |")
tb=np.mean(Y[TR]-TOD[TR])
print(f"| today's search value | - | {lossv(TOD[H]+tb,Y[H]):.5f} | {lossv(tTOD+tb,tY):.5f} |")
for tap in (False,True):
    p=fit_lin(tap)
    print(f"| linear{' tapered by turn' if tap else ''} | {34 if tap else 17} | {lossv(lin_pred(p,X[H],F[H],T[H],tap),Y[H]):.5f} | {lossv(lin_pred(p,tX,tF,tT,tap),tY):.5f} |")
for h in (8,16,32):
    f=fit_mlp(h)
    print(f"| MLP 19-{h}-1 on the features, plus the bot's eval | {19*h+h+h+1} | {lossv(f(X[H],F[H],T[H]),Y[H]):.5f} | {lossv(f(tX,tF,tT),tY):.5f} |")
