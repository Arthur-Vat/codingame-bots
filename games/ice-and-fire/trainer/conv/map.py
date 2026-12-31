"""Scratch (E227). map.py train NAME KIND CHANNELS LAYERS MINUTES LR SEED, with DATA the folder of the positions (each .bin with what the bot's networks say beside it, .f32), OUT that of the network and NEAR the correction to start from. A deep network reads the position one whole turn before (the root of a search) and says, for each cell, what each unit of the correction's first layer counts there: the leaves then cost no more than the correction.
KIND: near, the correction alone, trained on; bias, the deep network only moves the correction's second layer; map, it also gives the weights by cell; tab, it gives a small network of its own for this root, UNITS units that read each cell's boards alone; both, map and tab; leaf, the same but it reads the leaf itself (a bar, too slow to play). A letter s after: symmetrical kernels, one weight a channel (depthwise)"""
import sys, time, math, glob, os
from conv import *
import near as nr
def lagged(d,i,lag=2):
    """Of the records `i`, those with one a whole turn before in the same playout."""
    i=i[i>=lag]; a,m,b=d[i-lag],d[i-1],d[i]
    ok=(a['start']==b['start'])&(a['turn']+1==b['turn'])&((a['flags']^b['flags'])&1==0)&(m['start']==b['start'])&((m['flags']^b['flags'])&1==1)&(m['turn']-a['turn']==(a['flags']&1))&usable(b)&((a['flags']&8)==0)
    return a[ok],b[ok],i[ok]
class Sym(nn.Module):
    """Depthwise, one weight for the four sides and one for the corners, then a mix of the channels."""
    def __init__(s,C):
        super().__init__(); s.side=nn.Parameter(torch.full((C,1,1,1),.12)); s.corner=nn.Parameter(torch.zeros(C,1,1,1)); s.mix=nn.Conv2d(C,C,1); s.C=C
        k=torch.zeros(3,3); k[0,1]=k[1,0]=k[1,2]=k[2,1]=1; q=torch.zeros(3,3); q[0,0]=q[0,2]=q[2,0]=q[2,2]=1; o=torch.zeros(3,3); o[1,1]=1
        s.register_buffer('k',torch.stack([k,q,o])[:,None],persistent=False)
    def forward(s,x): return s.mix(F.conv2d(x,s.side*s.k[0:1]+s.corner*s.k[1:2]+s.k[2:3],padding=1,groups=s.C))
class Deep(nn.Module):
    def __init__(s,K,N,C,H,sym):
        super().__init__(); conv=Sym if sym else lambda K:nn.Conv2d(K,K,3,padding=1)
        s.first=nn.Conv2d(PLANES,K,1 if sym else 3,padding=0 if sym else 1); s.where=nn.Conv2d(nr.PLACES,K,1,bias=False); s.nums=nn.Linear(NUMS,K); s.body=nn.ModuleList([conv(K) for _ in range(N)]); s.norm=nn.ModuleList([nn.BatchNorm2d(K) for _ in range(N+1)])
        s.wide=nn.ModuleList([nn.Linear(K,K) if i%2 else None for i in range(N)]); s.cell=nn.Conv2d(K,C,1); s.all=nn.Linear(K,H)
        for m in (s.cell,s.all): nn.init.normal_(m.weight,std=.01); nn.init.zeros_(m.bias)
    def forward(s,x,g):
        v=x[:,0:1]; n=v.sum((2,3)).clamp(min=1); h=(s.first(x)+s.where(nr.WHERE)+s.nums(g)[:,:,None,None])*v
        for i,c in enumerate(s.body):
            y=F.relu(s.norm[i](h))
            if s.wide[i] is not None: y=y+F.relu(s.wide[i]((y*v).sum((2,3))/n))[:,:,None,None]
            h=(h+c(y))*v
        h=F.relu(s.norm[-1](h))*v; mean=h.sum((2,3))/n; return s.cell(h)*v,s.all(mean),h,mean
