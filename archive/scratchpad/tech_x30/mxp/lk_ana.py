import numpy as np, sys
X=sys.argv[1]; M=np.load(X+'/mxp/all.txt.meta.npy'); P=np.load(X+'/mxp/strat.idx.npy')
L=[]
for j in ('00','01','02'): L+= [l.split() for l in open(f'{X}/mxp/strat_part{j}.lk')]
assert len(L)==len(P), (len(L),len(P))
s=M[P,1].astype(np.int64); played=M[P,4]; won=M[P,2].astype(int)
typ=np.array([int(l[3]) for l in L]); aft=np.array([int(l[1],16) for l in L],dtype=np.uint64); val=np.array([float(l[4]) for l in L])
tab=(typ==1)|(typ==2)
E=[0,8192,16384]+list(range(17408,32769,1024))
print("band | table answers | of them tuple11 | table move = played | mean table prob")
rng=np.random.default_rng(2); sel=[]
for a,b in zip(E[:-1],E[1:]):
    m=(s>=a)&(s<b); t=m&tab
    print(f"{a:5d}-{b:5d} | {100*t.sum()/max(m.sum(),1):5.1f}% | {100*(m&(typ==1)).sum()/max(t.sum(),1):5.1f}% | {100*(aft[t]==played[t]).mean() if t.any() else 0:5.1f}% | {val[t].mean() if t.any() else 0:.3f}")
    i=np.flatnonzero(t); sel+=list(rng.choice(i,min(len(i),500),replace=False))
sel=np.sort(np.array(sel)); np.save(X+'/mxp/tabsel.npy',sel)
open(X+'/mxp/tabsel.txt','w').write(''.join('%016x\n'%M[P[j],3] for j in sel)); print(len(sel),'table boards for the search-only probe')
