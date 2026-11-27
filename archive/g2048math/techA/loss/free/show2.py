# show2.py SET N [CLS]: leave-type boards of a set from the r2 pickle, largest free gain first
import sys, pickle, numpy as np
s=sys.argv[1]; N=int(sys.argv[2]); want=sys.argv[3] if len(sys.argv)>3 else None
R=pickle.load(open(f'r2_{s}.pkl','rb')); M=[l.split() for l in open(f'm_{s}.txt')]
L=[r for r in R if r[3]>=0 and r[6] and r[2]-r[3]>=0.01 and (want is None or r[7]==want)]
L.sort(key=lambda r:-(r[2]-r[5])); D='LRUD'
for r in L[:N]:
    won,emp,best,bk,bl,qp,kp,cls,mvd,li,p,dl,sm=r; m=M[li]; b=int(m[4],16); c=[(b>>(4*i))&15 for i in range(16)]
    print(f"game {m[0]} won {won} left {m[2]} sum {sm} played {D[p]} {qp:.3f} | free-best {D[dl]} {best:.3f} moves {mvd} | best keeping {bk:.3f}")
    for rr in range(4): print('   '+' '.join(f"{(1<<c[4*rr+k]) if c[4*rr+k] else '.':>6}" for k in range(4)))
