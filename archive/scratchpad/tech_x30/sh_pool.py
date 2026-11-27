# row-1 shift test at the 30720 arrival. Boards to move at the first board of tile sum >= 30720 (16384 on the board)
# whose canonical big-tile shape is ABCD/..FE (row 0 the full chain, row 1 the snake leftover under D).
# A = the afterstate our player chose (from the trace), B = Left in the canonical frame (row 1 moves under the 16384),
# C = Left, a random spawn, Left again (if legal; else the first Left only). Each board twice.
import numpy as np, glob, sys, collections
sys.path.insert(0, sys.argv[1]); from lib import SY, mv
X=sys.argv[1]; R=2; rng=np.random.default_rng(30728)
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); SYA=np.array(SY)
def pack(q): return int(sum(int(x)<<(4*i) for i,x in enumerate(q)))
def pat(q):
    o=sorted(range(16),key=lambda i:(-q[i],i))[:6]; g=['.']*16
    for r,i in enumerate(o): g[i]='ABCDEF'[r]
    return '/'.join(''.join(g[r*4:r*4+4]) for r in range(2))
def spawn(q):
    e=[i for i in range(16) if q[i]==0]; q=list(q); q[e[rng.integers(len(e))]]=1 if rng.random()<0.9 else 2; return q
A=[]; B=[]; C=[]; same=0; n=0; outc=collections.Counter(); first=collections.Counter()
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')):
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]
        if len(g)<6: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
        if s[0]!=s[1]: continue
        Bd=c[0::2]; Af=c[1::2]; sB=np.where(Bd>0,1<<Bd,0).sum(1)
        k=np.flatnonzero(sB>=30720)
        if len(k)==0 or k[0]>=len(Af): continue
        t=k[0]; b=Bd[t]
        if b.max()!=14: continue
        cand=[(tuple(int(x) for x in b[p]),p) for p in SYA]; q,p=max(cand)
        if q[0]!=14 or pat(q)!='ABCD/..FE': continue
        qa=[int(x) for x in Af[t][p]]; qb=mv(list(q),'L')
        if qb==list(q): continue
        if qa==qb: same+=1; continue
        qs=spawn(qb); qc=mv(qs,'L'); qc=qc if qc!=qs else qb
        n+=1; first['L' if qa==qb else [dd for dd in 'RUD' if mv(list(q),dd)==qa][:1] and [dd for dd in 'RUD' if mv(list(q),dd)==qa][0] or '?']+=1
        outc['won' if c.max()>=15 else ('died before 31744' if s.max()<31744 else 'died later')]+=1
        for r in range(R): A.append(pack(qa)); B.append(pack(qb)); C.append(pack(qc))
for nm,v in (('A',A),('B',B),('C',C)): np.array(v,dtype='<u8').tofile(f'{X}/sh{nm}.bin')
print(n,'boards,',len(A),'games per arm; skipped where the player already played Left:',same,'; first moves',dict(first),'; original outcome',dict(outc))
