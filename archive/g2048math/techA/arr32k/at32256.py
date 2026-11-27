# at32256.py: the oriented arrangement of tiles of 64 and more at the first board of tile sum 32256 or more (wall row 0 from c0),
# for the games that later lose the 2048 slot (P1), the other lowest-200 games, the top 200, and all 9,660 (with the rate of P1).
import numpy as np
from collections import Counter, defaultdict
from g import *
import classify as C
A=[l.split() for l in open('arrivals.txt')]; A.sort(key=lambda x:float(x[3]))
EV={(l.split()[0],l.split()[1]):int(l.split()[4]) for l in open('allev.txt')}
SL={(l.split()[0],l.split()[1]):int(l.split()[5]) for l in open('allev.txt')}
def key(b,thr=6):
    d=C.orient(cells(b)); return ' / '.join(' '.join(f"{1<<v if v>=thr else '.'}" for v in d[4*r:4*r+4]) for r in range(4))
T=defaultdict(list)
for x in A:
    seed,gi,k0=int(x[0]),int(x[1]),int(x[6]); B,Af,won=game(seed,gi)
    k=next((k for k in range(k0,0,-1) if tsum(B[k-1])<32256),None)
    if k is None: continue
    p1=EV[(x[0],x[1])]==1 and SL[(x[0],x[1])]>=32256
    T[key(B[k])].append((float(x[3]),int(x[2]),p1))
print(len(T),'arrangements at 32256')
rows=sorted(T.items(),key=lambda kv:-len(kv[1]))
for k,v in rows[:25]:
    v=np.array(v); print(f"{len(v):5d} value {v[:,0].mean():.4f} win {v[:,1].mean():.3f} slot lost later {int(v[:,2].sum()):3d} ({v[:,2].mean():.3f}) | {k}")
