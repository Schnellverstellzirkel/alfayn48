# our afterstates at the first move with tile sum >= S (16384 on the board) and our game's outcome (32768 made or not)
import numpy as np, glob, sys
S=int(sys.argv[1]); N=int(sys.argv[2]); out=sys.argv[3]
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); rows=[]
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')):
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]
        if len(g)<6: continue
        B=g[0::2]; A=g[1::2]; n=min(len(B),len(A))
        c=((B[:n,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
        k=np.flatnonzero((s>=S)&(c.max(1)==14))
        if len(k)==0: continue
        won=int((((g[-1]>>sh)&np.uint64(15)).max())>=15)
        rows.append((int(A[k[0]]),won))
rng=np.random.default_rng(3); sel=rng.choice(len(rows),min(N,len(rows)),replace=False)
np.array([rows[i][0] for i in sel],dtype='<u8').tofile(out); np.savetxt(out+'.won',np.array([rows[i][1] for i in sel]),fmt='%d')
print(len(rows),'games reach it; our win from there',np.mean([r[1] for r in rows]),'| sample',np.mean([rows[i][1] for i in sel]))
