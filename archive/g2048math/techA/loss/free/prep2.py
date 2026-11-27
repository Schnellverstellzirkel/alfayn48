# prep2.py TRACE OUTDIR: our boards with 16384 8192 4096 and tile sum 28672 to 31743 (before the 31744 arrival), oriented with the 16384
# on cell 0 and the 8192 on cell 1. Counts by (G, K) and whether row 0 is all walls; writes q2_G_K.txt (oriented board) and m2_G_K.txt
# (game won moves_left tilesum oriented_board oriented_after) for the sets asked.
import sys, numpy as np
from collections import Counter
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/loss/tup'); from orient import MAPS, apply, cells
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
d=np.fromfile(sys.argv[1],'<u8'); won=[l.startswith('1') for l in open(sys.argv[1].replace('.tr','.out'))]
z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]; want=set(tuple(map(int,x.split('_'))) for x in sys.argv[3:])
F={w:(open(f'{sys.argv[2]}/q2_{w[0]}_{w[1]}.txt','w'),open(f'{sys.argv[2]}/m2_{w[0]}_{w[1]}.txt','w')) for w in want}
C=Counter(); nb=0; nor=0
for gi,(a0,e0) in enumerate(zip(st,z)):
    g=d[a0:e0]; G=g[0::2]; X=g[1::2]
    c=((G[:,None]>>sh)&np.uint64(15)).astype(np.int64)
    s=(np.where(c>0,1<<c,0)).sum(1)
    ok=(c==14).any(1)&(c==13).any(1)&(c==12).any(1)&(c.max(1)<15)&(s>=28672)&(s<31744)
    for k in np.flatnonzero(ok):
        if k>=len(X) or int(X[k])==0: continue
        nb+=1; b=int(G[k])
        for mp in MAPS:
            ob=apply(mp,b); oc=cells(ob)
            if oc[0]==14 and oc[1]==13: break
        else: continue
        nor+=1; ox=apply(mp,int(X[k]))
        for gg in (5,6,7,8):
            w=[e for e in oc if e>=gg]; dist=len(set(w))==len(w); row=all(oc[i]>=gg for i in range(4))
            C[(gg,len(w),row,dist)]+=1
            if (gg,len(w)) in F and dist:
                F[(gg,len(w))][0].write(f"{ob:016x}\n"); F[(gg,len(w))][1].write(f"{gi} {int(won[gi])} {len(X)-1-k} {int(s[k])} {ob:016x} {ox:016x} {int(row)}\n")
for a,b in F.values(): a.close(); b.close()
print("boards",nb,"oriented (16384 cell 0, 8192 cell 1)",nor)
for gg in (5,6,7,8): print(gg, sorted(((k,row),n) for (g_,k,row,dist),n in C.items() if g_==gg and dist and n>nor*0.01))
