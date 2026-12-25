# The same positions and weights through train.py's own network and losses, against fit.rs.
import sys, importlib.util, subprocess, numpy as np
S='/tmp/claude-0/-home-user-codingame-bots/b3f3605c-2ca7-5b57-9ea3-a49671f4c9e1/scratchpad'
sp=importlib.util.spec_from_file_location('tt',S+'/train-teach.py'); T=importlib.util.module_from_spec(sp); sp.loader.exec_module(T)
import jax, jax.numpy as jnp, optax
SETS='own+units+build+reach+strong+guard+front+tips+work'; G=11; B=2048
data=S+'/gt/x.bin'; a=np.fromfile(data,T.DT)
rows=a[(a['k']==0)&(a['turn']>=1)&(a['game']%25!=0)][:B]
f={k:jnp.array(v) for k,v in T.feats(rows,False,SETS).items()}
tau=lambda x: jnp.tanh(x/3.)
flat=lambda P: np.concatenate([np.asarray(P[k],np.float32).reshape(-1) for k in('V','gw','hb','B')]+[np.asarray(P['d0'],np.float32).reshape(-1),np.asarray(P['d1'],np.float32).reshape(-1),np.asarray(P['bias'],np.float32),np.asarray(P['bigw'],np.float32)])
for H in (64,128):
    o=dict(arch='bits',h=H,d=32,r=8,act='crelu',bk=1,e2=0,ev=0,he=0.,sets=SETS,gm=np.ones(G,np.float32),dp=0)
    P=T.init(jax.random.PRNGKey(3),o)
    def loss(P):
        z=T.net(P,f,o); y=f['y']; ok=(f['big'].sum(1)==0)&~jnp.isnan(f['sc'])
        err=tau(z)-tau(jnp.nan_to_num(f['sc'])); sq=jnp.where(ok,err**2,0.)*10
        played=~f['side']&(f['s']<=99)&(f['big'].sum(1)==0)&(f['y']!=.5)
        return jnp.where(played,.2*sq+3.*optax.sigmoid_binary_cross_entropy(T.odds(z,f['s'],f['g'][:,5]),y),sq).mean()
    l,g=jax.value_and_grad(loss)(P)
    flat(P).tofile(S+'/fit/init.raw')
    out=subprocess.run([S+'/fit/fit','data='+data,'init='+S+'/fit/init.raw',f'h={H}','b=%d'%B,'steps=1','threads=1','check=1','out='+S+'/fit/o.raw'],capture_output=True,text=True,cwd=S+'/fit')
    print(out.stdout, out.stderr[-500:]); r=np.fromfile(S+'/fit/grad.raw',np.float32); j=flat(g)
    print(f'H={H} JAX loss {float(l):.6f}; gradient: relative difference {np.linalg.norm(r-j)/np.linalg.norm(j):.2e}, largest {np.abs(r-j).max():.2e} of {np.abs(j).max():.2e}')
