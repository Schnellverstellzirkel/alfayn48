# headdrop.py TRACE: the head drop (fv3 board 0). Oriented boards (16384 on cell 0, 8192 on cell 1, 4096 on cell 2) from 28672 on with
# the chain head 2^m (m = 9 to 11) on r0c3, 2^(m-1) on r1c2, and a smaller stray on r1c3; the Down that lands the head on r1c3 next
# to 2^(m-1). Writes hd.txt (game won left sum board played downafter) for the boards where we did not play that Down.
import sys, numpy as np
from collections import Counter
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/loss/tup'); from orient import MAPS, apply, cells
exec(open('dead1.py').read().split("sh=np.arange")[0].split("from collections import Counter")[1])
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
d=np.fromfile(sys.argv[1],'<u8'); won=[l.startswith('1') for l in open(sys.argv[1].replace('.tr','.out'))]
z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]; out=open('hd.txt','w'); C=Counter()
for gi,(a0,e0) in enumerate(zip(st,z)):
    g=d[a0:e0]; G=g[0::2]; X=g[1::2]
    c=((G[:,None]>>sh)&np.uint64(15)).astype(np.int64)
    s=(np.where(c>0,1<<c,0)).sum(1)
    ok=(c==14).any(1)&(c==13).any(1)&(c==12).any(1)&(c.max(1)<15)&(s>=28672)
    for k in np.flatnonzero(ok):
        if k>=len(X) or int(X[k])==0: continue
        b=int(G[k])
        for mp in MAPS:
            ob=apply(mp,b); oc=cells(ob)
            if oc[0]==14 and oc[1]==13 and oc[2]==12: break
        else: continue
        m=oc[3]
        if not (9<=m<=11 and oc[6]==m-1 and 0<oc[7]<m-1): continue
        ox=cells(apply(mp,int(X[k]))); dn=mv(oc,3)
        if not (dn[7]==m and dn[3]==0): continue
        played=[dd for dd in range(4) if mv(oc,dd)!=oc and mv(oc,dd)==ox]
        p=played[0] if played else -1; C[(won[gi],p==3)]+=1
        if p!=3: out.write(f"{gi} {int(won[gi])} {len(X)-1-k} {int(s[k])} {ob:016x} {p} {sum(v<<(4*i) for i,v in enumerate(dn)):016x}\n")
print("head-drop boards by (won, we played the Down):", dict(C))
