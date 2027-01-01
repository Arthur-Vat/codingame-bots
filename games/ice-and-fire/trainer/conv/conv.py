"""Scratch (E226). conv.py train NAME CHANNELS BLOCKS MINUTES LR SEED, with DATA the folder of the positions and OUT that of the network: a small convolutional network that learns who wins, from the training games"""
import sys, time, math, glob, json
import numpy as np, torch, torch.nn as nn, torch.nn.functional as F
import os, recs
OUT=os.environ.get('OUT','.')+'/'
HALVES='h' in os.environ.get('SEE','')  # E229: what half the gold takes too
PLANES,NUMS=20+2*HALVES,10
def inputs(r):
    b=np.unpackbits(r['boards'],axis=2,bitorder='little').astype(bool)  # n,10,144
    v,sp,ox,oy,ac,b0,b1,b2,rx,ry=[b[:,i] for i in range(10)]
    l1=b0&~b1&~b2; l2=b1&~b0; l3=b0&b1; tw=b2&~b0; mi=b2&b0
    hq=np.zeros_like(v); hq[:,0]=1; hy=np.zeros_like(v); hy[:,143]=1
    P=np.stack([v,sp,ox,oy,ac&ox,ac&oy,l1&ox,l2&ox,l3&ox,l1&oy,l2&oy,l3&oy,tw&ox,tw&oy,mi&ox,mi&oy,rx,ry,hq,hy]+([c for c in np.unpackbits(r['cheap'],axis=2,bitorder='little').astype(bool).transpose(1,0,2)] if HALVES else []),1).reshape(-1,PLANES,12,12)
    n=r['numbers'].astype(np.float32); g=np.zeros((len(r),NUMS),np.float32)
    g[:,0:2]=np.clip(n[:,0:2],0,120)/40; g[:,2:4]=np.clip(n[:,2:4],-30,60)/20; g[:,4:6]=np.clip(n[:,4:6],-200,100)/60; g[:,6:8]=np.clip(n[:,6:8],0,80)/30
    g[:,8]=np.minimum(r['turn'],30)/10; g[:,9]=r['flags']&1
    return torch.from_numpy(P.astype(np.float32)),torch.from_numpy(g)
class Net(nn.Module):
    def __init__(s,C,N):
        super().__init__(); s.C,s.N=C,N
        s.first=nn.Conv2d(PLANES,C,3,padding=1); s.nums=nn.Linear(NUMS,C)
        s.body=nn.ModuleList([nn.Conv2d(C,C,3,padding=1) for _ in range(N)]); s.norm=nn.ModuleList([nn.BatchNorm2d(C) for _ in range(N)])
        s.wide=nn.ModuleList([nn.Linear(C,C) if i%2 else None for i in range(N)])
        s.head=nn.Linear(3*C+NUMS,32); s.out=nn.Linear(32,2)
    def forward(s,x,g):
        v=x[:,0:1]; n=v.sum((2,3)).clamp(min=1)
        h=(s.first(x)+s.nums(g)[:,:,None,None])*v
        for i,(c,b) in enumerate(zip(s.body,s.norm)):
            y=F.relu(b(h))
            if s.wide[i] is not None: y=y+F.relu(s.wide[i]((y*v).sum((2,3))/n))[:,:,None,None]
            h=(h+c(y))*v
        h=F.relu(h); m=torch.cat([(h*x[:,k:k+1]).sum((2,3))/24 for k in (4,5,0)],1)
        return s.out(F.relu(s.head(torch.cat([m,g],1))))
def usable(r): return (r['result']!=0)&((r['flags']&2)==0)&((r['flags']&8)==0)  # E228: with the positions whose HQ is threatened
def threatened(r): return (r['flags']&4)!=0
def chance_of_score(r):  # rough odds of the search's score, by turn (E219's fits, without the seat)
    k=np.interp(r['turn'],range(6,15),[2.78,2.45,2.25,1.99,1.79,1.62,1.45,1.33,1.25]); o=np.interp(r['turn'],range(6,15),[.44,.24,.04,-.03,-.09,-.10,-.09,-.06,-.14])
    return 1/(1+np.exp(-(k*np.clip(r['score'],-900,900)/100+o)))
