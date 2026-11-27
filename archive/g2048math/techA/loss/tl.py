# tl.py TRACE G STEP: tile count, popcount floor and excess over the last stage of one game
import sys, numpy as np
tr=np.memmap(sys.argv[1],dtype=np.uint64,mode='r'); g=int(sys.argv[2]); step=int(sys.argv[3])
z=np.flatnonzero(np.asarray(tr[:min(len(tr), 40_000_000)])==0)
st=0 if g==0 else z[g-1]+1; w=np.asarray(tr[st:z[g]]); bs=w[0::2]; nb=len(bs)
def cells(x): return [(int(x)>>(4*i))&15 for i in range(16)]
def fmt(c): return ' / '.join(' '.join(f"{(1<<e) if e else '.':>4}" for e in c[4*r:4*r+4]) for r in range(4))
for i in range(nb):
    c=cells(bs[i]); s=sum(1<<e for e in c if e); 
    if s<31744: continue
    k=nb-1-i
    if k%step and k>3: continue
    n=sum(1 for e in c if e); pcn=bin(s).count('1')
    print(f"k {k:4d} sum {s} tiles {n:2d} floor {pcn:2d} excess {n-pcn:2d} | {fmt(c)}")
