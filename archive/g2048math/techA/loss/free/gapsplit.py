# gapsplit.py G K: our gap to model A's best, split by whether A's best leaves the row and by the size of its edge
import sys, pickle, numpy as np
R=pickle.load(open(f'r3_{sys.argv[1]}_{sys.argv[2]}.pkl','rb'))
va=np.array([r[4] for r in R]); qp=np.array([r[6] for r in R]); vk=np.array([r[8] for r in R]); kp=np.array([r[7] for r in R]); won=np.array([r[0] for r in R])
g=va-qp; leave=(vk>=0)&(va-vk>1e-6)&kp
print(f"boards {len(R)}; total gap {g.sum():.2f} ({g.mean():.5f} a board); where A's best leaves the row and ours keeps it: {leave.sum()} boards ({leave.mean():.4f}), gap {g[leave].sum():.2f} = {g[leave].sum()/g.sum():.3f} of the total")
for t in (1e-4,1e-3,1e-2,5e-2):
    s=leave&(va-vk>=t); print(f"  A edge over the best row-keeping move >= {t}: {s.sum()} boards, gap {g[s].sum():.2f}")
print(f"  boards per game in this set: {len(R)/len(set(r[11] for r in R)):.1f} (by line); lost-game share of the leave gap {g[leave&(won==0)].sum()/max(g[leave].sum(),1e-9):.3f}")