UNITS=int(os.environ.get('UNITS','8')); READ=slice(2,18)
class Tab(nn.Module):
    """From the root's features, the weights of UNITS units for each cell and each of its boards."""
    def __init__(s,K):
        super().__init__(); s.make=nn.Conv2d(K,16*UNITS,1); nn.init.normal_(s.make.weight,std=.02); s.base=nn.Linear(K,UNITS); s.out=nn.Linear(2*UNITS,2); nn.init.normal_(s.out.weight,std=.05); nn.init.zeros_(s.out.bias)
    def forward(s,h,mean,x):
        n,_,a,b=x.shape; w=s.make(h).view(n,UNITS,16,a,b); t=(w*x[:,None,READ]).sum((2,3,4))/6+s.base(mean); return s.out(torch.cat([F.relu(t),F.relu(-t)],1))
class Map(nn.Module):
    def __init__(s,C,H,K,N,kind,sym):
        super().__init__(); s.near=nr.Near(C); s.kind=kind; s.tab=Tab(K) if kind in ('tab','both') else None
        if kind!='near': s.deep=Deep(K,N,C,H,sym); s.take=nn.Linear(C,H,bias=False); nn.init.normal_(s.take.weight,std=.05)
    def forward(s,rx,rg,x,g,t,base):
        q=s.near; free=x[:,0:1]-x[:,2:3]-x[:,3:4]; h=F.relu(q.first(x)+q.where(nr.WHERE))*x[:,0:1]
        a=q.head(torch.cat([(h*k).sum((2,3))/24 for k in (x[:,4:5],x[:,5:6],free)]+[g],1))
        if s.kind!='near':
            cell,all_,f,mean=s.deep(rx,rg); a=a+all_
            if s.kind not in ('bias','tab'): a=a+s.take((h*cell).sum((2,3))/24*4)
        e=q.turn(t); more=0 if s.tab is None else s.tab(f,mean,x)
        return (q.out(F.relu(a))+more+(e[:,0].exp()*base)[:,None]+e[:,1:]).float()
