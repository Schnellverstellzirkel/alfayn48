# snake.py TRACE OUT: snake chain at the first board past 32512, 32640, 32704 and 32736, won against lost games (tech A, 2026-11-24).
# Chain length L: over the 8 symmetries, the longest strictly decreasing run of tiles along the boustrophedon path from cell (0,0)
# (row 0 left to right, row 1 right to left, ...). Chain sum: the sum of that run. Rest = tile sum minus chain sum.
import sys, numpy as np
won=[l.startswith('1') for l in open(sys.argv[2])]
TH=[32512,32640,32704,32736]
P=[0,1,2,3,7,6,5,4,8,9,10,11,15,14,13,12]
def syms(c):
    g=[c[4*r:4*r+4] for r in range(4)]; out=[]
    for t in range(8):
        h=g
        if t&1: h=[r[::-1] for r in h]
        if t&2: h=h[::-1]
        if t&4: h=[list(x) for x in zip(*h)]
        out.append([v for r in h for v in r])
    return out
def chain(c):
    best=(0,0)
    for s in syms(c):
        L=0; S=0; prev=99
        for i in P:
            e=s[i]
            if e==0 or e>=prev: break
            L+=1; S+=1<<e; prev=e
        best=max(best,(L,S))
    return best
sh=np.arange(0,64,4,dtype=np.uint64); R={True:{T:[] for T in TH},False:{T:[] for T in TH}}
def game(g,w):
    if len(w)==0: return
    bs=w[0::2]; c=((bs[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
    if s[-1]<31744 and not won[g]: return
    for T in TH:
        i=np.flatnonzero(s>=T)
        if len(i)==0: continue
        cc=list(c[i[0]]); L,S=chain(cc); R[won[g]][T].append((L,S,int(s[i[0]])-S, int((c[i[0]]>0).sum())))
f=open(sys.argv[1],'rb'); rest=np.zeros(0,dtype=np.uint64); g=0
while True:
    ch=np.fromfile(f,dtype=np.uint64,count=1<<22)
    if len(ch)==0: break
    a=np.concatenate([rest,ch]); z=np.flatnonzero(a==0); st=0
    for e in z: game(g,a[st:e]); g+=1; st=e+1
    rest=a[st:].copy()
for T in TH:
    for k,lab in ((True,'won '),(False,'lost')):
        a=np.array(R[k][T]); 
        if len(a)==0: continue
        L=a[:,0]; rs=a[:,2]
        print(f"first sum>={T} {lab}: n {len(a)} chain length mean {L.mean():.2f} sd {L.std():.2f}; rest (sum off the chain) median {np.median(rs):.0f} mean {rs.mean():.1f}; share chain>=8 {(L>=8).mean():.3f} >=10 {(L>=10).mean():.3f}; share rest<=64 {(rs<=64).mean():.3f}")
    # loss rate by chain length band
    for lo,hi in ((0,6),(6,8),(8,10),(10,17)):
        nw=sum(1 for x in R[True][T] if lo<=x[0]<hi); nl=sum(1 for x in R[False][T] if lo<=x[0]<hi)
        print(f"   chain {lo}-{hi-1}: won {nw} lost {nl} loss rate {nl/max(nw+nl,1):.3f}")
