import numpy as np, glob, collections
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
def show(row): return ' / '.join(' '.join(f'{x:2d}' if x else ' .' for x in row[r*4:r*4+4]) for r in range(4))
def canon_top(row, lo=8):
    g=np.array(row).reshape(4,4); best=None
    for k in range(4):
        for t in (False,True):
            r=np.rot90(g,k); r=r.T if t else r
            key=tuple(int(x) if x>=lo else 0 for x in r.flatten())
            if best is None or key>best: best=key
    return best
cls=collections.defaultdict(lambda:[0,0]); ex=[]; nmv=[]
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')):
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a,e in zip(st,z):
        g=d[a:e]
        if len(g)<6: continue
        c0=((g[:2,None]>>sh)&np.uint64(15)).astype(np.int64); s0=np.where(c0>0,1<<c0,0).sum(1)
        bs=g[::2] if s0[0]==s0[1] else g
        c=((bs[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
        k=np.flatnonzero(s>=30720)
        if len(k)==0 or s[0]>64 or c[k[0]].max()>=15: continue
        won=c.max()>=15; died=(not won) and s.max()<31000
        i0=k[0]; key=canon_top(c[i0].tolist()); cls[key][int(died)]+=1
        if died:
            nmv.append(len(bs)-i0)
            if len(ex)<5: ex.append((show(c[i0].tolist()), show(c[-1].tolist()), len(bs)-i0))
print("moves from 30720 to the death (died before 31000):", np.percentile(nmv,[10,50,90]).astype(int), "n", len(nmv))
for key,(a,b) in sorted(cls.items(), key=lambda x:-sum(x[1]))[:6]:
    print(f"  n {a+b:5d} death before 31000 {100*b/(a+b):5.2f}%  {show(list(key))}")
for e in ex: print("entry", e[0], "| death", e[1], "| moves", e[2])
