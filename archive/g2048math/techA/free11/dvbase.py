# dvbase.py: on the cached live base own16384 seed 2 (traces/reread/own16384_2/base.tr), the first board of each game where dvwin
# would fire (the played move dies on the next spawn with p >= 0.5, a never-dying legal move exists, tile sum under 31744).
# Writes dv_s2.txt: game move_index sum.
import sys, numpy as np
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from g import *
exec(open('/mnt/steamlibrary/g2048math/techA/win16/deathgate.py').read().split("for f in")[0])
d=np.fromfile('/mnt/steamlibrary/g2048math/traces/reread/own16384_2/base.tr','<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
out=open('dv_s2.txt','w'); n=0
for g in range(len(z)):
    x=d[st[g]:z[g]]; B=x[0::2]; A=x[1::2]
    for i in range(len(A)):
        b=int(B[i]); a=int(A[i]); s=tsum(b)
        if s>=31744: break
        if s<16384: continue
        c=cells(b)
        if c.count(0)>1: continue
        if pdie(a)>=0.5 and any(mv(b,j)!=b and mv(b,j)!=a and pdie(mv(b,j))==0 for j in range(4)):
            out.write(f'{g} {i} {s}\n'); n+=1; break
print(len(z),'games', n,'with a dvwin fire on the base path')
