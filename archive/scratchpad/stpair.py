# stpair.py STOP A1,A2,.. [B1,B2,..]: share of the games that arrive at the tile sum STOP, luck-adjusted; with B the paired difference
import sys, numpy as np
STOP=int(sys.argv[1])
def load(fs): return np.concatenate([np.loadtxt(f,ndmin=2) for f in fs.split(',')])
def adj(Z,D,K=8,lam=1e-2):
    NB=(D.shape[1]-4)//2; L=D[:,4:4+NB]; X=L[:,L.std(0)>0]
    if X.shape[1]==0: return Z.copy()
    X=X/X.std(0); idx=np.arange(len(Z))%K; Y=np.empty(len(Z))
    for k in range(K):
        tr,te=idx!=k,idx==k; M=X[tr]-X[tr].mean(0); b=np.linalg.solve(M.T@M+lam*tr.sum()*np.eye(X.shape[1]),M.T@(Z[tr]-Z[tr].mean())); Y[te]=Z[te]-X[te]@b
    return Y
A=load(sys.argv[2]); za=(A[:,-1]>=STOP).astype(float); ya=adj(za,A); n=len(za)
se=lambda v: 100*v.std(ddof=1)/np.sqrt(len(v))
print(f"A: {n} games, die before {STOP}: {100-100*ya.mean():.2f}% +- {se(ya):.2f} luck-adjusted (plain {100-100*za.mean():.2f}% +- {se(za):.2f}, variance ratio {za.var()/ya.var():.1f})")
if len(sys.argv)>3:
    B=load(sys.argv[3]); m=min(len(A),len(B)); zb=(B[:m,-1]>=STOP).astype(float); yb=adj(zb,B[:m]); d=yb-ya[:m]; dz=zb-za[:m]
    print(f"B: die before {STOP}: {100-100*yb.mean():.2f}% +- {se(yb):.2f} | arrivals B - A: {100*d.mean():+.2f} +- {se(d):.2f} luck-adjusted, plain {100*dz.mean():+.2f} +- {se(dz):.2f} ({int((dz>0).sum())} gained, {int((dz<0).sum())} lost)")
