import numpy as np, sys
X=sys.argv[1]; sys.path.insert(0,X); from lib import SY, mv
P=np.fromfile(X+'/rp.bin','<u8'); I=np.loadtxt(X+'/rp.idx',dtype=int); band=int(sys.argv[2]); nmax=int(sys.argv[3])
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); SYA=np.array(SY); D='LRUD'
def dec(b): return [int(x) for x in ((np.uint64(b)>>sh)&np.uint64(15))]
n=0
for l in open(X+'/rp.out'):
    l=l.split(); k=int(l[0])
    if I[k,0]!=band or l[1]==l[2]: continue
    sc=[int(x) for x in l[8:12]]; so=sc[D.index(l[1])]; st=sc[D.index(l[2])]
    if st-so<=max(8,abs(st)*0.005): continue
    b=dec(P[k]); q,p=max((tuple(b[pp] for pp in perm),perm) for perm in SYA); q=list(q)
    def cd(d):
        a=mv(b,d); ca=[a[pp] for pp in p]
        return [x for x in D if mv(q,x)==ca][0]
    print(f"board {k}: ours {cd(l[1])} theirs {cd(l[2])} depth {l[4]} scores ours {so} theirs {st}")
    for r in range(4): print('   ',' '.join(f"{(1<<x) if x else 0:5d}" for x in q[r*4:r*4+4]))
    n+=1
    if n>=nmax: break