if __name__=='__main__':
    name,C,N,mins=sys.argv[2],int(sys.argv[3]),int(sys.argv[4]),float(sys.argv[5]); lr=float(sys.argv[6]) if len(sys.argv)>6 else 3e-3
    seed=int(sys.argv[7]); torch.manual_seed(seed); rng=np.random.default_rng(seed)
    files=sorted(glob.glob(os.environ['DATA']+'/**/*.bin',recursive=True)); aside=recs.load(files[-1]); aside=aside[usable(aside)][:60000]; data=[np.memmap(f,recs.D,'r') for f in files[:-1]]
    size=np.array([len(d) for d in data]); print(len(files),'parts,',size.sum(),'positions',flush=True)
    net=Net(C,N).to(memory_format=torch.channels_last); print('weights',sum(p.numel() for p in net.parameters()))
    opt=torch.optim.AdamW(net.parameters(),lr,weight_decay=1e-2); B=1024; t0=time.time(); end=t0+60*mins; step=0; ema={k:v.clone() for k,v in net.state_dict().items()}; run=[]
    ax,ag=inputs(aside); ay=torch.from_numpy((aside['result']>0).astype(np.float32))
    def judge(sd):
        keep={k:v.clone() for k,v in net.state_dict().items()}; net.load_state_dict(sd); net.eval()
        with torch.no_grad(), torch.autocast('cpu',torch.bfloat16,enabled=HALF): z=torch.cat([net(ax[i:i+4096].to(memory_format=torch.channels_last),ag[i:i+4096]).float() for i in range(0,len(ax),4096)])
        net.load_state_dict(keep); net.train(); return F.binary_cross_entropy_with_logits(z[:,0],ay).item(),F.binary_cross_entropy_with_logits(z.mean(1),ay).item()
    p=torch.from_numpy(chance_of_score(aside).astype(np.float32)).clamp(1e-4,1-1e-4); print('aside',len(aside),"loss of the search's score",round(F.binary_cross_entropy(p,ay).item(),4),flush=True)
    saved=OUT+f'{name}.state'
    if os.path.exists(saved):
        c=torch.load(saved,weights_only=False); net.load_state_dict(c['net']); opt.load_state_dict(c['opt']); ema=c['ema']; step=c['step']; t0=time.time()-c['spent']; end=t0+60*mins; rng=np.random.default_rng(1000+step); print('goes on from step',step,flush=True)
    last=time.time()
    # Half precision only helps the processors made for it.
    def pace(half):
        x,g=inputs(aside[:B]); z=time.time()
        for _ in range(4):
            with torch.autocast('cpu',torch.bfloat16,enabled=half): l=net(x.contiguous(memory_format=torch.channels_last),g).float().mean()
            l.backward()
        opt.zero_grad(); return time.time()-z
    pace(False); full,half=pace(False),pace(True); HALF=half<full; print(f'{4*B/full:.0f}/s in full precision, {4*B/half:.0f}/s in half',flush=True)
    while time.time()<end:
        d=data[rng.choice(len(data),p=size/size.sum())]; at=np.sort(rng.integers(0,len(d)-64,3*B//8)); r=np.concatenate([d[a:a+64:8] for a in at]) if False else d[np.sort(rng.integers(0,len(d),B*2))]
        r=r[usable(r)][:B]
        x,g=inputs(r); y=torch.from_numpy((r['result']>0).astype(np.float32)); q=torch.from_numpy(chance_of_score(r).astype(np.float32))
        if rng.random()<.5: x=x.transpose(2,3)
        f=(time.time()-t0)/(60*mins); 
        for gr in opt.param_groups: gr['lr']=lr*min(1,(step+1)/300)*.5*(1+math.cos(math.pi*min(f,1)))
        with torch.autocast('cpu',torch.bfloat16,enabled=HALF): z=net(x.contiguous(memory_format=torch.channels_last),g)
        z=z.float(); loss=F.binary_cross_entropy_with_logits(z[:,0],y)+.5*F.binary_cross_entropy_with_logits(z[:,1],q)
        opt.zero_grad(); loss.backward(); nn.utils.clip_grad_norm_(net.parameters(),1.); opt.step(); step+=1; run.append(loss.item())
        k=min(.999,step/(step+10))
        with torch.no_grad():
            for a,v in net.state_dict().items(): 
                if v.dtype.is_floating_point: ema[a].mul_(k).add_(v,alpha=1-k)
                else: ema[a]=v.clone()
        if time.time()-last>max(60,mins*3): last=time.time(); print(f'{(last-t0)/60:.0f} min, {step} steps, {step*B/(last-t0):.0f}/s, train {np.mean(run[-300:]):.4f}, aside',*(round(v,4) for v in judge(ema)),flush=True); torch.save({'net':net.state_dict(),'opt':opt.state_dict(),'ema':ema,'step':step,'spent':time.time()-t0},saved+'.new'); os.replace(saved+'.new',saved)
    print('end',step,'steps, aside',*(round(v,4) for v in judge(ema))); torch.save({'C':C,'N':N,'sd':ema},OUT+f'{name}.pt')
