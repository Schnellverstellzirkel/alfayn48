# our games: moves with the 16384 out of a corner between its arrival and sum 20480, bucketed; death in 16384-20480,
# in 20480-28672 and win rate. Also where the 16384 sits while out (edge cell next to a corner or the middle).
import numpy as np, glob, collections
files=sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'))
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); CORN=np.array([0,3,12,15])
EDGE1={1,2,4,8,7,11,13,14}
T=collections.defaultdict(lambda:[0,0,0,0]); pos=collections.Counter()
for f in files:
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]
        if len(g)<6: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64)
        if c.max()<14: continue
        s=np.where(c>0,1<<c,0).sum(1); B=c[0::2] if s[0]==s[1] else c; sB=np.where(B>0,1<<B,0).sum(1)
        t0=int(np.flatnonzero(B.max(1)>=14)[0]); e=np.flatnonzero(sB>=20480); t1=int(e[0]) if len(e) else len(B)
        seg=B[t0:t1]; am=seg.argmax(1); out=~np.isin(am,CORN); n_out=int(out.sum())
        for a in am[out]: pos['edge' if int(a) in EDGE1 else 'inner']+=1
        won=c.max()>=15; fin=s.max()
        fr=n_out/max(len(seg),1); k='under 50%' if fr<0.5 else ('50-90%' if fr<0.9 else ('90-99%' if fr<0.99 else '99%+'))
        T[k][0]+=1; T[k][1]+=int((not won) and fin<20480); T[k][2]+=int((not won) and 20480<=fin<28672); T[k][3]+=int(won)
print("16384 position while out of a corner (boards):", dict(pos))
for k in ('under 50%','50-90%','90-99%','99%+'):
    n,a,b,w=T[k]
    if n==0: continue
    print(f"  moves out {k:7s}: {n:5d} games | died 16384-20480 {100*a/n:.2f}% | died 20480-28672 {100*b/max(n-a,1):.2f}% of those reaching 20480 | won {100*w/n:.1f}%")
