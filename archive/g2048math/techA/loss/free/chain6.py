# chain6.py TRACE: the first board of each game holding 16384 8192 4096 2048 1024 512 at once (sum below 32768), oriented with 16384 on
# cell 0 and 8192 on cell 1; win rate by the cells of 4096, 2048, 1024, 512 and by the small-tile layout class. Writes c6.txt
# (game won left sum orientedboard shape).
import sys, numpy as np
from collections import Counter, defaultdict
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/loss/tup'); from orient import MAPS, apply, cells
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
d=np.fromfile(sys.argv[1],'<u8'); won=[l.startswith('1') for l in open(sys.argv[1].replace('.tr','.out'))]
z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]; W=defaultdict(lambda:[0,0]); out=open('c6.txt','w'); nreach=Counter()
for gi,(a0,e0) in enumerate(zip(st,z)):
    g=d[a0:e0]; G=g[0::2]
    c=((G[:,None]>>sh)&np.uint64(15)).astype(np.int64)
    ok=np.ones(len(G),bool)
    for e in (14,13,12,11,10,9): ok&=(c==e).sum(1)==1
    ok&=c.max(1)<15
    k=np.flatnonzero(ok)
    if len(k)==0: continue
    k=k[0]; b=int(G[k]); nreach[won[gi]]+=1
    for mp in MAPS:
        ob=apply(mp,b); oc=cells(ob)
        if oc[0]==14 and oc[1]==13: break
    else:
        ob=None
    if ob is None: shape='16384 not in a corner with 8192 beside'
    else: shape=' '.join(str(oc.index(e)) for e in (12,11,10,9))
    W[shape][won[gi]]+=1
    out.write(f"{gi} {int(won[gi])} {len(G)-1-k} {sum(1<<v for v in c[k] if v)} {ob if ob is None else format(ob,'016x')} {shape.replace(' ','_')}\n")
print("games reaching the six-tile chain, by won:",dict(nreach))
print("cells of 4096 2048 1024 512 (16384 on 0, 8192 on 1): games, lost, win rate")
for s,(l,w) in sorted(W.items(),key=lambda x:-sum(x[1]))[:30]: print(f"  {s:40s} {l+w:5d} {l:4d} {w/(l+w):.3f}")