if __name__=='__main__':
    name,kind,K,N,mins,lr,seed=sys.argv[2],sys.argv[3],int(sys.argv[4]),int(sys.argv[5]),float(sys.argv[6]),float(sys.argv[7]),int(sys.argv[8]); sym=kind.endswith('s'); kind=kind[:-1] if sym else kind
    torch.manual_seed(seed); rng=np.random.default_rng(seed); torch.set_num_threads(int(os.environ.get('THREADS','4')))
    files=sorted(glob.glob(os.environ['DATA']+'/**/*.bin',recursive=True)); say=lambda f: np.memmap(f[:-4]+'.f32','<f4','r'); scale=100/80
    data=[(np.memmap(f,recs.D,'r'),say(f)) for f in files]; (a,ab),data=data[-1],data[:-1]; size=np.array([len(d) for d,_ in data]); print(len(files),'parts,',size.sum(),'positions',flush=True)
    a=np.array(a[:260000]); ra,la,ia=lagged(a,np.arange(2,len(a))); ra,la,ab=ra[:80000],la[:80000],(ab[:260000][ia]*scale)[:80000].astype(np.float32); print(len(la),'aside')
    c=torch.load(os.environ['NEAR'],weights_only=False); H=c['sd']['out.weight'].shape[1]; nr.HID=H; net=Map(c['C'],H,K,N,kind,sym); net.near.load_state_dict(c['sd'],strict=False)
    deep=[p for n,p in net.named_parameters() if not n.startswith('near.')]; print('weights of the deep part',sum(p.numel() for p in deep),flush=True)
    opt=torch.optim.AdamW([{'params':net.near.parameters(),'of':.3},{'params':deep,'of':1.}] if deep else [{'params':net.near.parameters(),'of':.3}],lr,weight_decay=1e-2)
    B=1024; t0=time.time(); end=t0+60*mins; step=0; ema={k:v.clone() for k,v in net.state_dict().items()}; run=[]
    prep=lambda ro,le: (inputs(le if kind=='leaf' else ro),inputs(le),nr.turns(le))
    (arx,arg),(ax,ag),at=prep(ra,la); ay=torch.from_numpy((la['result']>0).astype(np.float32)); ab=torch.from_numpy(ab)
    phases=[(1,5),(6,8),(9,11),(12,40)]
    def judge(sd):
        keep={k:v.clone() for k,v in net.state_dict().items()}; net.load_state_dict(sd); net.eval()
        with torch.no_grad(): z=torch.cat([net(arx[i:i+2048],arg[i:i+2048],ax[i:i+2048],ag[i:i+2048],at[i:i+2048],ab[i:i+2048])[:,0] for i in range(0,len(ax),2048)])
        net.load_state_dict(keep); net.train(); l=F.binary_cross_entropy_with_logits(z,ay,reduction='none'); return [l.mean().item()]+[l[(at>=p)&(at<=q)].mean().item() for p,q in phases]
    def batch():
        k=rng.choice(len(data),p=size/size.sum()); d,b=data[k]; i=np.sort(rng.integers(2,len(d),B*3)); ro,le,i=lagged(d,i); o=rng.permutation(len(i))[:B]; return ro[o],le[o],b[i[o]]*scale
    print('start',*(round(v,4) for v in judge(ema)),flush=True); last=time.time(); HALF=False
    def pace(half):
        ro,le,v=batch(); (rx,rg),(x,g),t=prep(ro,le); z=time.time()
        for _ in range(3):
            with torch.autocast('cpu',torch.bfloat16,enabled=half): l=net(rx,rg,x,g,t,torch.from_numpy(v.astype(np.float32))).mean()
            l.backward()
        opt.zero_grad(); return time.time()-z
    pace(False); full,half=pace(False),pace(True); HALF=half<full; print('half precision',HALF,flush=True)
    while time.time()<end:
        ro,le,v=batch(); (rx,rg),(x,g),t=prep(ro,le); y=torch.from_numpy((le['result']>0).astype(np.float32)); q=torch.from_numpy(chance_of_score(le).astype(np.float32))
        if rng.random()<.5: rx,x=rx.transpose(2,3).contiguous(),x.transpose(2,3).contiguous()
        f=(time.time()-t0)/(60*mins)
        for gr in opt.param_groups: gr['lr']=lr*gr['of']*min(1,(step+1)/300)*.5*(1+math.cos(math.pi*min(f,1)))
        with torch.autocast('cpu',torch.bfloat16,enabled=HALF): z=net(rx,rg,x,g,t,torch.from_numpy(v.astype(np.float32)))
        loss=F.binary_cross_entropy_with_logits(z[:,0],y)+.5*F.binary_cross_entropy_with_logits(z[:,1],q)
        opt.zero_grad(); loss.backward(); nn.utils.clip_grad_norm_(net.parameters(),1.); opt.step(); step+=1; run.append(loss.item()); k=min(.999,step/(step+10))
        with torch.no_grad():
            for n,p in net.state_dict().items():
                if p.dtype.is_floating_point: ema[n].mul_(k).add_(p,alpha=1-k)
                else: ema[n]=p.clone()
        if time.time()-last>max(60,mins*6): last=time.time(); print(f'{(last-t0)/60:.0f} min, {step} steps, {step*B/(last-t0):.0f}/s, train {np.mean(run[-300:]):.4f}, aside',*(round(v,4) for v in judge(ema)),flush=True)
    print('end',step,'steps, aside',*(round(v,5) for v in judge(ema))); torch.save({'kind':kind,'sym':sym,'K':K,'N':N,'C':c['C'],'H':H,'sd':ema},os.environ.get('OUT','.')+f'/{name}.map')
