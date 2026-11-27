"""blkrate.py TRACE...: share of boards to move with tile sum 28672 to 30719 whose 4 largest tiles fill a 2x2 corner block
(the multiset of the corner block equals the 4 largest exponents of the board), and the same over all boards at 28672 and up."""
import sys, numpy as np
CORN=[(0,1,4,5),(2,3,6,7),(8,9,12,13),(10,11,14,15)]
for f in sys.argv[1:]:
    w=np.fromfile(f,dtype=np.uint64)
    # boards to move: even positions inside each game
    z=np.flatnonzero(w==0); st=np.concatenate([[0],z[:-1]+1]); idx=[]
    for s,e in zip(st,z): idx.append(np.arange(s,e,2))
    b=w[np.concatenate(idx)]
    e=np.stack([((b>>np.uint64(4*i))&np.uint64(15)).astype(np.int64) for i in range(16)],1)
    tsum=np.where(e>0,1<<e,0).sum(1)
    top=-np.sort(-e,1)[:,:4]
    ok=np.zeros(len(b),bool)
    for c in CORN: ok|=(-np.sort(-e[:,list(c)],1)==top).all(1)
    w1=(tsum>=28672)&(tsum<30720); w2=tsum>=28672
    print(f"{f.split('/')[-1]}: block on {100*ok[w1].mean():.2f}% of {w1.sum()} boards at 28672 to 30719, {100*ok[w2].mean():.2f}% of {w2.sum()} at 28672 and up")
