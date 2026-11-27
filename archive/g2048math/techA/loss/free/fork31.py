# fork31.py: boards with the oriented row 16384 8192 4096 2048 (each unique, nothing bigger) where Down takes the 2048 off r0c3 unmerged and
# a legal move keeps the row. What we played (keep or drop), by the tile on r1c3, the number of empty cells, and whether Down and Up
# both merge in column 3. First such fork of each game: win rate by choice. Writes fork31.txt (game won k sum board played keep).
import sys, numpy as np
from collections import Counter, defaultdict
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/loss/tup'); from orient import MAPS, apply, cells
exec(open('/mnt/steamlibrary/g2048math/techA/loss/free/dead1.py').read().split("sh=np.arange")[0].split("from collections import Counter")[1])
d=np.fromfile('/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_1.tr','<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
won=[l.startswith('1') for l in open('/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_1.out')]
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
out=open('/mnt/steamlibrary/g2048math/techA/loss/free/fork31.txt','w'); C=Counter(); F=defaultdict(lambda:[0,0]); R1=defaultdict(Counter)
for gi in range(len(st)):
    g=d[st[gi]:z[gi]]; G=g[0::2]; X=g[1::2]
    c=((G[:,None]>>sh)&np.uint64(15)).astype(np.int64)
    cand=np.flatnonzero(((c==14).sum(1)==1)&((c==13).sum(1)==1)&((c==12).sum(1)==1)&((c==11).sum(1)==1)&(c.max(1)<15))
    first=True
    for k in cand:
        if k>=len(X) or int(X[k])==0: continue
        b=int(G[k])
        for mp in MAPS:
            oc=cells(apply(mp,b))
            if oc[:4]==[14,13,12,11]: break
        else: continue
        dn=mv(oc,3)
        if dn==oc or dn[3]==11 or 11 not in dn: continue   # the 2048 leaves r0c3 unmerged
        keep=[dd for dd in range(4) if mv(oc,dd)!=oc and mv(oc,dd)[:4]==[14,13,12,11]]
        if not keep: continue
        ox=cells(apply(mp,int(X[k]))); pl=[dd for dd in range(4) if mv(oc,dd)!=oc and mv(oc,dd)==ox]
        if not pl: continue
        p=pl[0]; drop=p==3 and 11 in ox and ox[3]!=11; col=[oc[3],oc[7],oc[11],oc[15]]
        upm=any(col[i]==col[i+1] and col[i] for i in range(1,3)) or (col[1]==0 and col[2]==col[3] and col[2])
        key=('drop' if drop else 'keep', 'U keeps' if 2 in keep else 'U does not keep')
        C[key]+=1; R1[oc[7]]['drop' if drop else 'keep']+=1
        if first: F['drop' if drop else 'keep'][won[gi]]+=1; first=False
        out.write(f"{gi} {int(won[gi])} {k} {sum(1<<v for v in oc if v)} {apply(mp,b):016x} {p} {''.join(map(str,keep))}\n")
print("forks (Down drops the 2048, a keep move exists), by choice and whether Up keeps:",dict(C))
print("by the tile on r1c3 (exponent): ",{k:dict(v) for k,v in sorted(R1.items())})
print("first fork of each game, win rate by choice:",{k:(sum(v),round(v[1]/sum(v),3)) for k,v in F.items()})
