# strip.py LABEL FILE... (tech A, 2026-11-24, coordinator: the last strip in won, lost and d8 games). Traces b x b x ... 0 per game
# (a last game without its 0 is taken too); won = a 32768 appears. At the first board past each tile sum from 31744 to 32752:
# small tiles (8 or less), adjacent equal small pairs (merge-ready), adjacent unequal small pairs (the 2-4 checkerboard), empty cells.
import sys, numpy as np
TH=[31744,32256,32512,32640,32704,32736,32752]
sh=np.arange(0,64,4,dtype=np.uint64)
R={True:{T:[] for T in TH},False:{T:[] for T in TH}}
H=[(i,i+1) for r in range(4) for i in range(4*r,4*r+3)]+[(i,i+4) for i in range(12)]
def feat(c):
    sm=[0<e<=3 for e in c]; eq=sum(1 for a,b in H if sm[a] and sm[b] and c[a]==c[b]); ne=sum(1 for a,b in H if sm[a] and sm[b] and c[a]!=c[b])
    return (sum(sm), eq, ne, sum(1 for e in c if e==0))
def game(w):
    if len(w)==0: return
    bs=w[0::2]; c=((bs[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1); W=bool((c>=15).any())
    if s.max()<31744: return
    for T in TH:
        i=np.flatnonzero(s>=T)
        if len(i) and not (c[i[0]]>=15).any(): R[W][T].append(feat(list(c[i[0]])))
for fn in sys.argv[2:]:
    f=open(fn,'rb'); rest=np.zeros(0,dtype=np.uint64)
    while True:
        ch=np.fromfile(f,dtype=np.uint64,count=1<<22)
        if len(ch)==0: break
        a=np.concatenate([rest,ch]); z=np.flatnonzero(a==0); st=0
        for e in z: game(a[st:e]); st=e+1
        rest=a[st:].copy()
    if len(rest): game(rest)
print(sys.argv[1])
for T in TH:
    for W in (True,False):
        a=np.array(R[W][T]); 
        if len(a)==0: continue
        print(f"  first sum>={T} {'won ' if W else 'lost'} n {len(a):5d}: small tiles {a[:,0].mean():.2f}, equal small pairs {a[:,1].mean():.2f} (share 0: {(a[:,1]==0).mean():.3f}), unequal small pairs {a[:,2].mean():.2f}, empty {a[:,3].mean():.2f}")
    a=R[True][T]; b=R[False][T]
    for lab,fn_ in (("no equal small pair",lambda x:x[1]==0),("unequal pairs >=3",lambda x:x[2]>=3)):
        nw=sum(1 for x in a if fn_(x)); nl=sum(1 for x in b if fn_(x)); rw=len(a)-nw; rl=len(b)-nl
        print(f"     {lab}: loss rate {nl/max(nw+nl,1):.3f} (n {nw+nl}) against {rl/max(rw+rl,1):.3f} (n {rw+rl})")
