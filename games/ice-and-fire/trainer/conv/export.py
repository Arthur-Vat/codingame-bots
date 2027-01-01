"""export.py FILE.near OUT.rs: writes a trained correction (near.py) as the bot's net/near/weights.rs: per row a scale, then its weights in steps of it, -750 to 749, three in two characters."""
import sys, numpy as np, torch
def alphabet():
    bad=lambda c: 0xD800<=c<0xE000 or c in (0x2028,0x2029,0xFEFF) or 0xFDD0<=c<0xFDF0 or 0x202A<=c<=0x202E or 0x2066<=c<=0x2069
    return [chr(c) for c in range(0x100,0xFFF0) if not bad(c)]
def rows(sd,C,H):
    n=lambda k: sd[k].double().numpy(); first=n('first.weight').reshape(C,20*9); where=n('where.weight').reshape(C,5)
    out=[np.concatenate([first[u],[n('first.bias')[u]],where[u]]) for u in range(C)]
    head=n('head.weight'); out+=[np.concatenate([head[i],[n('head.bias')[i]]]) for i in range(H)]
    o=n('out.weight'); b=n('out.bias'); t=n('turn.weight')
    return out,o,b,t
def pack(rows_,OUT,C,H,steps=750):
    A=alphabet(); B=len(A); assert B==63172
    scales=[]; q=[]
    for r in rows_:
        s=float('%.4g'%(np.abs(r).max()/(steps-1))); scales.append(s); q+=list(np.clip(np.round(r/s),-steps,steps-1).astype(int)+steps)
    q+=[steps]*(-len(q)%3)
    text=''
    for i in range(0,len(q),3):
        v=(q[i]*1500+q[i+1])*1500+q[i+2]; text+=A[v//B]+A[v%B]
    f=lambda s: np.format_float_positional(float('%.4g'%s),trim='0') if s>=1e-4 else ('%.3e'%s).replace('e-0','e-')
    open(OUT,'w').write(f'''//! Scratch: written by export.py.

pub const UNITS: usize = {C};
pub const HEAD: usize = {H};
#[rustfmt::skip]
pub const SCALES: [f32; {len(rows_)}] = [{', '.join(f(s) for s in scales)}];
pub const WEIGHTS: &str = "{text}";
'''); return scales
def unpack(path):
    import re
    t=open(path).read(); A={c:i for i,c in enumerate(alphabet())}; sc=[float(x) for x in re.search(r'SCALES: \[f32; \d+\] = \[([^\]]*)\]',t)[1].replace(',',' ').split()]
    w=re.search(r'WEIGHTS: &str = "(.*)";',t)[1]; g=[A[c] for c in w]; q=[]
    for i in range(0,len(g),2):
        v=g[i]*63172+g[i+1]; q+=[v//2250000-750,v//1500%1500-750,v%1500-750]
    return sc,np.array(q)
if __name__=='__main__':
    d=torch.load(sys.argv[1],map_location='cpu',weights_only=False); sd=d['sd']; C=d['C']; H=sd['out.weight'].shape[1]; assert not d.get('see') and d['on']==1
    r,o,b,t=rows(sd,C,H); r+=[o[0],b[0]+t[:,1],np.exp(-t[:,0])]; pack(r,sys.argv[2],C,H)
