# gambit pool: our rung-4 stage-start boards (first board to move with tile sum >= S, 16384 in the corner) where a move
# keeps the 16384 at (0,0) and pulls one or more row-0 big tiles (1024+) out of row 0. Two arms per board, both in the
# canonical frame: B = that break move (D when legal, the only one seen), A = the move our player played. Each board R times.
import numpy as np, glob, sys, collections
sys.path.insert(0, sys.argv[1]); from lib import SY, mv
R=int(sys.argv[2]); out=sys.argv[3]
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); SYA=np.array(SY)
def enc(q): return sum(int(v)<<(4*i) for i,v in enumerate(q))
rows=[]
for S in (20736,24832,28928,31000):
    C=collections.Counter()
    for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')):
        d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
        for a0,e0 in zip(st,z):
            g=d[a0:e0]
            if len(g)<6: continue
            c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
            if s[0]!=s[1]: continue
            Bd=c[0::2]; Af=c[1::2]; sB=np.where(Bd>0,1<<Bd,0).sum(1)
            k=np.flatnonzero((sB>=S)&(Bd.max(1)==14))
            if len(k)==0 or k[0]>=len(Af): continue
            t=k[0]; b=Bd[t]; q,p=max((tuple(int(x) for x in b[pp]),pp) for pp in SYA); q=list(q)
            if q[0]!=14 or q[1]<q[4]: continue
            C['boards']+=1
            qa=[int(x) for x in Af[t][p]]; big=[j for j in range(1,4) if q[j]>=10]
            opts=[dd for dd in 'LRUD' if (a:=mv(q,dd))!=q and a[0]==14 and any(a[j]!=q[j] for j in big)]
            if not opts: continue
            dd='D' if 'D' in opts else opts[0]; C[dd]+=1
            if mv(q,dd)==qa: C['played']+=1; continue
            rows.append((S,q.count(0),enc(mv(q,dd)),enc(qa)))
    print(S,dict(C))
rows.sort(key=lambda r:-r[0])
for arm,tag in ((0,'A'),(1,'B')):
    P=[];I=[]
    for S,e,bb,aa in rows:
        for r in range(R): P.append(aa if arm==0 else bb); I.append((S,e))
    np.array(P,dtype='<u8').tofile(out+tag+'.bin')
np.savetxt(out+'.idx',np.array(I),fmt='%d')
print(len(rows),'boards,',len(P)//2,'games per arm; by stage and empty:',collections.Counter((S,min(e,5)) for S,e,_,_ in rows))
