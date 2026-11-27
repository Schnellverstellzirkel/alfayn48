# deaths.py TRACE OUT SUMS N: death boards of lost games whose death sum is in SUMS (comma list), the first N, with the board 8 moves earlier
import sys, numpy as np
won=[l.startswith('1') for l in open(sys.argv[2])]; S=set(int(x) for x in sys.argv[3].split(',')); N=int(sys.argv[4])
sh=np.arange(0,64,4,dtype=np.uint64)
def fmt(c): return ' / '.join(' '.join(f"{(1<<e) if e else '.':>4}" for e in c[4*r:4*r+4]) for r in range(4))
f=open(sys.argv[1],'rb'); rest=np.zeros(0,dtype=np.uint64); g=0; shown=0
while shown<N:
    ch=np.fromfile(f,dtype=np.uint64,count=1<<22)
    if len(ch)==0: break
    a=np.concatenate([rest,ch]); z=np.flatnonzero(a==0); st=0
    for e in z:
        w=a[st:e]; st=e+1
        if len(w) and not won[g]:
            b=int(w[-1]) if len(w)%2 else int(w[-2]); c=[(b>>(4*i))&15 for i in range(16)]; s=sum(1<<x for x in c if x)
            if s in S and shown<N:
                bs=w[0::2]; b8=int(bs[-9]) if len(bs)>9 else 0; c8=[(b8>>(4*i))&15 for i in range(16)]
                print(f"game {g} sum {s} moves {len(bs)}\n   death  {fmt(c)}\n   k=8    {fmt(c8)}"); shown+=1
        g+=1
    rest=a[st:].copy()
