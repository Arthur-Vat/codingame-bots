"""Scratch (E226). near.py train NAME CHANNELS MINUTES LR SEED, with DATA the folder of the positions (each .bin with what the bot's networks say beside it, .f32), OUT that of the network and HID the width after it: one layer that reads each cell with its neighbours, summed over both lands and the free cells, as a correction of the networks' mean. Its sums change only where the board does, so that the search can keep them from one position to the next"""
import sys, time, math, glob, os
from conv import *
PLACES=5; HID=int(os.environ.get("HID","32")); DEEP=int(os.environ.get("DEEP","0"))
# SEE: d, a cell reads those within two steps (13), f, the 5 by 5 around it (25), z, the sums of the half nearer our HQ are apart from the others'.
SEE=os.environ.get("SEE",""); SIDE=5 if "d" in SEE or "f" in SEE else 3
u,w=np.meshgrid(np.arange(12),np.arange(12),indexing='ij'); a_=(u+w)/22; b_=np.abs(u-w)/11
WHERE=torch.from_numpy(np.stack([a_,a_*a_*2,np.maximum(a_-.5,0)*2,b_,b_*b_*2]).astype(np.float32))[None]
j_=torch.arange(SIDE)-SIDE//2; far=j_[:,None].abs()+j_[None].abs(); MASK=((far<=2)|(SIDE==3)|("f" in SEE)).float()
near_us=torch.from_numpy((u+w<=10).astype(np.float32))[None,None]; ZONES=[near_us,1-near_us] if "z" in SEE else [1.]
# TEACH: D, half of a step is pairs of positions of the same start, turn and side, one won and one lost, and what is taught is which (DD, three times as much); R, no odds of the
# search; T, the positions whose HQ is threatened are learnt from the newest run's games alone; S, they count as much as the result; M, turns 5 to 14 only; W, ten times the weight decay; B, begins from the bot's correction, nets/bot.near.
TEACH=os.environ.get("TEACH",""); DUEL={0:0.,1:1.,2:3.}[TEACH.count("D")]
def pairs(r,seed):
    ok=np.flatnonzero(usable(r)&(("M" not in TEACH)|((r['turn']>=5)&(r['turn']<=14)))); key=(r['start'][ok].astype(np.int64)*128+r['turn'][ok]*2+(r['flags'][ok]&1))*2+(r['result'][ok]>0)
    rng=np.random.default_rng(seed); o=np.lexsort((rng.random(len(ok)),key)); ok,key=ok[o],key[o]; group=key>>1; win=(key&1)==1
    u,at,n=np.unique(group,return_index=True,return_counts=True); lost=np.add.reduceat(~win,at); g=np.repeat(np.arange(len(u)),n); w=np.flatnonzero(win&(lost[g]>0)); g=g[w]
    return np.stack([ok[w],ok[at[g]+rng.integers(0,lost[g])]],1).astype(np.int32)
