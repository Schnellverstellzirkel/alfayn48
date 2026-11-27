# oracle pool: 20,000 boards to move from our rung-4 games with tile sum >= 28672 and a 16384 on the board, sampled
# uniformly over all such boards of the 13 trace files; with our afterstate and (tile sum, our game won, file, game, move)
import numpy as np, glob, sys
X=sys.argv[1]; N=int(sys.argv[2]); sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
B_=[];A_=[];I_=[]
for fi,f in enumerate(sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'))):
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for gi,(a0,e0) in enumerate(zip(st,z)):
        g=d[a0:e0]
        if len(g)<6: continue
        B=g[0::2]; A=g[1::2]; n=min(len(B),len(A)); B=B[:n]; A=A[:n]
        c=((B[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
        k=np.flatnonzero((s>=28672)&(c.max(1)==14))
        if len(k)==0: continue
        won=int((((g[-1]>>sh)&np.uint64(15)).max())>=15)
        B_.append(B[k]); A_.append(A[k]); I_.append(np.stack([s[k],np.full(len(k),won),np.full(len(k),fi),np.full(len(k),gi),k],1))
B=np.concatenate(B_); A=np.concatenate(A_); I=np.concatenate(I_)
rng=np.random.default_rng(17); sel=np.sort(rng.choice(len(B),N,replace=False)); rng.shuffle(sel)
B[sel].astype('<u8').tofile(X+'/or.bin'); A[sel].astype('<u8').tofile(X+'/ora.bin'); np.savetxt(X+'/or.idx',I[sel],fmt='%d')
print(len(B),'late boards;',N,'drawn; our win among them',I[sel,1].mean())
