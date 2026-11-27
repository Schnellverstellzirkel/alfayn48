# tiles.py TRACE OUT: last-stage tile count timeline, won against lost games (tech A failure study, 2026-11-24).
# Streams the trace in chunks (small memory). Excess = tiles minus popcount(sum), the fewest tiles that can hold the sum.
import sys, numpy as np
won=[l.startswith('1') for l in open(sys.argv[2])]
TH=[31744,32000,32256,32384,32512,32640,32704,32736]
sh=np.arange(0,64,4,dtype=np.uint64)
rows={True:[],False:[]}
def pc(x): return bin(int(x)).count('1')
def game(g,w):
    if len(w)==0: return
    bs=w[0::2]; c=((bs[:,None]>>sh)&np.uint64(15)).astype(np.int64)
    s=np.where(c>0,1<<c,0).sum(1); n=(c>0).sum(1)
    if not (s>=31744).any(): return
    lost=not won[g]
    if lost and s[-1]<31744: return
    r=[]
    for T in TH:
        i=np.flatnonzero(s>=T)
        r.append((n[i[0]], n[i[0]]-pc(s[i[0]])) if len(i) else (-1,-99))
    i0=np.flatnonzero(s>=31744)[0]; seg=n[i0:]
    rows[won[g]].append((r,len(seg),(seg>=14).mean(),(seg>=15).mean()))
f=open(sys.argv[1],'rb'); rest=np.zeros(0,dtype=np.uint64); g=0
while True:
    ch=np.fromfile(f,dtype=np.uint64,count=1<<22)
    if len(ch)==0: break
    a=np.concatenate([rest,ch]); z=np.flatnonzero(a==0); st=0
    for e in z: game(g,a[st:e]); g+=1; st=e+1
    rest=a[st:].copy()
print("games",g)
for k,lab in ((True,'won'),(False,'lost last')):
    R=rows[k]; print(lab,'games',len(R))
    for j,T in enumerate(TH):
        v=np.array([r[0][j][0] for r in R]); x=np.array([r[0][j][1] for r in R]); m=v>=0; v=v[m]; x=x[m]
        print(f"  first sum>={T} (popcount floor {pc(T)}): tiles mean {v.mean():.2f} sd {v.std():.2f}, excess mean {x.mean():.2f}, share excess>=3 {(x>=3).mean():.3f}, n {len(v)}")
    print(f"  last-stage moves mean {np.mean([r[1] for r in R]):.0f}; share at >=14 tiles {np.mean([r[2] for r in R]):.3f}, >=15 {np.mean([r[3] for r in R]):.3f}")
