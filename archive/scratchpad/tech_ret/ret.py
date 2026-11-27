import numpy as np, sys
d=np.fromfile(sys.argv[1],'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
C=(0,3,12,15); rows=[]
for a,e in zip(st,z):
    bs=d[a:e:2]  # pre-move boards
    sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
    cells=((bs[:,None]>>sh)&np.uint64(15)).astype(np.int64)
    mx=cells.max(1); s=np.where(cells>0,1<<cells,0).sum(1)
    inc=np.zeros(len(bs),bool)
    for c in C: inc|=cells[:,c]==mx
    won=mx.max()>=15
    # first leave and return of the 16384 (mx==14)
    m14=mx==14; idx=np.flatnonzero(m14)
    off=idx[~inc[idx]]
    if len(off)==0: rows.append((won,0,-1,-1,s[-1])); continue
    lv=off[0]; back=idx[(idx>lv)&inc[idx]]
    # return = first in-corner after leaving such that it stays in corner for 200 boards or to the end of the stage
    ret=-1
    for r in back:
        w=inc[r:min(r+200,idx[-1]+1)]
        if w.all(): ret=r; break
    rows.append((won,1,s[lv],s[ret] if ret>=0 else -1,s[-1]))
R=np.array(rows); won=R[:,0]==1
print(f"games {len(R)}, won {won.mean()*100:.1f}%, left the corner {R[:,1].mean()*100:.1f}%")
ret=R[:,3]
for lo,hi in [(-1,0),(16384,18432),(18432,19456),(19456,20480),(20480,21504),(21504,24576),(24576,99999)]:
    m=(ret>=lo)&(ret<hi) if lo>=0 else ret<0
    if m.sum(): print(f"  return sum {lo if lo>=0 else 'never'}-{hi}: n {m.sum()}, won {won[m].mean()*100:.1f}%, death sum median {int(np.median(R[m&~won,4])) if (m&~won).any() else '-'}")
print("lost games: death sum minus return sum, quantiles", np.percentile((R[~won,4]-R[~won,3])[R[~won,3]>0],[10,50,90]).astype(int))
