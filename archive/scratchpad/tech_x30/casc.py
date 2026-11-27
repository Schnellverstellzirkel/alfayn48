# the 29696-30720 cascade: the move that makes the 2048 (the first board to move with 16384, 8192, 4096 and 2048).
# Canonical frame of the board before that move; the merge direction; the shape after; death before 31744 and win.
import numpy as np, glob, sys, collections
sys.path.insert(0, sys.argv[1]); from lib import SY, mv
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); SYA=np.array(SY)
def pat(q,n=6):
    o=sorted(range(16),key=lambda i:(-q[i],i))[:n]; g=['.']*16
    for r,i in enumerate(o): g[i]='ABCDEF'[r]
    return '/'.join(''.join(g[r*4:r*4+4]) for r in range(2))
T=collections.defaultdict(lambda:[0,0,0]); pre=collections.defaultdict(lambda:[0,0,0])
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')):
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]
        if len(g)<6: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
        if s[0]!=s[1]: continue
        Bd=c[0::2]; Af=c[1::2]
        has=lambda b: all((b==v).any() for v in (14,13,12,11))
        k=[t for t in range(min(len(Bd),len(Af))) if has(Af[t]) and not has(Bd[t]) and Bd[t].max()==14]
        if not k: continue
        t=k[0]; b=Bd[t]; q,p=max((tuple(int(x) for x in b[pp]),pp) for pp in SYA)
        qa=[int(x) for x in Af[t][p]]; dirn=[dd for dd in 'LRUD' if mv(list(q),dd)==qa]; dirn=dirn[0] if dirn else '?'
        died=int(c.max()<15 and s.max()<31744); won=int(c.max()>=15)
        after=pat(qa); key=(dirn, 'corner' if qa[0]==14 or max(qa[i] for i in (3,12,15))==14 else '16384 out', after if qa[0]==14 else '-')
        T[key][0]+=1; T[key][1]+=died; T[key][2]+=won
        pk=pat(list(q),5); pre[pk][0]+=1; pre[pk][1]+=died; pre[pk][2]+=won
N=sum(v[0] for v in T.values()); print(N,'games make the 2048 with the 16384 on the board')
print('board before the merge move (top 5):')
for k,v in sorted(pre.items(),key=lambda kv:-kv[1][0])[:6]: print(f"   {k:12s} {100*v[0]/N:5.1f}%  died before 31744 {100*v[1]/v[0]:5.2f}%  won {100*v[2]/v[0]:5.1f}%")
print('merge move, corner, shape after:')
for k,v in sorted(T.items(),key=lambda kv:-kv[1][0])[:10]: print(f"   {str(k):40s} {100*v[0]/N:5.1f}%  died before 31744 {100*v[1]/v[0]:5.2f}%  won {100*v[2]/v[0]:5.1f}%")
