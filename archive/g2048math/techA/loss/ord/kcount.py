# kcount.py: boards from the 31744 arrival on, by the number K of tiles >= 2^G (G = 5, 6, 7), with walls distinct or not
import sys, numpy as np
from collections import Counter
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
d=np.fromfile(sys.argv[1],'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
C={g:Counter() for g in (5,6,7)}; tot=0
for a0,e0 in zip(st,z):
    g=d[a0:e0]; G=g[0::2]
    c=((G[:,None]>>sh)&np.uint64(15)).astype(np.int8)
    ok=np.all([(c==k).any(1) for k in range(10,15)],axis=0)&(c.max(1)<15); i0=np.flatnonzero(ok)
    if len(i0)==0: continue
    for r in c[i0[0]:]:
        if r.max()>=15: break
        tot+=1
        for gg in (5,6,7):
            w=r[r>=gg]; C[gg][(len(w), len(set(w.tolist()))==len(w))]+=1
print("boards", tot)
for gg in (5,6,7):
    print("G",gg, sorted(((k,dist),n) for (k,dist),n in C[gg].items() if n>tot*0.005))
