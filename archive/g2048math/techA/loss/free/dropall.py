# dropall.py: every board of the base trace with the oriented row 16384 8192 4096 2^m on c0..c3 (m 8 to 11, each unique, nothing
# bigger) where our move takes the row end 2^m off c3 although a legal move keeps the row. Counts by m and how often we drop,
# with win rates of games that drop (first drop per game) against games that hold the row through the same stage.
# Writes dropall.txt (game won m k sum board played keepmoves).
import sys, numpy as np
from collections import Counter, defaultdict
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/loss/tup'); from orient import MAPS, apply, cells
exec(open('dead1.py').read().split("sh=np.arange")[0].split("from collections import Counter")[1])
d=np.fromfile('/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_1.tr','<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
won=[l.startswith('1') for l in open('/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_1.out')]
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
out=open('dropall.txt','w'); nb=Counter(); nd=Counter(); gd=defaultdict(set); gs=defaultdict(set); nf=Counter()
for gi in range(len(st)):
    g=d[st[gi]:z[gi]]; G=g[0::2]; X=g[1::2]
    c=((G[:,None]>>sh)&np.uint64(15)).astype(np.int64)
    cand=np.flatnonzero(((c==14).sum(1)==1)&((c==13).sum(1)==1)&((c==12).sum(1)==1)&(c.max(1)<15))
    for k in cand:
        if k>=len(X) or int(X[k])==0: continue
        b=int(G[k])
        for mp in MAPS:
            oc=cells(apply(mp,b))
            if oc[:3]==[14,13,12]: break
        else: continue
        m=oc[3]
        if not 8<=m<=11 or (np.array(oc)==m).sum()!=1: continue
        ox=cells(apply(mp,int(X[k]))); pl=[dd for dd in range(4) if mv(oc,dd)!=oc and mv(oc,dd)==ox]
        if not pl: continue
        keep=[dd for dd in range(4) if mv(oc,dd)!=oc and mv(oc,dd)[:4]==[14,13,12,m]]
        nb[m]+=1; gs[m].add(gi)
        if ox[:4]!=[14,13,12,m]:
            if keep:
                nd[m]+=1; first=gi not in gd[m]; gd[m].add(gi)
                out.write(f"{gi} {int(won[gi])} {m} {k} {sum(1<<v for v in oc if v)} {apply(mp,b):016x} {pl[0]} {''.join(map(str,keep))} {int(first)}\n")
            else: nf[m]+=1
for m in (8,9,10,11):
    a=gs[m]; dr=gd[m]; hold=a-dr
    wd=np.mean([won[g] for g in dr]) if dr else float('nan'); wh=np.mean([won[g] for g in hold]) if hold else float('nan')
    print(f"head 2^{m}: {nb[m]} boards in {len(a)} games; dropped with a keep move {nd[m]} times in {len(dr)} games (forced {nf[m]}); "
          f"win {wd:.3f} for games that drop, {wh:.3f} for games that hold")
