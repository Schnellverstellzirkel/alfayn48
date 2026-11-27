# techniques agent A 2026-11-23: the band 16384 to 28672 from play. Ours (rung-4 traces) against macroxue d8.
# Per game from the first board with a 16384: is the 16384 in a corner, is the top-4 chain whole (each of the 4 largest
# next to the following one), the moves until the first board with both (the repair), which tile sits in the corner
# meanwhile, and the outcome in the band (death before 28672).
import numpy as np, glob, sys, collections
which=sys.argv[1]; lim=int(sys.argv[2])
files={'ours':sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'))[:lim],
       'd8':sorted(glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin'))}[which]
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); CORN={0,3,12,15}
def adj(x,y): return abs(x//4-y//4)+abs(x%4-y%4)==1
R=[]
for f in files:
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]
        if len(g)<6: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
        B=c[0::2] if s[0]==s[1] else c; sB=np.where(B>0,1<<B,0).sum(1)
        k=np.flatnonzero(B.max(1)>=14)
        if len(k)==0: continue
        t0=int(k[0]); won=bool(c.max()>=15); end=np.flatnonzero(sB>=28672); t1=int(end[0]) if len(end) else len(B)
        died_band = (not won) and len(end)==0
        inc=[]; chain=[]; corner_tile=collections.Counter(); rep=None
        for t in range(t0,t1):
            b=B[t]; m=int(np.argmax(b)); ic=m in CORN; o=np.argsort(-b,kind='stable')[:4]; v=b[o]
            ch=len(set(v))==4 and all(adj(o[i],o[i+1]) for i in range(3))
            inc.append(ic); chain.append(ch)
            if not ic: corner_tile[max(int(b[x]) for x in CORN)]+=1
            if rep is None and ic and ch and t>t0: rep=t-t0
        inc=np.array(inc); chain=np.array(chain)
        # the first exit: first board after t0 with the 16384 out of a corner
        ex=np.flatnonzero(~inc); first_exit=int(ex[0]) if len(ex) else None
        back=None
        if first_exit is not None:
            bk=np.flatnonzero(inc[first_exit:]); back=int(bk[0]) if len(bk) else None
        R.append(dict(won=won,died=died_band,n=t1-t0,share_out=float((~inc).mean()) if len(inc) else 0,share_broken=float((~chain).mean()) if len(chain) else 0,
                      exit=first_exit,back=back,rep=rep,ctile=corner_tile.most_common(1)[0][0] if corner_tile else None))
n=len(R); died=np.array([r['died'] for r in R]); print(f"{which}: {n} games with a 16384, died in the band {died.sum()} ({100*died.mean():.2f}%)")
def q(x): x=[v for v in x if v is not None]; return f"n {len(x)} p10/50/90 {np.percentile(x,[10,50,90]).astype(int).tolist()}" if x else "none"
for nm,m in (('survived the band',~died),('died in the band',died)):
    G=[r for r,mm in zip(R,m) if mm]
    if not G: continue
    print(f"  {nm}: {len(G)} games | moves in the band {q([r['n'] for r in G])}")
    print(f"     share of boards with the 16384 out of a corner: mean {np.mean([r['share_out'] for r in G]):.3f} | top-4 chain broken: mean {np.mean([r['share_broken'] for r in G]):.3f}")
    print(f"     first exit, moves after the 16384: {q([r['exit'] for r in G])} | moves out before it is back in a corner: {q([r['back'] for r in G])} | never back: {sum(r['exit'] is not None and r['back'] is None for r in G)}")
    print(f"     moves until corner and chain are both whole: {q([r['rep'] for r in G])} | never: {sum(r['rep'] is None for r in G)}")
    print(f"     tile most often in a corner while the 16384 is out: {collections.Counter(r['ctile'] for r in G).most_common(5)}")
