import numpy as np, sys
def auc(v,w):
    o=np.argsort(v,kind='stable'); r=np.empty(len(v)); r[o]=np.arange(1,len(v)+1)
    # average ranks for ties
    vs=v[o]; i=0
    u,inv,cnt=np.unique(v,return_inverse=True,return_counts=True); cs=np.cumsum(cnt); avg=cs-(cnt-1)/2.0; r=avg[inv]
    n1=w.sum(); n0=len(w)-n1
    return (r[w==1].sum()-n1*(n1+1)/2)/(n1*n0) if n1 and n0 else float('nan')
for name in ['f94','x19x']:
    d=np.loadtxt(sys.argv[1]+'/dump_'+name+'.txt'); s=d[:,0].astype(int); v=d[:,1]; w=d[:,3].astype(int)
    # z-score inside each exact tile sum
    z=np.zeros(len(v))
    for t in np.unique(s):
        k=s==t; sd=v[k].std(); z[k]=(v[k]-v[k].mean())/(sd if sd>0 else 1)
    print(name)
    for lo in range(31744,32768,128):
        k=(s>=lo)&(s<lo+128)
        print(f'  {lo} boards {k.sum():7d} win {w[k].mean():.3f} mean value {v[k].mean():10.0f} AUC raw {auc(v[k],w[k]):.3f} fixed sum {auc(z[k],w[k]):.3f}')
    k=s<32768; print(f'  all: AUC fixed sum {auc(z[k],w[k]):.3f}')
