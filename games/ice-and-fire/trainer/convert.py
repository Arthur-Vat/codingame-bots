# Old records (308 bytes) to the new ones (206 bytes), dropping those the training left out (k != 0).
import sys, numpy as np
DT=np.dtype([('p','u1',(15,18)),('n','<i2',(8,)),('turn','u1'),('seat','u1'),('ev','<i4'),('score','<i4'),('game','<u4'),('res','i1'),('exp','u1'),('left','<u2'),('fl','u1'),('k','u1'),('m','<i2')])
NEW=np.dtype([('b','u1',(10,18)),('n','<i2',(8,)),('score','<i2'),('start','<u4'),('turn','u1'),('flags','u1'),('result','i1'),('pad','u1')])
assert DT.itemsize==308 and NEW.itemsize==206
for src,dst in zip(sys.argv[1::2],sys.argv[2::2]):
    a=np.fromfile(src,DT); a=a[a['k']==0]; p=a['p'].transpose(1,0,2); r=np.zeros(len(a),NEW)
    valid,spots,ox,ax,oy,ay,ux,uy,l1,l2,l3,tw,mi,rx,ry=p; u=ux|uy
    for i,b in enumerate([valid,spots,ox,oy,ax|ay,(u&(l1|l3))|mi,u&(l2|l3),tw|mi,rx,ry]): r['b'][:,i]=b
    r['n']=a['n']; r['score']=np.clip(a['score'],-30000,30000); r['start']=a['game']; r['turn']=a['turn']; r['result']=a['res']
    fl=a['fl']; r['flags']=(a['seat']&1)|np.where(fl&1,2,0)|np.where((fl&2)>0,4,0); r.tofile(dst); print(len(a),'positions', (fl&4==0).sum(),'without a score')
