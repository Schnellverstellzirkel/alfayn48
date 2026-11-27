# ana.py G K: free-exact move (mfq, anonymous walls = tiles >= 2^G, goal = a 2^G) against our played move on our stage boards.
import sys, numpy as np
from collections import Counter
G,K=int(sys.argv[1]),int(sys.argv[2])
LN=[[[4*r+c for c in range(4)] for r in range(4)],[[4*r+c for c in range(3,-1,-1)] for r in range(4)],
    [[4*r+c for r in range(4)] for c in range(4)],[[4*r+c for r in range(3,-1,-1)] for c in range(4)]]
def cells(b): return [(b>>(4*i))&15 for i in range(16)]
def mv(c,d):
    o=[0]*16
    for l in LN[d]:
        out=[]; merged=True
        for i in l:
            e=c[i]
            if e==0: continue
            if not merged and out[-1]==e: out[-1]=e+1; merged=True
            else: out.append(e); merged=False
        for j,i in enumerate(l): o[i]=out[j] if j<len(out) else 0
    return o
M=[l.split() for l in open(f'm_{G}_{K}.txt')]; A=[l.split() for l in open(f'a_{G}_{K}.txt')]
assert len(A)==len(M)
rows=[]; nomatch=0
for a in A:
    li=int(a[0]); m=M[li]; c=cells(int(m[4],16)); x=cells(int(m[5],16))
    q=np.array([float(v) for v in a[1:5]]); kp=[a[5+d]=='1' for d in range(4)]
    pl=[d for d in range(4) if q[d]>=0 and mv(c,d)==x]
    if not pl: nomatch+=1; continue
    p=pl[0]; best=q.max(); bd=int(q.argmax())
    emp=c.count(0)
    # walls moved by the free-best move: exponents of walls whose cell changes
    wb=[i for i in range(16) if c[i]>=G]; after=mv(c,bd)
    moved=sorted(c[i] for i in wb if after[i]!=c[i])
    rows.append((int(m[1]),int(m[2]),int(m[3]),emp,best,q[p],kp[bd],kp[p],tuple(moved),li,p,bd))
n=len(rows); print(f"G {G} K {K}: {n} boards ({nomatch} unmatched)")
gap=np.array([r[4]-r[5] for r in rows]); won=np.array([r[0] for r in rows]); emp=np.array([r[3] for r in rows])
kb=np.array([r[6] for r in rows]); kpp=np.array([r[7] for r in rows]); val=np.array([r[5] for r in rows])
print(f"  free value of our move: mean {val.mean():.4f}; best {np.array([r[4] for r in rows]).mean():.4f}; boards with gap > 1e-3 {np.mean(gap>1e-3):.4f}, > 1e-2 {np.mean(gap>1e-2):.4f}, > 0.05 {np.mean(gap>0.05):.4f}; mean gap {gap.mean():.5f}")
lv=(gap>=0.01)&(~kb)&kpp
print(f"  free-best moves a wall, ours keeps them, gap >= 0.01: {lv.sum()} boards ({lv.mean():.4f}); share of the total gap {gap[lv].sum()/max(gap.sum(),1e-9):.3f}")
print(f"  our move moves a wall: {np.mean(~kpp):.4f}; free-best moves a wall: {np.mean(~kb):.4f}")
for lab,s in (("won games",won==1),("lost games",won==0)):
    print(f"  {lab}: {s.sum()} boards, mean gap {gap[s].mean():.5f}, gap>=0.01 {np.mean(gap[s]>=0.01):.4f}, leave-type {np.mean(lv[s]):.4f}")
print("  by empty cells: empties boards meangap share(gap>=.01) share(leave-type)")
for e in range(0,17-K):
    s=emp==e
    if s.sum()<50: continue
    print(f"    {e:2d} {s.sum():7d} {gap[s].mean():.5f} {np.mean(gap[s]>=0.01):.4f} {np.mean(lv[s]):.4f}")
mc=Counter(rows[i][8] for i in np.flatnonzero(lv)); print("  walls moved by the free-best move on leave-type boards:", mc.most_common(10))
np.save(f'rows_{G}_{K}.npy', np.array([(r[0],r[1],r[2],r[3],r[4],r[5],r[6],r[7],r[9],r[10],r[11]) for r in rows],float))
