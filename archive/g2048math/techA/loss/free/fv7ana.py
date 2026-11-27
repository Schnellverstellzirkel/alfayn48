# fv7ana.py: fv7 (Down against our keep on kept boards of the fork) split by the cell of row 2's largest tile, by our keep move
# and by the next-spawn death chance of each arm.
import numpy as np, sys
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/loss/tup'); from orient import cells
exec(open('dead1.py').read().split("sh=np.arange")[0].split("from collections import Counter")[1])
from collections import defaultdict
B=[l.split() for l in open('fv7/boards.txt')]
A=np.array([l.startswith('1') for l in open('fv7/out_alt.out')],float); P=np.array([l.startswith('1') for l in open('fv7/out_played.out')],float)
K=len(A)//len(B); A=A.reshape(len(B),K); P=P.reshape(len(B),K); d=A-P
def grp(name,key):
    G=defaultdict(list)
    for j,b in enumerate(B): G[key(b)].append(j)
    print(name)
    for k in sorted(G):
        x=d[G[k]].ravel(); m=d[G[k]].mean(1)
        print(f"   {k}: {len(G[k])} boards, Down {A[G[k]].mean():.3f}, keep {P[G[k]].mean():.3f}, Down minus keep {x.mean():+.4f} +- {x.std(ddof=1)/np.sqrt(len(x)):.4f}; boards with Down +0.1 or more: {(m>=0.1).sum()}")
def r2max(b):
    c=cells(int(b[7],16)); r2=c[8:12]; i=max(range(4),key=lambda i:r2[i]); return f"row 2 max {1<<r2[i]} on c{i}"
grp("all",lambda b:'all')
grp("by where row 2's largest tile sits",lambda b:'on c3' if r2max(b).endswith('c3') else 'off c3')
grp("by row 2 max and cell",r2max)
grp("by class (empty, Up merges, our move)",lambda b:b[10])
grp("by next-spawn death chance (Down, keep)",lambda b:(round(kill(cells(int(b[9],16))),1),round(kill(cells(int(b[8],16))),1)))
o=np.argsort(-d.mean(1)); f=lambda c:' / '.join(' '.join(f"{1<<v if v else '.'}" for v in c[4*r:4*r+4]) for r in range(4))
print("boards where the Down gains most:"); [print(f"   {d[j].mean():+.3f} {B[j][10]} {f(cells(int(B[j][7],16)))}") for j in o[:12]]
