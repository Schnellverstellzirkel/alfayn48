# prep.py TRACE OUTDIR: our boards from the 31744 arrival on (16384 to 1024 present, no 32768), walls distinct, by (G, K) with
# K = number of tiles >= 2^G. Writes q_G_K.txt (board to move, hex) and m_G_K.txt (game won moves_left tilesum board after).
import sys, numpy as np
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
d=np.fromfile(sys.argv[1],'<u8'); won=[l.startswith('1') for l in open(sys.argv[1].replace('.tr','.out'))]
z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
want={(6,9),(6,8),(5,8),(5,9),(5,10),(6,10)}; F={w:(open(f'{sys.argv[2]}/q_{w[0]}_{w[1]}.txt','w'),open(f'{sys.argv[2]}/m_{w[0]}_{w[1]}.txt','w')) for w in want}
for gi,(a0,e0) in enumerate(zip(st,z)):
    g=d[a0:e0]; G=g[0::2]; X=g[1::2]
    c=((G[:,None]>>sh)&np.uint64(15)).astype(np.int8)
    ok=np.all([(c==k).any(1) for k in range(10,15)],axis=0)&(c.max(1)<15); i0=np.flatnonzero(ok)
    if len(i0)==0: continue
    for k in range(i0[0],len(X)):
        r=c[k]
        if r.max()>=15: break
        if int(X[k])==0: continue
        s=int(sum(1<<int(e) for e in r if e))
        for gg in (5,6):
            w=r[r>=gg]; key=(gg,len(w))
            if key in F and len(set(w.tolist()))==len(w):
                F[key][0].write(f"{int(G[k]):016x}\n"); F[key][1].write(f"{gi} {int(won[gi])} {len(X)-1-k} {s} {int(G[k]):016x} {int(X[k]):016x}\n")
for a,b in F.values(): a.close(); b.close()
