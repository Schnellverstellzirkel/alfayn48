# ana3.py G K: model A (corner pair fixed, the record's 4442f form) against model B (wall row fixed, our plan) on our 28672 to 31743 boards.
# Per board: V_A, V_B, the A value of our move, A's best move and whether it keeps the row tiles (cells 0 to 3) in place.
import sys, numpy as np, pickle
from collections import Counter
G,K=int(sys.argv[1]),int(sys.argv[2]); T=0.01
exec(open('ana.py').read().split("M=[l.split()")[0].split("G,K=int(sys.argv[1]),int(sys.argv[2])")[1])
M=[l.split() for l in open(f'm2_{G}_{K}.txt')]
def rd(f): return {int(l.split()[0]):l.split() for l in open(f)}
A=rd(f'aA_{G}_{K}.txt'); B=rd(f'aB_{G}_{K}.txt')
R=[]
for li,a in A.items():
    if li not in B: continue
    m=M[li]; c=cells(int(m[4],16)); x=cells(int(m[5],16))
    qa=np.array([float(v) for v in a[1:5]]); qb=np.array([float(v) for v in B[li][1:5]])
    pl=[d for d in range(4) if qa[d]>=0 and mv(c,d)==x]
    if not pl: continue
    p=pl[0]; aft=[mv(c,d) if qa[d]>=0 else None for d in range(4)]
    rowkeep=np.array([aft[d] is not None and all(aft[d][i]==c[i] for i in range(4)) for d in range(4)])
    va=qa.max(); vb=qb.max(); da=int(qa.argmax())
    vk=qa[rowkeep].max() if rowkeep.any() else -1.0
    dl=int(np.argmax(np.where((qa>=0)&~rowkeep,qa,-9))) if ((qa>=0)&~rowkeep).any() else -1
    off=tuple(i for i in (2,3) if dl>=0 and aft[dl][i]!=c[i])
    R.append((int(m[1]),int(m[2]),int(m[3]),c.count(0),va,vb,qa[p],bool(rowkeep[p]),vk,dl,off,li,p,(c[2],c[3])))
won=np.array([r[0] for r in R]); sm=np.array([r[2] for r in R]); va=np.array([r[4] for r in R]); vb=np.array([r[5] for r in R])
qp=np.array([r[6] for r in R]); kp=np.array([r[7] for r in R]); vk=np.array([r[8] for r in R])
print(f"G {G} K {K}: {len(R)} boards in both models; V_A {va.mean():.4f}, V_B {vb.mean():.4f}, A minus B {np.mean(va-vb):+.5f} (share > 0.01: {np.mean(va-vb>0.01):.4f}, > 0.05: {np.mean(va-vb>0.05):.4f})")
print(f"  our move: A value {qp.mean():.4f} (gap to V_A {np.mean(va-qp):.5f}); keeps the row on {kp.mean():.4f}")
for lab,s in (("28672-30719",sm<30720),("30720-31743",sm>=30720),("won games",won==1),("lost games",won==0)):
    if s.sum(): print(f"  {lab}: {s.sum()} boards, A minus B {np.mean((va-vb)[s]):+.5f}, our gap to V_A {np.mean((va-qp)[s]):.5f}")
lv=(vk>=0)&(va-vk>=T)&kp
print(f"  off-row boards (A's best takes a row tile off and beats every row-keeping move by {T}+, our move keeps the row): {lv.sum()} ({lv.mean():.4f}), mean A gain over ours {np.mean((va-qp)[lv]) if lv.any() else 0:.4f}")
print("    row cells moved:", Counter(R[i][10] for i in np.flatnonzero(lv)).most_common(4), " tiles on cells 2,3:", Counter(R[i][13] for i in np.flatnonzero(lv)).most_common(5))
print("    by band 28672-30719 / 30720-31743:", int((lv&(sm<30720)).sum()), int((lv&(sm>=30720)).sum()), "; won share", f"{won[lv].mean() if lv.any() else 0:.3f}")
pickle.dump(R,open(f'r3_{G}_{K}.pkl','wb'))
