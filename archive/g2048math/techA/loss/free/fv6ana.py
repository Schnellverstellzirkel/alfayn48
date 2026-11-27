# fv6ana.py: fv6 split by k = empty cells after our Down (before the spawn), by shape and by the keep move tested.
import numpy as np, sys
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/loss/tup'); from orient import cells
from collections import defaultdict
B=[l.split() for l in open('fv6/boards.txt')]
A=np.array([l.startswith('1') for l in open('fv6/out_alt.out')],float); P=np.array([l.startswith('1') for l in open('fv6/out_played.out')],float)
K=len(A)//len(B); A=A.reshape(len(B),K); P=P.reshape(len(B),K); d=A-P
def grp(name,key):
    G=defaultdict(list)
    for j,b in enumerate(B): G[key(b)].append(j)
    print(name)
    for k in sorted(G):
        x=d[G[k]].ravel(); print(f"   {k}: {len(G[k])} rows, keep {A[G[k]].mean():.4f}, our Down {P[G[k]].mean():.4f}, keep minus Down {x.mean():+.4f} +- {x.std(ddof=1)/np.sqrt(len(x)):.4f}")
kd=lambda b: cells(int(b[8],16)).count(0)
grp("all",lambda b:'all')
grp("by k (empty cells after the Down)",kd)
grp("by shape and keep move",lambda b:b[10])
grp("by game result",lambda b:'won' if b[3]=='1' else 'lost')
# per board: mean over its keep moves, and the board's best keep (selection-biased)
G=defaultdict(list)
for j,b in enumerate(B): G[b[7]].append(j)
m=np.array([d[v].mean() for v in G.values()]); print("per board (mean over keep moves):",len(m),"boards, mean",m.mean().round(4),"; boards with keep >= +0.05:",(m>=0.05).sum(),"; <= -0.05:",(m<=-0.05).sum())
