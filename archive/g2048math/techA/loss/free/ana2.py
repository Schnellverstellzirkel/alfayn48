# ana2.py G K: free-exact play (mfq) against ours. stay = best - best wall-keeping move. Leave-type board: stay >= T and our move keeps
# the walls. Class of the best leaving move by the largest wall it moves: top (2048 and up), mid (256 to 1024), tail (under 256).
import sys, numpy as np
from collections import Counter
G,K=int(sys.argv[1]),int(sys.argv[2]); T=float(sys.argv[3]) if len(sys.argv)>3 else 0.01
exec(open('ana.py').read().split("M=[l.split()")[0].split("G,K=int(sys.argv[1]),int(sys.argv[2])")[1])
M=[l.split() for l in open(f'm_{G}_{K}.txt')]
R=[]; 
for l in open(f'a_{G}_{K}.txt'):
    a=l.split(); li=int(a[0]); m=M[li]; c=cells(int(m[4],16)); x=cells(int(m[5],16))
    q=np.array([float(v) for v in a[1:5]]); kp=np.array([a[5+d]=='1' for d in range(4)])
    pl=[d for d in range(4) if q[d]>=0 and mv(c,d)==x]
    if not pl: continue
    p=pl[0]; leg=q>=0; best=q.max(); bk=q[leg&kp].max() if (leg&kp).any() else -1.0
    bl=-1.0; cls=''; mvd=()
    if (leg&~kp).any():
        dl=int(np.argmax(np.where(leg&~kp,q,-9))); bl=q[dl]; af=mv(c,dl)
        mvd=tuple(sorted(c[i] for i in range(16) if c[i]>=G and af[i]!=c[i])); mx=max(mvd) if mvd else 0
        cls='top' if mx>=11 else ('mid' if mx>=8 else 'tail')
    R.append((int(m[1]),c.count(0),best,bk,bl,q[p],bool(kp[p]),cls,mvd,li,p,dl if bl>=0 else -1,int(m[3])))
n=len(R); won=np.array([r[0] for r in R]); best=np.array([r[2] for r in R]); bk=np.array([r[3] for r in R]); bl=np.array([r[4] for r in R])
qp=np.array([r[5] for r in R]); kpp=np.array([r[6] for r in R]); cls=np.array([r[7] for r in R]); emp=np.array([r[1] for r in R])
stay=np.where(bk>=0,best-bk,np.nan)
print(f"G {G} K {K}: {n} boards; mean free value: ours {qp.mean():.4f}, best {best.mean():.4f}, best wall-keeping {np.nanmean(np.where(bk>=0,bk,np.nan)):.4f}")
print(f"  our move moves a wall on {np.mean(~kpp):.4f}; gap ours to best: mean {np.mean(best-qp):.5f}; ours to best wall-keeping (ours keeps): mean {np.mean(np.where(kpp&(bk>=0),bk-qp,0)):.5f}")
lv=(stay>=T)&kpp
print(f"  leave-type (stay cost >= {T}, ours keeps the walls): {lv.sum()} ({lv.mean():.4f}); their mean gain {np.mean((best-qp)[lv]) if lv.any() else 0:.4f}; won share {won[lv].mean() if lv.any() else 0:.3f} (all {won.mean():.3f})")
for k_ in ('top','mid','tail'):
    s=lv&(cls==k_); print(f"    largest wall moved {k_}: {s.sum()} boards, mean gain {np.mean((best-qp)[s]) if s.any() else 0:.4f}")
print("  leave-type by empty cells:", {e:int((lv&(emp==e)).sum()) for e in range(0,17-K) if (lv&(emp==e)).sum()})
print("  walls moved:", Counter(R[i][8] for i in np.flatnonzero(lv)).most_common(8))
import pickle; pickle.dump(R,open(f'r2_{G}_{K}.pkl','wb'))
