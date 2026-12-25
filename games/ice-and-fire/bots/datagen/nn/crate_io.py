"""Between train.py's networks and the crate ice-and-fire-trainer's.

Usage: crate_io.py net IN.npz OUT.net | crate_io.py npz IN.net OUT.npz
"""
import sys
import numpy as np
KEYS = ('V', 'gw', 'hb', 'B', 'd0', 'd1', 'bias', 'bigw')
def shapes(h): return dict(V=(51, 8, h), gw=(11, h), hb=(h,), B=(78, 8), d0=(h + 11, 32), d1=(32,), bias=(8,), bigw=(2,))
if sys.argv[1] == 'net':
    z = np.load(sys.argv[2]); h = len(z['hb'])
    for k, s in shapes(h).items(): assert z[k].shape == s, (k, z[k].shape)
    body = np.concatenate([z[k].astype('<f4').reshape(-1) for k in KEYS])
    open(sys.argv[3], 'wb').write(b'IAFNET01' + np.uint32(h).tobytes() + body.tobytes())
else:
    b = open(sys.argv[2], 'rb').read(); assert b[:8] == b'IAFNET01'
    h = int(np.frombuffer(b, '<u4', 1, 8)[0]); a = np.frombuffer(b, '<f4', offset=12); out = {}; at = 0
    for k, s in shapes(h).items(): n = int(np.prod(s)); out[k] = a[at:at + n].reshape(s).astype(np.float16); at += n
    assert at == len(a)
    np.savez(sys.argv[3], e=np.zeros(8, np.float16), kz=np.float16(2), **out)
