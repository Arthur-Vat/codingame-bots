"""Re-check of four findings by release group, with the turns 9-20 standing gap."""
import numpy as np
from lib import *
meta=Meta(); G=meta.G
E=load_csv('events',22)
gi=meta.gidx(E[:,0]); side=side_of(meta,gi,E[:,1])
gt=E[:,2]; act=E[:,5]; dbn=dband(E[:,8]); phase=phase_of(gt)
stratum=(phase*4+lead_band(E[:,19]))*4+dbn
stand=(act<=1).astype(float)
grp={'v033+':meta.group[gi]==3,'v030-v032':meta.group[gi]==1,'older':meta.group[gi]==0}
m920=(gt>=9)&(gt<=20)
print('| subset | n Z / n U | matched diff turns 9-20 (95% CI) |')
for k,g in grp.items():
    r=compare(G,gi,side,stratum,80,stand,None,g&m920)
    print('| %s | %d / %d | %+.1f [%.1f, %.1f] |'%(k,r['n1'],r['n0'],100*r['stddiff'],100*r['stddiff_ci'][0],100*r['stddiff_ci'][1]))
