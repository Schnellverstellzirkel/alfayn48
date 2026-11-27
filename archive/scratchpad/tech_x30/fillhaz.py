# fill visits and hazard per visit by tile-sum band (Lean's decomposition): a fill = a board to move with no empty cell
# and at most one adjacent equal pair. Per band: games that enter it, fill visits per entering game, games that die in it,
# deaths per visit. Input: trace files (u64 boards, our encoding; pairs board/afterstate or a board sequence; 0 between games)
import numpy as np, sys, glob
files=[]; 
for g in sys.argv[2:]: files+=sorted(glob.glob(g))
mode=sys.argv[1]   # 'pairs' (board, afterstate, ...) or 'seq' (board, after, board, after, ..., final board)
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
edges=list(range(20480,30721,2048))+[31744,32768]
ent=np.zeros(len(edges)-1); vis=np.zeros(len(edges)-1); die=np.zeros(len(edges)-1); ng=0; won=0
for f in files:
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]
        if len(g)<4: continue
        B=g[0::2]
        c=((B[:,None]>>sh)&np.uint64(15)).astype(np.int64)
        if c.max()<14: continue
        ng+=1; s=np.where(c>0,1<<c,0).sum(1); w=c.max()>=15; won+=w
        full=(c==0).sum(1)==0
        gr=c.reshape(-1,4,4); pr=((gr[:,:,:-1]==gr[:,:,1:])&(gr[:,:,:-1]>0)).sum((1,2))+((gr[:,:-1,:]==gr[:,1:,:])&(gr[:,:-1,:]>0)).sum((1,2))
        fill=full&(pr<=1)
        for j in range(len(edges)-1):
            m=(s>=edges[j])&(s<edges[j+1])
            if m.any():
                ent[j]+=1; vis[j]+=fill[m].sum()
                if not w and s[-1]>=edges[j] and s[-1]<edges[j+1]: die[j]+=1
print(f"{ng} games with a 16384, won {100*won/ng:.1f}%")
for j in range(len(edges)-1):
    print(f"  {edges[j]}-{edges[j+1]}: entered {int(ent[j])}, fill visits per game {vis[j]/max(ent[j],1):.2f}, deaths {int(die[j])} ({100*die[j]/max(ent[j],1):.2f}% of entries), deaths per visit {100*die[j]/max(vis[j],1):.3f}%")
