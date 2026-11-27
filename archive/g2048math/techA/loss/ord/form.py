# form.py NAME PATTERN|TRACE [OUT] (tech A, 2026-11-25; coordinator: which formations does the record's player use from 31744 on).
# For each game reaching 31744 (1024..16384 all present, no 32768): at the arrival board, the symmetry that puts the 16384 on cell 0
# and the 8192 on cell 1 (else cell 4, transposed to 1; else "8192 not beside"), and the cells of the 4096, 2048 and 1024 there.
# Then Lean's 9.93 order at the first board with small sum >= 1024. Prints the formations with their share, won share and ordered share.
import sys, glob, collections, numpy as np
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/collapse.py').read().split("for name, pat in")[0])
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/loss/tup'); from orient import MAPS, apply
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
def cellsof(b): return [(b>>(4*i))&15 for i in range(16)]
def key(b):
    for mp in MAPS:
        x=apply(mp,b); c=cellsof(x)
        if c[0]==14 and c[1]==13: break
    else:
        return 'top or 8192 not in a corner pair'
    pos=lambda e: ','.join(str(i) for i in range(16) if c[i]==e)
    return f"4096@{pos(12)} 2048@{pos(11)} 1024@{pos(10)}"
name=sys.argv[1]; files=sorted(glob.glob(sys.argv[2]))
F=collections.defaultdict(lambda:[0,0,0]); ng=0
for f in files:
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]
        if len(g)<6: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int8); s=np.where(c>0,1<<c.astype(np.int64),0).sum(1)
        alt=s[0]==s[1]; G=g[0::2] if alt else g; B=c[0::2] if alt else c
        ok=np.all([(B==k).any(1) for k in range(10,15)],axis=0)&(B.max(1)<15); i0=np.flatnonzero(ok)
        if len(i0)==0: continue
        ng+=1; won=bool(B.max()>=15); S=B[i0[0]:]
        small=np.where((S>0)&(S<10),1<<np.clip(S,0,9).astype(np.int64),0).sum(1); k=np.flatnonzero(small>=1024)
        ordd = (dist(int(G[i0[0]+k[0]]))<=16) if len(k) else None
        q=F[key(int(G[i0[0]]))]; q[0]+=1; q[1]+=won; q[2]+=bool(ordd)
print(f"{name}: {ng} games reach 31744")
for kk,(n,w,o) in sorted(F.items(),key=lambda t:-t[1][0])[:15]: print(f"  {kk:40s} {n/ng:6.3f} of games, won {w/n:.3f}, ordered at 1024 {o/n:.3f} ({n})")
