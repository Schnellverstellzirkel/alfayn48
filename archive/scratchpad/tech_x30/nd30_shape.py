import numpy as np, sys, collections
sys.path.insert(0,sys.argv[1]); from lib import SY
X=sys.argv[1]; P=np.fromfile(X+'/nd30.bin','<u8')[::6]; I=np.loadtxt(X+'/nd30.bin.idx',dtype=int)[::6]
W=np.array([int(l.split()[0]) for l in open(X+'/nd30.out')]).reshape(-1,6).mean(1)
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); SYA=np.array(SY)
def pat(b):
    c=((np.uint64(b)>>sh)&np.uint64(15)).astype(int); q=max(tuple(int(x) for x in c[p]) for p in SYA)
    o=sorted(range(16),key=lambda i:(-q[i],i))[:6]; g=['.']*16
    for r,i in enumerate(o): g[i]='ABCDEF'[r]
    emp=sum(1 for x in q if x==0)
    return '/'.join(''.join(g[r*4:r*4+4]) for r in range(2))+('' if all(x=='.' for x in g[8:]) else '+low'), q, emp
for k in (300,100,30,10,-1):
    m=np.flatnonzero(I[:,0]==k); C=collections.Counter(); E=[]; S=[]
    for j in m: p,q,e=pat(P[j]); C[p]+=1; E.append(e); S.append(W[j])
    print(f"K {k}: mean sum {I[m,1].mean():.0f} | mean empty {np.mean(E):.2f} | survive {100*np.mean(S):.1f}% |", ', '.join(f"{a} {100*b/len(m):.0f}%" for a,b in C.most_common(5)))
# among K=100 boards: which shapes survive least
m=np.flatnonzero(I[:,0]==100); D=collections.defaultdict(list)
for j in m: D[pat(P[j])[0]].append(W[j])
print("K 100 by shape:", ', '.join(f"{a} n {len(v)} survive {100*np.mean(v):.0f}%" for a,v in sorted(D.items(),key=lambda kv:-len(kv[1]))[:6]))
