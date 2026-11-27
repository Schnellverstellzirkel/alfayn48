# mkchild.py BOARDS OUT (tech A, 2026-11-25): every spawn child (2 and 4 in each empty cell) of every legal afterstate of every probe
# board, as canonical boards to move (min over the 8 turns, cell i at nibble i), unique and sorted, u64 little-endian. With these
# valued, unionloss.py reads every move of our 1,055 probe games (the per-move ledger without outcome noise).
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
S=set(); B=np.fromfile(sys.argv[1],dtype='<u8')
for b in B.tolist():
    for d in 'LRUD':
        z=mv(b,d)
        if z==b: continue
        c=cells(z)
        if max(c)>=15: continue
        for i in range(16):
            if c[i]==0:
                for e in (1,2): S.add(min(syms(z|(e<<(4*i)))))
a=np.array(sorted(S),dtype='<u8'); a.tofile(sys.argv[2]); print(len(B),"probe boards,",len(a),"unique canonical spawn children")