class Near(nn.Module):
    def __init__(s,C):
        super().__init__(); s.C=C; s.first=nn.Conv2d(PLANES,C,SIDE,padding=SIDE//2); s.register_buffer('mask',MASK.clone(),persistent=False); s.where=nn.Conv2d(PLACES,C,1,bias=False)
        s.each=nn.ModuleList([nn.Conv2d(C,C,3,padding=1,groups=C,bias=False) for _ in range(DEEP)]); s.mix=nn.ModuleList([nn.Conv2d(C,C,1) for _ in range(DEEP)])
        s.head=nn.Linear(3*len(ZONES)*C*(1+DEEP)+NUMS,HID); s.out=nn.Linear(HID,2); s.turn=nn.Embedding(41,2); nn.init.zeros_(s.turn.weight); nn.init.normal_(s.out.weight,std=.01); nn.init.zeros_(s.out.bias)
    def parts(s,x,g,t):
        h=F.relu(F.conv2d(x,s.first.weight*s.mask,s.first.bias,padding=SIDE//2)+s.where(WHERE))*x[:,0:1]; hs=[h]
        for e_,m_ in zip(s.each,s.mix): h=F.relu(m_(e_(h)))*x[:,0:1]; hs.append(h)
        free=x[:,0:1]-x[:,2:3]-x[:,3:4]
        m=torch.cat([(h*k*o).sum((2,3))/24 for h in hs for k in (x[:,4:5],x[:,5:6],free) for o in ZONES],1)
        z=s.out(F.relu(s.head(torch.cat([m,g],1)))); e=s.turn(t); return z,e
    def forward(s,x,g,t,base):
        z,e=s.parts(x,g,t); return z+(e[:,0].exp()*base)[:,None]+e[:,1:]
def turns(r): return torch.from_numpy(np.minimum(r['turn'],40).astype(np.int64))
if __name__=='__main__':
    name,C,mins=sys.argv[2],int(sys.argv[3]),float(sys.argv[4]); lr=float(sys.argv[5]) if len(sys.argv)>5 else 3e-3; on=float(os.environ.get('BASE','1'))
    seed=int(sys.argv[6]); torch.manual_seed(seed); rng=np.random.default_rng(seed); torch.set_num_threads(4)
    files=sorted(glob.glob(os.environ['DATA']+'/**/*.bin',recursive=True))
    say=lambda f: np.memmap(f[:-4]+'.f32','<f4','r')
    scale=100/80*on
    a=np.array(recs.load(files[-1])); ab=np.array(say(files[-1])); k=usable(a); a,ab=a[k][:60000],ab[k][:60000]*scale; data=[(np.memmap(f,recs.D,'r'),say(f)) for f in files[:-1]]
    from_=lambda f: os.path.relpath(f,os.environ['DATA']).split(os.sep)[0]; every=["T" not in TEACH or from_(f)==from_(files[-1]) for f in files[:-1]]; print(sum(every),'parts of',len(every),'teach the threatened positions',flush=True)
    assert all(len(d)==len(b) for d,b in data); size=np.array([len(d) for d,_ in data])
    twins=[pairs(d,i) for i,(d,_) in enumerate(data)] if DUEL else None; ap=torch.from_numpy(pairs(a,0).astype(np.int64)); print(len(ap),'pairs aside',flush=True)
    net=Near(C)
    if "B" in TEACH: sd_=torch.load(os.path.join(os.path.dirname(os.path.abspath(__file__)),'nets/bot.near'),map_location='cpu',weights_only=False)['sd']; f_=sd_['first.weight']; sd_['first.weight']=torch.cat([f_,torch.zeros(C,PLANES-f_.shape[1],3,3)],1); net.load_state_dict(sd_); print('begins from the bot\'s correction',flush=True)
    opt=torch.optim.AdamW(net.parameters(),lr,weight_decay=1e-1 if "W" in TEACH else 1e-2); B=1024; t0=time.time(); end=t0+60*mins; step=0; ema={k:v.clone() for k,v in net.state_dict().items()}; run=[]
    print('weights',sum(p.numel() for p in net.parameters())-int((1-net.mask).sum())*PLANES*C,flush=True)
    ax,ag=inputs(a); ay=torch.from_numpy((a['result']>0).astype(np.float32)); at_,ab_=turns(a),torch.from_numpy(ab.astype(np.float32)); early=at_<=9; risk=torch.from_numpy(threatened(a))
    def judge(sd):
        keep={k:v.clone() for k,v in net.state_dict().items()}; net.load_state_dict(sd)
        with torch.no_grad(): z=torch.cat([net(ax[i:i+4096],ag[i:i+4096],at_[i:i+4096],ab_[i:i+4096]) for i in range(0,len(ax),4096)])[:,0]
        net.load_state_dict(keep); return F.binary_cross_entropy_with_logits(z,ay).item(),F.binary_cross_entropy_with_logits(z[risk],ay[risk]).item(),F.binary_cross_entropy_with_logits(z[early],ay[early]).item(),F.softplus(z[ap[:,1]]-z[ap[:,0]]).mean().item()
    if on:  # the networks alone, scaled by turn on these very positions: a bar slightly too high
        l=0; le=0; lr_=0
        for t in at_.unique():
            w=at_==t; X=np.stack([ab_[w].numpy(),np.ones(w.sum())],1); y=ay[w].numpy(); c=np.array([1.,0.])
            for _ in range(15): q=1/(1+np.exp(-X@c)); c-=np.linalg.solve(X.T@(X*(q*(1-q))[:,None])+.1*np.eye(2),X.T@(q-y)+.1*(c-[1,0]))
            q=np.clip(1/(1+np.exp(-X@c)),1e-6,1-1e-6); s_=-(y*np.log(q)+(1-y)*np.log(1-q)).sum(); l+=s_; le+=s_*(t<=9); r_=risk[w].numpy(); lr_+=-(y*np.log(q)+(1-y)*np.log(1-q))[r_].sum()
        print('the networks alone (all, threatened, early, pairs):',round(float(l)/len(ay),4),round(float(lr_)/int(risk.sum()),4),round(float(le)/int(early.sum()),4),round(F.softplus(ab_[ap[:,1]]-ab_[ap[:,0]]).mean().item(),4),flush=True)
    if "B" in TEACH: print('at the start, aside',*(round(v,4) for v in judge(net.state_dict())),flush=True)
    last=time.time()
    while time.time()<end:
        part=rng.choice(len(data),p=size/size.sum()); d,b=data[part]; i=np.sort(rng.integers(0,len(d),B*(4 if "M" in TEACH else 2))); r=d[i]; k=usable(r)&(every[part]|~threatened(r))
        if "M" in TEACH: k&=(r['turn']>=5)&(r['turn']<=14)
        half=B//2 if DUEL else B; k=rng.permutation(np.flatnonzero(k))[:half]; r,v=r[k],b[i][k]*scale
        if DUEL: j=next(t for q_,_,t in ((d_,0,t_) for (d_,_),t_ in zip(data,twins)) if q_ is d); j=j[rng.integers(0,len(j),B//4)].T.reshape(-1); r,v=np.concatenate([r,d[j]]),np.concatenate([v,b[j]*scale])
        x,g=inputs(r); y=torch.from_numpy((r['result']>0).astype(np.float32)); q=torch.from_numpy(chance_of_score(r).astype(np.float32))
        if rng.random()<.5: x=x.transpose(2,3).contiguous()
        f=(time.time()-t0)/(60*mins)
        for gr in opt.param_groups: gr['lr']=lr*min(1,(step+1)/300)*.5*(1+math.cos(math.pi*min(f,1)))
        z=net(x,g,turns(r),torch.from_numpy(v.astype(np.float32))); o=z[:len(k),0]; y=y[:len(k)]
        if "S" in TEACH: y=(y+q[:len(k)])/2
        loss=F.binary_cross_entropy_with_logits(o,y)+(0 if "R" in TEACH else .5)*(F.binary_cross_entropy_with_logits(z[:,1],q,reduction='none')*torch.from_numpy(~threatened(r)).float()).mean()
        if DUEL: won,lost=z[len(k):,0].chunk(2); loss=loss+DUEL*F.softplus(lost-won).mean()
        opt.zero_grad(); loss.backward(); nn.utils.clip_grad_norm_(net.parameters(),1.); opt.step(); step+=1; run.append(loss.item()); k=min(.999,step/(step+10))
        with torch.no_grad():
            for n,p in net.state_dict().items(): ema[n].mul_(k).add_(p,alpha=1-k)
        if time.time()-last>max(60,mins*8): last=time.time(); print(f'{(last-t0)/60:.0f} min, {step} steps, {step*B/(last-t0):.0f}/s, train {np.mean(run[-300:]):.4f}, aside',*(round(v,4) for v in judge(ema)),flush=True)
    print('end',step,'steps, aside',*(round(v,4) for v in judge(ema))); torch.save({'C':C,'on':on,'see':SEE,'sd':ema},os.environ.get('OUT','.')+f'/{name}.near')
