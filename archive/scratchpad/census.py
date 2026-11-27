# census.py TRACE G K [BASETRACE]: labelled arrangements (chain tiles of 2^G and more, up to the 8 turns) on the boards of a trace
import numpy as np, sys
def load(f): return np.fromfile(f,dtype=np.uint64)
def arrs(b,G,K):
    nib=np.stack([(b>>np.uint64(4*i))&np.uint64(15) for i in range(16)],axis=1).astype(np.int64)
    big=nib>=G; ok=(big.sum(1)==K)&(b!=0)
    for v in range(G,16): ok&=((nib==v).sum(1)<=1)
    a=np.where(big,nib,0)[ok]
    # the 8 turns
    idx=np.arange(16).reshape(4,4); best=None
    for s in range(8):
        m=idx.T if s&4 else idx
        if s&1: m=m[:,::-1]
        if s&2: m=m[::-1,:]
        # o[(r2,c2)] = a[(r,c)]: build the source index for every destination cell
        src=np.zeros(16,dtype=int)
        for r in range(4):
            for c in range(4):
                r2,c2=(c,r) if s&4 else (r,c)
                if s&1: c2=3-c2
                if s&2: r2=3-r2
                src[4*r2+c2]=4*r+c
        t=a[:,src]; key=np.zeros(len(t),dtype=np.uint64)
        for i in range(16): key|=t[:,i].astype(np.uint64)<<np.uint64(4*i)
        best=key if best is None else np.minimum(best,key)
    return best,ok
def fmt(x):
    x=int(x); c=[(x>>(4*i))&15 for i in range(16)]
    return ' / '.join(' '.join('%2s'%('.' if v==0 else v) for v in c[4*r:4*r+4]) for r in range(4))
b=load(sys.argv[1]); G=int(sys.argv[2]); K=int(sys.argv[3])
a,ok=arrs(b,G,K); u,cnt=np.unique(a,return_counts=True); o=np.argsort(-cnt)
print(f"{len(a)} boards with {K} distinct tiles of 2^{G} and more, {len(u)} arrangements; seen 3 times or more: {(cnt>=3).sum()}, 10 or more: {(cnt>=10).sum()}")
base=set()
if len(sys.argv)>4:
    ab,_=arrs(load(sys.argv[4]),G,K); ub,cb=np.unique(ab,return_counts=True); base=set(int(x) for x in ub[cb>=3])
    new=[(int(c),int(x)) for x,c in zip(u,cnt) if int(x) not in base and c>=3]
    print(f"arrangements not in the base list (seen 3 times or more there): {len(new)} with {sum(c for c,_ in new)} boards ({100*sum(c for c,_ in new)/len(a):.2f}% of the boards)")
    for c,x in sorted(new,reverse=True)[:int(sys.argv[5]) if len(sys.argv)>5 else 12]: print(f"   {c:7d}  {fmt(x)}")
else:
    for i in o[:12]: print(f"   {cnt[i]:7d}  {fmt(u[i])}")
if len(sys.argv)>6: np.array([int(x) for x,c in zip(u,cnt) if c>=int(sys.argv[7])],dtype=np.uint64).tofile(sys.argv[6])
