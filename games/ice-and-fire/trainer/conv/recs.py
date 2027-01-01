import numpy as np
D=np.dtype([('boards','u1',(10,18)),('numbers','<i2',8),('score','<i2'),('start','<u4'),('turn','u1'),('flags','u1'),('result','i1'),('pad','u1')])
assert D.itemsize==206, D.itemsize
def load(p): return np.fromfile(p,D)
