# near-death pool: our rung-4 games that died with tile sum in 16384-28672 (16384 on the board). Boards (player to move)
# K moves before the last board, K in 10 30 100 300 1000, plus a control: boards of games that passed 28672, at the same
# tile sums as the K = 100 boards. Each board repeated R times (different spawns through the game seed).
import numpy as np, glob, sys
R=int(sys.argv[1]); out=sys.argv[2]
files=sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'))
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); KS=[10,30,100,300]
rows=[]; ctrl_src=[]
for f in files:
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]
        if len(g)<6: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64)
        if c.max()<14: continue
        s=np.where(c>0,1<<c,0).sum(1); pairs=s[0]==s[1]; Braw=g[0::2] if pairs else g; B=c[0::2] if pairs else c
        sB=np.where(B>0,1<<B,0).sum(1)
        if c.max()>=15 or s.max()>=31744:
            if s.max()>=31744: ctrl_src.append((Braw,sB))
            continue
        if s.max()<30720: continue
        for k in KS:
            t=len(B)-1-k
            if t>=0 and sB[t]>=29696: rows.append((k,int(sB[t]),int(Braw[t])))
rng=np.random.default_rng(5); ctrl=[]
for k,sm,_ in [r for r in rows if r[0]==100]:
    Braw,sB=ctrl_src[rng.integers(len(ctrl_src))]; t=int(np.searchsorted(sB,sm)); t=min(t,len(sB)-1); ctrl.append((-1,int(sB[t]),int(Braw[t])))
rows+=ctrl
P=[]; I=[]
for k,sm,b in rows:
    for r in range(R): P.append(b); I.append((k,sm))
np.array(P,dtype='<u8').tofile(out); np.savetxt(out+'.idx',np.array(I),fmt='%d')
print(len(rows),'boards,',len(P),'games;', {k:sum(1 for r in rows if r[0]==k) for k in KS+[-1]})
