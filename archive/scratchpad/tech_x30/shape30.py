# shapes of the big tiles at fixed sums inside 20480-28672: 16384 put at (0,0) by symmetry (max tuple), then the cells of
# the ranks 2..5 of the board (ties broken by cell). Death rate before 28672 by shape, ours against d8.
import numpy as np, glob, sys, collections
sys.path.insert(0, sys.argv[1]); from lib import SY
which=sys.argv[2]; S=int(sys.argv[3]); END=int(sys.argv[4])
files={'ours':sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')),'d8':sorted(glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin'))}[which]
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); SYA=np.array(SY)
T=collections.defaultdict(lambda:[0,0]); N=0
def pat(q):
    o=sorted(range(16),key=lambda i:(-q[i],i))[:6]; g=['.']*16
    for r,i in enumerate(o): g[i]='ABCDEF'[r]
    return '/'.join(''.join(g[r*4:r*4+4]) for r in range(2))+('' if all(x=='.' for x in g[8:]) else '+low')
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
        T[pat(q) if q[0]==14 else '16384 off corner'][int(died)]+=1
D=sum(v[1] for v in T.values()); print(f"{which} at sum {S}: {N} games, died before END {D} ({100*D/N:.2f}%)")
for k,v in sorted(T.items(),key=lambda kv:-sum(kv[1]))[:9]: print(f"   {k:22s} share {100*sum(v)/N:5.1f}%  died {v[1]:3d} ({100*v[1]/sum(v):.2f}%)")
