import numpy as np, collections, sys
M='/mnt/steamlibrary/g2048math/tech_open/'
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
def canon(c, lo):
    g=np.array(c).reshape(4,4); best=None
    for k in range(4):
        for t in (False,True):
            r=np.rot90(g,k); r=r.T if t else r
            key=tuple(int(x) if x>=lo else 0 for x in r.flatten())
            if best is None or key>best: best=key
    return best
for S0,lo in ((28672,9),(30720,8),(32512,8)):
    cls=collections.defaultdict(lambda:[0,0]); emp={0:[],1:[]}; xs={0:[],1:[]}
    for f in ('keepx_base','keep_base'):
        d=np.fromfile(M+f+'.trace','<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
        for a,e in zip(st,z):
            bs=d[a:e:2]; c=((bs[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1); won=int(c.max()>=15)
            k=np.flatnonzero(s>=S0)
            if len(k)==0 or c[k[0]].max()>=15: continue
            row=c[k[0]].tolist(); key=canon(row,lo); cls[key][won]+=1
            emp[won].append(row.count(0)); xs[won].append(sum(1<<x for x in row if 0<x<lo))
    tot=sum(sum(v) for v in cls.values()); w=sum(v[1] for v in cls.values())
    print(f"== first board at {S0}: {tot} games, won {100*w/tot:.1f}%; empty cells won {np.mean(emp[1]):.2f} lost {np.mean(emp[0]):.2f}; small-tile sum won {np.mean(xs[1]):.0f} lost {np.mean(xs[0]):.0f}; {len(cls)} shapes of the tiles >= 2^{lo}")
    for key,(l,wn) in sorted(cls.items(), key=lambda x:-sum(x[1]))[:8]:
        g=np.array(key).reshape(4,4); n=l+wn
        print(f"  n {n:4d} won {100*wn/n:5.1f}%  " + ' / '.join(' '.join(f'{v:2d}' if v else ' .' for v in r) for r in g))
