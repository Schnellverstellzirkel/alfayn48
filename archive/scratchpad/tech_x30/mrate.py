# per band from 16384: merges per move (tiles before - tiles after the move), small-tile merges (merges that make a tile
# of 128 or less), empty cells after the move, and the share of moves with no merge. Ours against d8.
import numpy as np, glob, sys
which=sys.argv[1]; lim=int(sys.argv[2])
files={'ours':sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'))[:lim],'d8':[f for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin'))]}[which]
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); E=[16384,20480,24576,28672,30720,31744,32768]
A=np.zeros((len(E)-1,5))
for f in files:
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0)
    if len(z)==0: continue
    st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]
        if len(g)<4: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
        if s[0]!=s[1]: continue
        n=len(g)//2*2; B=c[0:n:2]; F=c[1:n:2]; sB=s[0:n:2]
        mg=(B>0).sum(1)-(F>0).sum(1)
        # small merges: count of tiles <=7 before minus after, plus new tiles <=7 made... use the small-tile count drop
        sm=((B>0)&(B<=6)).sum(1)-((F>0)&(F<=6)).sum(1)
        emp=(F==0).sum(1)
        for i in range(len(E)-1):
            m=(sB>=E[i])&(sB<E[i+1])&(B.max(1)>=14)
            if m.any(): A[i]+=[m.sum(),mg[m].sum(),sm[m].sum(),emp[m].sum(),(mg[m]==0).sum()]
for i in range(len(E)-1):
    v=A[i]; print(f"{which} {E[i]}-{E[i+1]}: moves {int(v[0])} | merges per move {v[1]/v[0]:.3f} | drop of tiles of 64 or less per move {v[2]/v[0]:.3f} | empty after the move {v[3]/v[0]:.2f} | moves with no merge {100*v[4]/v[0]:.1f}%")
