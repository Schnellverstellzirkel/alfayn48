# drop23.py: in games of shapes 2_6_5_3 and 2_11_4_5 (and the 2_3_4_5 games where the 2048 moved), the first move that takes the
# last 2048 off r0c3 (arrival orientation). Board, played move, the legal moves that keep 16384 8192 4096 2048 on c0..c3, and what
# sat on r1c3 and below. Writes drop23.txt (game won shape k ka sum board played keepmoves).
import sys, numpy as np
from collections import Counter
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/loss/tup'); from orient import MAPS, apply, cells
exec(open('dead1.py').read().split("sh=np.arange")[0].split("from collections import Counter")[1])
d=np.fromfile('/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_1.tr','<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
N="LRUD"; f=lambda c:' / '.join(' '.join(f"{1<<v if v else '.':>5}" for v in c[4*r:4*r+4]) for r in range(4))
out=open('drop23.txt','w'); C=Counter(); n=0
for l in open('c6.txt'):
    l=l.split()
    if l[5] not in ('2_6_5_3','2_11_4_5','2_3_4_5') or l[4]=='None': continue
    gi=int(l[0]); won=l[1]=='1'; g=d[st[gi]:z[gi]]; G=g[0::2]; X=g[1::2]; ka=len(G)-1-int(l[2]); ab=int(G[ka])
    mp=[m for m in MAPS if cells(apply(m,ab))[0]==14 and cells(apply(m,ab))[1]==13][0]
    c=((G[:,None]>>sh)&np.uint64(15)).astype(np.int64)
    ok=((c==14).sum(1)==1)&((c==13).sum(1)==1)&((c==12).sum(1)==1)&((c==11).sum(1)==1)
    k0=ka
    while k0>0 and ok[k0-1]: k0-=1
    for k in range(k0,ka):
        oc=cells(apply(mp,int(G[k]))); on=cells(apply(mp,int(G[k+1])))
        if oc[:4]==[14,13,12,11] and on[3]!=11:
            ox=cells(apply(mp,int(X[k]))); pl=[dd for dd in range(4) if mv(oc,dd)!=oc and mv(oc,dd)==ox]
            keep=[dd for dd in range(4) if mv(oc,dd)!=oc and mv(oc,dd)[:4]==[14,13,12,11]]
            s=sum(1<<v for v in oc if v)
            out.write(f"{gi} {int(won)} {l[5]} {k} {ka} {s} {apply(mp,int(G[k])):016x} {pl[0] if pl else -1} {''.join(map(str,keep)) or '-'}\n")
            C[(l[5],'forced' if not keep else 'chosen')]+=1
            if n<14 and l[5]!='2_3_4_5': print(gi,int(won),l[5],"k",k,"to arrival",ka-k,"sum",s,"played",N[pl[0]] if pl else '?',"keep moves",''.join(N[x] for x in keep) or 'none'); print("    ",f(oc)); n+=1
            break
print(dict(C))
