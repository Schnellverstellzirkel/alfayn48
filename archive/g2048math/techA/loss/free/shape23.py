# shape23.py: games whose six-tile arrival has shape 2_6_5_3 (512 on r0c3, 2048 on r1c2) or 2_11_4_5 (2048 on r2c3), plus shape
# 2_3_4_5 for control. In the arrival's orientation (16384 on c0, 8192 on c1): where the last 2048 was created (the first board of
# the unbroken run of boards holding 16384 8192 4096 2048 up to the arrival) and every later cell change of that 2048.
import sys, numpy as np
from collections import Counter, defaultdict
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/loss/tup'); from orient import MAPS, apply, cells
d=np.fromfile('/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_1.tr','<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
L=[l.split() for l in open('c6.txt')]
R=defaultdict(Counter); W=defaultdict(lambda:[0,0]); ex=defaultdict(list)
for l in L:
    if l[5] not in ('2_6_5_3','2_11_4_5','2_3_4_5') or l[4]=='None': continue
    gi=int(l[0]); won=l[1]=='1'; g=d[st[gi]:z[gi]]; G=g[0::2]; ka=len(G)-1-int(l[2]); ab=int(G[ka])
    mp=[m for m in MAPS if cells(apply(m,ab))[0]==14 and cells(apply(m,ab))[1]==13][0]
    c=((G[:,None]>>sh)&np.uint64(15)).astype(np.int64)
    ok=((c==14).sum(1)==1)&((c==13).sum(1)==1)&((c==12).sum(1)==1)&((c==11).sum(1)==1)
    k0=ka
    while k0>0 and ok[k0-1]: k0-=1
    path=[]
    for k in range(k0,ka+1):
        oc=cells(apply(mp,int(G[k]))); p=oc.index(11)
        if not path or path[-1][1]!=p: path.append((k,p))
    born=path[0][1]; key=(l[5],born, ' '.join(str(p) for _,p in path))
    R[l[5]][(born,len(path)>1)]+=1; W[(l[5],born)][won]+=1
    if len(ex[key])<2: ex[key].append((gi,won,k0,ka))
for s in R:
    print(s,"(cell where the last 2048 was born, it moved later):",dict(R[s].most_common(8)))
for k,v in sorted(W.items(),key=lambda x:-sum(x[1])):
    if sum(v)>=3: print("  shape",k[0],"born on",k[1],":",sum(v),"games, win",f"{v[1]/sum(v):.3f}")
print("paths (shape born path):")
for k,v in sorted(ex.items(),key=lambda x:x[0]):
    if k[0]!='2_3_4_5': print("  ",k,v)
