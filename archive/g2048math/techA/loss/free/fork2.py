# fork2.py: the narrow fork of fv6. Boards from fork31.txt (row 16384 8192 4096 2048, Down drops the 2048 unmerged, a keep move
# exists) with row 1 = 512 256 128 64 or 1024 256 128 64. What we played, by empty cells, whether Up merges in column 3; the
# game win rate by the move. Writes fork2.txt (game won k sum board played keep r1).
import sys
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/loss/tup'); from orient import cells
exec(open('dead1.py').read().split("sh=np.arange")[0].split("from collections import Counter")[1])
from collections import Counter, defaultdict
import numpy as np
C=defaultdict(Counter); W=defaultdict(list); out=open('fork2.txt','w'); seen=defaultdict(set)
for l in open('fork31.txt'):
    g,w,k,s,b,p,keep=l.split(); c=cells(int(b,16)); r1=tuple(c[4:8])
    if r1 not in ((9,8,7,6),(10,8,7,6)): continue
    up=mv(c,2); upmerge=sum(1 for v in up if v==0)>sum(1 for v in c if v==0)
    key=(('512' if r1[0]==9 else '1024')+' 256 128 64', 'Up merges' if upmerge else 'Up no merge', c.count(0))
    C[key]["LRUD"[int(p)]]+=1
    if g not in seen[key]: seen[key].add(g); W[(key,"LRUD"[int(p)])].append(w=='1')
    out.write(l.strip()+f" {r1[0]}\n")
for k in sorted(C): print(k, dict(C[k]))
print("first such board of each game, game win rate by our move:")
for k in sorted(W): print("  ",k,len(W[k]),round(np.mean(W[k]),3))
