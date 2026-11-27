# shapes with the real exponents: at the first board of tile sum >= S, the canonical rows 0 and 1 keeping only tiles of
# 2^MINE or more (others '.'), counts and deaths before END.
import numpy as np, glob, sys, collections
sys.path.insert(0, sys.argv[1]); from lib import SY
which=sys.argv[2]; S=int(sys.argv[3]); END=int(sys.argv[4]); MINE=int(sys.argv[5])
files={'ours':sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')),'d8':sorted(glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin'))}[which]
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); SYA=np.array(SY)
T=collections.defaultdict(lambda:[0,0]); N=0
for f in files:
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]
        if len(g)<6: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64)
        if c.max()<14: continue
        s=np.where(c>0,1<<c,0).sum(1); B=c[0::2] if s[0]==s[1] else c; sB=np.where(B>0,1<<B,0).sum(1)
        k=np.flatnonzero(sB>=S)
        if len(k)==0: continue
        b=B[k[0]]
        if b.max()!=14: continue
        N+=1; died=(c.max()<15) and s.max()<END
        q=max((tuple(int(x) for x in b[p]) for p in SYA))
        lab=' / '.join(' '.join(f'{x:2d}' if x>=MINE else ' .' for x in q[r*4:r*4+4]) for r in range(3))
        T[lab][int(died)]+=1
D=sum(v[1] for v in T.values()); print(f"{which} at sum {S}: {N} games, died before {END}: {D} ({100*D/N:.2f}%)")
for k,v in sorted(T.items(),key=lambda kv:-sum(kv[1]))[:8]: print(f"   {k}   share {100*sum(v)/N:5.1f}%  died {v[1]:3d} ({100*v[1]/sum(v):.2f}%)")
