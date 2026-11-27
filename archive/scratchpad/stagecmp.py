"""stagecmp.py BASE.tr ARM.tr [START]: per-stage survival of two arms of a paired run (same pool, same seed).
For each stage of f94's layout (tile sum boundaries), the share of games that enter it, and of those, the share that
reach the next boundary (the win for the last). The difference ARM - BASE per stage, with a binomial error, says where
an arm gains or loses. Games are paired, but they diverge, so each stage is compared as two survival rates."""
import sys, numpy as np
B=[16384,24576,28672,30720,31744,32256,32512,32768]
def games(f):
    w=np.fromfile(f,dtype=np.uint64); z=np.flatnonzero(w==0); st=np.concatenate([[0],z[:-1]+1]); out=[]
    for a,e in zip(st,z):
        b=int(w[e-1]); ex=[(b>>(4*i))&15 for i in range(16)]
        s=sum(1<<x for x in ex if x); won=max(ex)>=15
        out.append(32768 if won else min(s,32767))  # fix 03:10: a lost game with sum >= 32768 is not a win
    return np.array(out)
lo=int(sys.argv[3]) if len(sys.argv)>3 else 0
g0=games(sys.argv[1]); g1=games(sys.argv[2]); print(f"{len(g0)} and {len(g1)} games; win {np.mean(g0>=32768)*100:.2f}% and {np.mean(g1>=32768)*100:.2f}%")
for k in range(len(B)-1):
    a,b=B[k],B[k+1]
    if b<=lo: continue
    r=[]
    for g in (g0,g1):
        n=(g>=a).sum(); s=(g>=b).sum(); p=s/max(n,1); r.append((n,p,np.sqrt(p*(1-p)/max(n,1))))
    d=r[1][1]-r[0][1]; e=np.hypot(r[0][2],r[1][2])
    print(f"stage {a:5}-{b:5}: base {r[0][0]:5} in, {100*r[0][1]:6.2f}% through | arm {r[1][0]:5} in, {100*r[1][1]:6.2f}% | arm - base {100*d:+6.2f} +- {100*e:5.2f}")
