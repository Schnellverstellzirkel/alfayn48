# rungpair.py A1,A2,.. B1,B2,..: luck-adjusted paired difference of reaching each tile sum (and the win)
import sys, numpy as np
def load(fs): return np.concatenate([np.loadtxt(f,ndmin=2) for f in fs.split(',')])
A=load(sys.argv[1]); B=load(sys.argv[2]); n=min(len(A),len(B)); A=A[:n]; B=B[:n]
def adj(Z,D,K=8,lam=1e-2):
    NB=(D.shape[1]-4)//2; L=D[:,4:4+NB]; X=np.stack([L[:,j:j+2].sum(1) for j in range(0,NB,2)],1)
    X=X[:,X.std(0)>0]; X=X/X.std(0); idx=np.arange(len(Z))%K; Y=np.empty(len(Z))
    for k in range(K):
        tr,te=idx!=k,idx==k; M=X[tr]-X[tr].mean(0); b=np.linalg.solve(M.T@M+lam*tr.sum()*np.eye(X.shape[1]),M.T@(Z[tr]-Z[tr].mean())); Y[te]=Z[te]-X[te]@b
    return Y
for s in [int(x) for x in (sys.argv[3].split(',') if len(sys.argv)>3 else '32000,32256,32512,32640'.split(','))]+[0]:
    za=((A[:,0]>0)|(A[:,-1]>=s)).astype(float) if s else A[:,0]; zb=((B[:,0]>0)|(B[:,-1]>=s)).astype(float) if s else B[:,0]
    ya,yb=adj(za,A),adj(zb,B); d=yb-ya
    print(f"  {'reach '+str(s) if s else 'win':12s} A {100*ya.mean():6.2f}%  B {100*yb.mean():6.2f}%  B - A {100*d.mean():+.2f} +- {100*d.std(ddof=1)/np.sqrt(n):.2f}")
