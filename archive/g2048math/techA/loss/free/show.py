# show.py G K N: the leave-type boards (free-best moves a wall, ours keeps them, gap >= 0.01), largest gaps first
import sys, numpy as np
G,K,N=int(sys.argv[1]),int(sys.argv[2]),int(sys.argv[3])
R=np.load(f'rows_{G}_{K}.npy'); M=[l.split() for l in open(f'm_{G}_{K}.txt')]; A={int(l.split()[0]):l.split() for l in open(f'a_{G}_{K}.txt')}
gap=R[:,4]-R[:,5]; lv=(gap>=0.01)&(R[:,6]==0)&(R[:,7]==1); o=np.flatnonzero(lv); o=o[np.argsort(-gap[o])]
D='LRUD'
for j in o[:N]:
    li=int(R[j,8]); m=M[li]; b=int(m[4],16); c=[(b>>(4*i))&15 for i in range(16)]
    q=[float(x) for x in A[li][1:5]]
    print(f"game {m[0]} won {m[1]} left {m[2]} sum {m[3]} played {D[int(R[j,9])]} free-best {D[int(R[j,10])]} q "+' '.join(f'{D[d]}{q[d]:.3f}' for d in range(4)))
    for r in range(4): print('   '+' '.join(f"{(1<<c[4*r+k]) if c[4*r+k] else '.':>6}" for k in range(4)))
