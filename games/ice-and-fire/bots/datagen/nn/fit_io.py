"""The first weights of fit.rs, as train.py draws them, and its result as train.py writes it.

Usage: fit_io.py start OUT.raw H SEED | fit_io.py end IN.raw OUT.npz H
"""
import sys
import numpy as np

KEYS = ('V', 'gw', 'hb', 'B', 'd0', 'd1', 'bias', 'bigw')
SETS = 'own+units+build+reach+strong+guard+front+tips+work'

def shapes(h): return dict(V=(51, 8, h), gw=(11, h), hb=(h,), B=(78, 8), d0=(h + 11, 32), d1=(32,), bias=(8,), bigw=(2,))

if sys.argv[1] == 'start':
    import jax, train
    h = int(sys.argv[3])
    P = train.init(jax.random.PRNGKey(int(sys.argv[4])), dict(arch='bits', h=h, d=32, r=8, act='crelu', bk=1, e2=0, ev=0, sets=SETS))
    for k, s in shapes(h).items(): assert P[k].shape == s, (k, P[k].shape)
    np.concatenate([np.asarray(P[k], np.float32).reshape(-1) for k in KEYS]).tofile(sys.argv[2])
else:
    a = np.fromfile(sys.argv[2], np.float32); out = {}; at = 0
    for k, s in shapes(int(sys.argv[4])).items(): n = int(np.prod(s)); out[k] = a[at:at + n].reshape(s).astype(np.float16); at += n
    assert at == len(a)
    np.savez(sys.argv[3], e=np.zeros(8, np.float16), kz=np.float16(2), **out)
