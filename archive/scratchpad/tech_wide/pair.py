import numpy as np, sys
D='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_wide/'
def adjpair(c,v):
    for i in range(16):
        if c[i]!=v: continue
        r,k=divmod(i,4)
        for j in ((i+1) if k<3 else -1, (i+4) if r<3 else -1):
            if j>=0 and c[j]==v: return True
    return False
for name in ('tb','tp'):
    d=np.fromfile(D+name+'.tr','<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
    won=lost=lp=0; where=[]
    for a,e in zip(st,z):
        bs=d[a:e:2]; c=((bs[:,None]>>sh)&np.uint64(15)).astype(np.int64)
        if c.max()>=15: won+=1; continue
        lost+=1
        # a 128 pair next to each other while 14..8 are all on the board (the frame goal reached)
        hit=None
        for t in range(len(bs)):
            row=c[t]; s=set(row.tolist())
            if all(x in s for x in (14,13,12,11,10,9,8)) and adjpair(row,7): hit=t; break
        if hit is not None: lp+=1; where.append(len(bs)-hit)
    print(f"{name}: won {won}, lost {lost}; lost games that reached the frame goal (adjacent 128 pair with 14..8 in place): {lp} ({100*lp/max(lost,1):.0f}%), moves from the goal to the death median {int(np.median(where)) if where else '-'}")
