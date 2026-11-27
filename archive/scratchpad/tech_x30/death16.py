import numpy as np, glob, sys, collections
sys.path.insert(0, sys.argv[1]); from lib import SY
which=sys.argv[2]
files={'ours':sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'))[:6],'d8':sorted(glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin'))}[which]
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); SYA=np.array(SY)
def show(b): return ' / '.join(' '.join(f'{x:2d}' if x else ' .' for x in b[r*4:r*4+4]) for r in range(4))
bins=[16384,20480,24576,28672]; cnt=collections.Counter(); n=0; ex=collections.defaultdict(list); big=collections.Counter()
for f in files:
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]
        if len(g)<6: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64)
        if c.max()<14: continue
        n+=1; s=np.where(c>0,1<<c,0).sum(1); fin=int(s.max())
        if c.max()>=15 or fin>=28672: continue
        bi=max(i for i in range(3) if fin>=bins[i]); cnt[bi]+=1
        b=c[-1]; q=max(tuple(int(x) for x in b[p]) for p in SYA)
        big[(bi,tuple(sorted([x for x in q if x>=9],reverse=True)))]+=1
        if len(ex[bi])<4: ex[bi].append(show(list(q)))
print(which, n, "games with a 16384")
for bi in range(3): print(f"  died in {bins[bi]}-{bins[bi+1]}: {cnt[bi]} ({100*cnt[bi]/n:.2f}%)", ' | '.join(ex[bi][:3]))
for bi in range(3): print(f"   big tiles at death {bins[bi]}-{bins[bi+1]}:", [(k[1],v) for k,v in big.most_common() if k[0]==bi][:4])
