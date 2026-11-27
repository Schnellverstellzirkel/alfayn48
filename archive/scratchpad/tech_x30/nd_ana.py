import numpy as np, sys
X=sys.argv[1]; I=np.loadtxt(X+'/nd.bin.idx',dtype=int); L=[l.split() for l in open(X+'/nd.out')]
w=np.array([int(l[0]) for l in L]); n=min(len(w),len(I)); I=I[:n]; w=w[:n]; R=6
for k in (1000,300,100,30,10,-1):
    m=I[:,0]==k
    if m.sum()==0: continue
    p=w[m].mean(); bw=w[m].reshape(-1,R).mean(1)
    print(f"K {'control' if k<0 else k:>7}: {m.sum():5d} games, survive {100*p:.1f}% +- {100*bw.std()/np.sqrt(len(bw)):.1f} | boards never surviving {100*(bw==0).mean():.0f}% always {100*(bw==1).mean():.0f}%")
