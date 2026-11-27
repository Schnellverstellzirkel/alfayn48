# crossana.py: cross-play read. Per side: record wins (se), source wins on the same starts (paired), final tile sum of losses,
# the step where the record leaves the source line, and the kind of first different move (does it move one of the 4 big tiles).
import numpy as np, sys
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/loss/tup'); from orient import cells
from collections import Counter
L=[l.split() for w in (0,1) for l in open(f'cross_w{w}.out')]
f=lambda c:' / '.join(' '.join(f"{1<<v if v else '.'}" for v in c[4*r:4*r+4]) for r in range(4))
for side,name in (('A','ours (row arrivals)'),('B','record (own arrivals)')):
    R=[l for l in L if l[1]==side]
    if not R: continue
    w=np.array([int(l[4]) for l in R]); s=np.array([int(l[3]) for l in R]); n=len(R)
    print(f"{name}: {n} games, record wins {w.mean():.3f} +- {w.std(ddof=1)/np.sqrt(n) if n>1 else 0:.3f}; source wins on the same starts {s.mean():.3f}; "
          f"record minus source {np.mean(w-s):+.3f} +- {np.std(w-s,ddof=1)/np.sqrt(n) if n>1 else 0:.3f}; both won {((w==1)&(s==1)).sum()}, record only {((w==1)&(s==0)).sum()}, source only {((w==0)&(s==1)).sum()}, both lost {((w==0)&(s==0)).sum()}")
    print("   final tile sum of record losses:",sorted(int(l[5]) for l in R if l[4]=='0'))
    dv=[int(l[9]) for l in R]; print("   step where the record leaves the source line:",sorted(dv)[:40],"... median",int(np.median(dv)))
    K=Counter()
    for l in R:
        if int(l[9])<0: K['never left']+=1; continue
        b=cells(int(l[11],16)); sa=cells(int(l[12],16)); ra=cells(int(l[13],16))
        big=[i for i in range(16) if b[i]>=11]
        K[('record moves a big tile' if any(ra[i]!=b[i] for i in big) else 'record keeps the big tiles',
           'source moves a big tile' if any(sa[i]!=b[i] for i in big) else 'source keeps them')]+=1
    print("   first different move:",dict(K))
