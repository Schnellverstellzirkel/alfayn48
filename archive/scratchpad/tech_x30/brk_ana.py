# gambit result: arm A (our move) against arm B (row-breaking Down), paired by board, by stage and empty cells
import numpy as np, sys
X=sys.argv[1]; I=np.loadtxt(X+'/brk.idx',dtype=int); L=[l.split() for l in open(X+'/brkI.out')]
n=len(L)//2; I=I[:n]; w=np.array([int(l[0]) for l in L[:2*n]]); fs=np.array([int(l[-1]) for l in L[:2*n]])
NX={20736:24832,24832:28928,28928:31000,31000:32768}
for S in (31000,28928,24832,20736):
    for lab,m0 in (('all',I[:,0]==S),('4+ empty',(I[:,0]==S)&(I[:,1]>=4)),('0-1 empty',(I[:,0]==S)&(I[:,1]<=1))):
        idx=np.flatnonzero(m0)
        if len(idx)==0: continue
        wa=w[2*idx]; wb=w[2*idx+1]; ra=(wa==1)|(fs[2*idx]>=NX[S]); rb=(wb==1)|(fs[2*idx+1]>=NX[S])
        dw=wb-wa; dr=rb.astype(int)-ra.astype(int); k=len(idx)
        print(f"{S} {lab:9s} {k:5d} boards | win A {100*wa.mean():.1f} B {100*wb.mean():.1f} diff {100*dw.mean():+.2f} +- {100*dw.std()/np.sqrt(k):.2f} | stage end A {100*ra.mean():.1f} B {100*rb.mean():.1f} diff {100*dr.mean():+.2f} +- {100*dr.std()/np.sqrt(k):.2f}")
print(n,'pairs done')
