import numpy as np
rng=np.random.default_rng(1)
# Lemma 15: scalar LMS w += a (t - w), t = w* + noise(sd 1). Stationary variance a/(2-a).
for a in [0.1,0.01,0.001]:
    w=np.zeros(20000); 
    for _ in range(int(12/a)): w+=a*(rng.standard_normal(w.size)-w)
    print("a=%g  var %.6f  formula %.6f"%(a,w.var(),a/(2-a)))
# sparse linear case: 64 active binary features out of many, shared weights, per-weight rate a, total alpha = 64 a
F=4096; K=64; a=0.01/64
w=np.zeros(F); errs=[]
for it in range(400000):
    idx=rng.choice(F,K,replace=False)
    d=rng.standard_normal()-w[idx].sum()   # true V = 0, noise sd 1
    w[idx]+=a*d
    if it>200000 and it%50==0:
        j=rng.choice(F,K,replace=False); errs.append(w[j].sum())
print("sparse: total alpha 0.01, Var(V) %.6f  formula alpha/(2-alpha) %.6f"%(np.var(errs),0.01/(2-0.01)))
# Lemma 16: memory after a rate drop a1 -> a2: var after n hits = v2 + (v1 - v2)(1-a2)^(2n)
a1,a2=0.01,0.001
w=np.zeros(50000)
for _ in range(2000): w+=a1*(rng.standard_normal(w.size)-w)
v1=a1/(2-a1); v2=a2/(2-a2)
for n in [0,100,500,1000,3000]:
    ww=w.copy()
    for _ in range(n): ww+=a2*(rng.standard_normal(ww.size)-ww)
    print("n=%d after drop: var %.6f  formula %.6f"%(n,ww.var(),v2+(v1-v2)*(1-a2)**(2*n)))
# Lemma 18: TC rate |E|/A for iid Gaussian errors ~ n^-1/2
for n in [10,100,1000,10000]:
    x=rng.standard_normal((4000,n))
    print("n=%d  mean |E|/A %.4f   n^-1/2 %.4f"%(n,(np.abs(x.sum(1))/np.abs(x).sum(1)).mean(),n**-0.5))
