"""Which signs remain together: logistic fit of a lost trade (zasmu's reply
takes 20 or more of unit exchange more than we took) on standardised signs,
with 95% intervals from resampling games; and zasmu's gold over the turns
before a lost trade against other turns of the same game turn."""
import pickle, random, collections, numpy as np
T = pickle.load(open('turns.pkl','rb'))
S=[o for o in T if 5<=o['turn']<=30 and (o['now']['red_contact']>0 or o['now']['blue_contact']>0)]
for o in S: o['lost']=(o['nxt']['red_exchange']-o['now']['red_exchange'])<=-20
F=[('zasmu gold',lambda o:o['now']['blue_gold']),
   ('zasmu kept share last turn',lambda o:o['now']['blue_kept_share']),
   ('our cells zasmu can take or cut with its gold',lambda o:o['now']['blue_can_cut']),
   ('our units on the frontier',lambda o:o['now']['red_frontier_units']),
   ('our level 3 units',lambda o:o['now']['red_level3']),
   ('our largest single cut',lambda o:o['now']['red_max_cut']),
   ('our frontier joints',lambda o:o['now']['red_frontier_joints']),
   ('income lead',lambda o:o['now']['red_income']-o['now']['blue_income']),
   ('zasmu level 2+3 minus ours',lambda o:o['now']['blue_level2']+o['now']['blue_level3']-o['now']['red_level2']-o['now']['red_level3'])]
X=np.array([[f(o) for _,f in F] for o in S]); mu=X.mean(0); sd=X.std(0); Z=(X-mu)/sd
y=np.array([o['lost'] for o in S],float); g=np.array([o['game'] for o in S])
def fit(Z,y,it=25):
    A=np.c_[np.ones(len(Z)),Z]; w=np.zeros(A.shape[1])
    for _ in range(it):
        p=1/(1+np.exp(-A@w)); H=A.T@(A*(p*(1-p))[:,None])+1e-3*np.eye(A.shape[1]); w+=np.linalg.solve(H,A.T@(y-p)-1e-3*w)
    return w
w=fit(Z,y); games=sorted(set(g)); idx={k:np.where(g==k)[0] for k in games}; rng=random.Random(2); bs=[]
for _ in range(500):
    ii=np.concatenate([idx[rng.choice(games)] for _ in games]); bs.append(fit(Z[ii],y[ii]))
bs=np.array(bs); lo,hi=np.percentile(bs,[2.5,97.5],axis=0)
print('| Sign (one SD more) | odds ratio [95%] |\n| --- | --- |')
for i,(n,_) in enumerate(F): print(f'| {n} | {np.exp(w[i+1]):.2f} [{np.exp(lo[i+1]):.2f}, {np.exp(hi[i+1]):.2f}] |')
# held-out AUC by games: fit on half the games, score the other half
def auc(s,yy):
    from itertools import product
    p=s[yy==1]; q=s[yy==0]; return (np.sum(p[:,None]>q[None,:])+0.5*np.sum(p[:,None]==q[None,:]))/(len(p)*len(q))
aucs=[]
for r in range(20):
    rr=random.Random(r); sh=games[:]; rr.shuffle(sh); tr=set(sh[:len(sh)//2])
    m=np.array([k in tr for k in g]); ww=fit(Z[m],y[m]); s=np.c_[np.ones((~m).sum()),Z[~m]]@ww; aucs.append(auc(s,y[~m]))
print(f'\nHeld-out AUC of all signs together (half the games each, 20 splits): {np.mean(aucs):.2f} (range {min(aucs):.2f}-{max(aucs):.2f})')
# zasmu's gold before lost trades, against turns of the same game turn without one
T2={(o['game'],o['turn']):o for o in T}
print('\nzasmu gold at the start of our turn, k turns before the trade turn (median, lost trades / other contact turns of the same game turns):')
L=[o for o in S if o['lost']]; N=[o for o in S if not o['lost']]
turnsL=collections.Counter(o['turn'] for o in L)
for k in (3,2,1,0):
    a=[T2[(o['game'],o['turn']-k)]['now']['blue_gold'] for o in L if (o['game'],o['turn']-k) in T2]
    # reweight others to the lost trades' turn mix
    byt=collections.defaultdict(list)
    for o in N:
        if (o['game'],o['turn']-k) in T2: byt[o['turn']].append(T2[(o['game'],o['turn']-k)]['now']['blue_gold'])
    b=[]
    for t,c in turnsL.items():
        if byt[t]: b+= [byt[t][i%len(byt[t])] for i in range(c)]
    print(f'  t-{k}: {np.median(a):.0f} / {np.median(b):.0f}   (mean {np.mean(a):.0f} / {np.mean(b):.0f})')
