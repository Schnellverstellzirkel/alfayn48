# mkchild_after.py OUT HEX... or -f FILE COLS (tech A): canonical spawn children (boards to move) of the given afterstates, unique, sorted, u64 LE.
import sys, numpy as np
exec(open('/mnt/steamlibrary/g2048math/techA/loss/lfmake.py').read().split("K=int(sys.argv[2])")[0].split("import sys, struct")[1])
def syms(x):
    c=cells(x); g=[c[4*i:4*i+4] for i in range(4)]; out=[]
    for t in range(8):
        h=g
        if t&1: h=[row_[::-1] for row_ in h]
        if t&2: h=h[::-1]
        if t&4: h=[list(q) for q in zip(*h)]
        out.append(pack([v for row_ in h for v in row_]))
    return out
A=[]
for spec in sys.argv[2:]:
    f,cols,flt=spec.split(':') if spec.count(':')==2 else (spec.split(':')+[''])[:3]
    for l in open(f):
        x=l.split()
        if flt and x[0]!=flt: continue
        A+= [int(x[int(c)],16) for c in cols.split(',')]
S=set()
for z in A:
    c=cells(z)
    if max(c)>=15: continue
    for i in range(16):
        if c[i]==0:
            for e in (1,2): S.add(min(syms(z|(e<<(4*i)))))
a=np.array(sorted(S),dtype='<u8'); a.tofile(sys.argv[1]); print(len(A),"afterstates,",len(a),"canonical boards to move")
