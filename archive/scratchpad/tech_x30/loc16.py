import numpy as np, glob, collections, sys
sys.path.insert(0, sys.argv[1]); from lib import SY
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
def show(b): return ' / '.join(' '.join(f'{x:2d}' if x else ' .' for x in b[r*4:r*4+4]) for r in range(4))
def canon(b):
    best=None
    for p in SY:
        q=b[p]; k=tuple(int(x) for x in q)
        if q[0]==b.max() and (best is None or k>best): best=k
    return list(best) if best else [int(x) for x in b]
fin=[]; n=0
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')):
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a,e in zip(st,z):
        g=d[a:e]
        if len(g)<6: continue
        c=((g[-1:,None]>>sh)&np.uint64(15)).astype(np.int64)[0]; s=int(np.where(c>0,1<<c,0).sum())
        n+=1
        if c.max()<14 and s>=12288: fin.append((s,canon(c)))
print("games", n, "died between 12288 and 16384 without a 16384:", len(fin))
print("tile sum at death:", np.percentile([f[0] for f in fin],[10,25,50,75,90]).astype(int))
cnt=collections.Counter(tuple(x for x in f[1] if x>=9) for f in fin); print("big tiles (512 and up) at death:", cnt.most_common(8))
for s,b in sorted(fin)[::max(1,len(fin)//14)]: print(f"  {s:6d}  {show(b)}")
