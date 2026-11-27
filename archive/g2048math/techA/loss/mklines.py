# mklines.py TRACE GAMES KLO KHI: lossfind-format lines (game G k K HEX sum S | M* ...) for the boards KLO..KHI moves before the end
import sys, numpy as np
sys.argv=[sys.argv[0]]+sys.argv[1:]
tr=np.memmap(sys.argv[1],dtype=np.uint64,mode='r'); G=[int(x) for x in sys.argv[2].split(',')]; klo,khi=int(sys.argv[3]),int(sys.argv[4])
z=np.flatnonzero(np.asarray(tr[:int(1.2e8)])==0)
exec(open('/mnt/steamlibrary/g2048math/techA/loss/lfmake.py').read().split("K=int(sys.argv[2])")[0].split("import sys, struct")[1])
for g in G:
    st=0 if g==0 else z[g-1]+1; w=np.asarray(tr[st:z[g]]); bs=[int(v) for v in w[0::2]]; xs=[int(v) for v in w[1::2]]; n=len(bs)
    for k in range(khi,klo-1,-1):
        i=n-1-k
        if i<0 or i>=len(xs): continue
        b=bs[i]; x=xs[i]; pl=[d for d in 'LRUD' if mv(b,d)==x and mv(b,d)!=b]
        s=sum(1<<e for e in cells(b) if e)
        print(f"game {g} k {k} {b:016x} sum {s} | "+' '.join(f"{d}{'*' if pl and d==pl[0] else ''} 0" for d in 'LRUD' if mv(b,d)!=b))
