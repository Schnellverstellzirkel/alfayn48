# techniques agent A 2026-11-23: the 64 build at the 30720 crossing as a 2x4 sub-game.
# At the crossing rows 0 and 1 hold 14 13 12 10 / 6 7 8 9 (canonical frame). Rows 2 and 3 hold the rest, about 64 points.
# The 1024 comes when a 64 reaches (2,0) and merges up: then row 1 collapses into the 1024 at (0,3).
# Per game: the region (rows 2 and 3) before each move, the move, until row 1 changes or the game ends.
import numpy as np, glob, pickle, sys
sys.path.insert(0, sys.argv[2]); from lib import SY, mv
P=[int(x) for x in sys.argv[3].split(',')]; TH=int(sys.argv[4]); TOP=P[0]
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
out=[]
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')):
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a,e in zip(st,z):
        g=d[a:e]
        if len(g)<6: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
        if s[0]!=s[1] or s[0]>64: continue
        B=c[0::2]; A=c[1::2]; sB=s[0::2]
        k=np.flatnonzero(sB>=TH)
        if len(k)==0 or B[k[0]].max()>=TOP+1: continue
        i0=int(k[0]); won=bool(c.max()>=15); smax=int(s.max())
        b0=B[i0]; sym=None
        for p in SY:
            q=b0[p]
            if q[0]==b0.max() and q[1]==TOP-1: sym=p; break
        if sym is None or b0[sym][:8].tolist()!=P: continue
        j0=i0
        while j0>0 and B[j0-1][sym][:8].tolist()==P: j0-=1
        steps=[]; ended='dead'
        for j in range(j0,len(A)):
            b=B[j][sym].tolist()
            if b[:8]!=P: ended='changed'; break
            af=A[j][sym].tolist(); dd=[x for x in 'LRUD' if mv(b,x)==af]; dd=dd[0] if dd else '?'
            steps.append((tuple(b[8:]),dd))
        else:
            if len(B)>len(A): ended='dead'
        out.append(dict(i0=i0-j0,won=won,smax=smax,steps=steps,ended=ended,last=B[min(j,len(B)-1)][sym].tolist()))
pickle.dump(out,open(sys.argv[1],'wb'))
import collections; print(len(out), collections.Counter(o['ended'] for o in out))
