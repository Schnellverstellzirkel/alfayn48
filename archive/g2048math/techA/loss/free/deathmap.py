# deathmap.py TRACE: where lost games die: final tile sum band and the largest tiles at death.
import sys, numpy as np
from collections import Counter
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
d=np.fromfile(sys.argv[1],'<u8'); won=[l.startswith('1') for l in open(sys.argv[1].replace('.tr','.out'))]
z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]; C=Counter(); T=Counter()
for gi,(a0,e0) in enumerate(zip(st,z)):
    if won[gi]: continue
    g=d[a0:e0]; G=g[0::2]; b=int(G[-1]); c=[(b>>(4*i))&15 for i in range(16)]
    s=sum(1<<v for v in c if v); C[s//1024]+=1
    big=sorted([v for v in c if v>=9],reverse=True); T[' '.join(str(1<<v) for v in big)]+=1
print("lost games by final sum (k = 1024):"); [print(f"  {k}k-{k+1}k: {n}") for k,n in sorted(C.items())]
print("largest tiles (512 and up) at death, top 25:"); [print(f"  {n:4d}  {t}") for t,n in T.most_common(25)]
