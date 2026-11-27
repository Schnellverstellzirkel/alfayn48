# lfread.py DIR SEED: per board, the live player's win rate after every legal move (K paired games each), best minus played +- se
import sys, numpy as np
D,S=sys.argv[1],sys.argv[2]; B=[l.split() for l in open(f"{D}/boards.txt")]
W={m:np.array([l.startswith('1') for l in open(f"{D}/out_{m}_{S}.out")],dtype=float) for m in 'LRUD'}
K=len(W['L'])//len(B); big=[]
for j,g,k,h,pl,legal in B:
    j=int(j); r={m:W[m][j*K:(j+1)*K] for m in legal}; best=max(legal,key=lambda m:r[m].mean())
    line=f"game {g} k {k} {h} | "+' '.join(f"{m}{'*' if m==pl else ''} {r[m].mean():.3f}" for m in legal)
    if pl in r:
        d=r[best]-r[pl]; se=d.std(ddof=1)/np.sqrt(K) if K>1 else 0; line+=f" | best {best} minus played {d.mean():+.3f} +- {se:.3f}"
        if d.mean()>0 and (se==0 or d.mean()/se>2.5): big.append(line)
    print(line)
print(f"lfread: {len(B)} boards, K {K}; boards with best minus played above 2.5 se: {len(big)}")
for l in big: print("  ", l)
