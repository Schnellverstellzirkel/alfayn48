import numpy as np, sys
S=sys.argv[1]; K=8
w=np.array([int(l.split()[0]) for l in open(S+'/'+sys.argv[2])]).reshape(-1,K); n=len(w)
p=w.mean(1); pbar=p.mean()
# between-board variance of the true win probability: var(phat) minus the mean binomial noise
noise=(p*(1-p)).mean()/(K-1); vb=p.var(ddof=1)-noise
# standard error by bootstrap over boards
rng=np.random.default_rng(1); bs=[]
for _ in range(2000):
    i=rng.integers(0,n,n); q=p[i]; bs.append(q.var(ddof=1)-(q*(1-q)).mean()/(K-1))
print(f'{n} boards x {K} games: win {pbar:.4f}, var of phat {p.var(ddof=1):.5f}, binomial noise {noise:.5f}, between-board variance {vb:.5f} +- {np.std(bs):.5f}, sd of the true p {np.sqrt(max(vb,0)):.3f}')
print('histogram of wins out of 8:', np.bincount(w.sum(1),minlength=K+1), ' binomial expectation:', np.round(n*np.array([__import__("math").comb(K,j)*pbar**j*(1-pbar)**(K-j) for j in range(K+1)]),1))
rel=vb/p.var(ddof=1)
for name in sys.argv[3:]:
    d=np.loadtxt(S+'/v1024_'+name+'.txt'); d=np.insert(d,359,np.nan,axis=0); v=d[:n,1]; g=d[:n,2]; k=~np.isnan(v)
    c=np.corrcoef(v[k],p[k])[0,1]; cg=np.corrcoef(g[k],p[k])[0,1]
    # split-half check: phat from games 0-3 against phat from games 4-7
    h=np.corrcoef(w[k,:4].mean(1),w[k,4:].mean(1))[0,1]; print(f'   split-half corr of phat (4 against 4 games) {h:.3f}; value against each half {np.corrcoef(v[k],w[k,:4].mean(1))[0,1]:.3f} {np.corrcoef(v[k],w[k,4:].mean(1))[0,1]:.3f}')
    print(f'{name}: corr(1-ply value, phat) {c:.3f}, corrected for the noise of phat {c/np.sqrt(max(rel,1e-9)):.3f}; corr(gap, phat) {cg:.3f}')
