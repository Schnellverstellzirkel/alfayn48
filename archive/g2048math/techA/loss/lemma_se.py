# lemma_se.py KEEP BOARDS IDX (tech A, 2026-11-25): the lemma gap V*(arrival) minus the win rate with its standard error, and the coverage
# of our games' boards by the kept set. Arrival = the earliest probe board of a game (largest k). Strata: won and lost games, weighted to
# the true counts 3049 and 530 of the base (games reaching 32512). D = p*mean_w + (1-p)*mean_l - p; its variance is the delta-method
# sum of the class-mean sampling variances and of (mean_w - 1 - mean_l)^2 * p(1-p)/N for the win rate p over N = 3579 games.
import sys, numpy as np
exec(open('/mnt/steamlibrary/g2048math/techA/loss/lfmake.py').read().split("K=int(sys.argv[2])")[0].split("import sys, struct")[1])
r=np.fromfile(sys.argv[1],dtype=np.dtype([('b','<u8'),('v','<f4'),('m','<f4')])); V=dict(zip(r['b'].tolist(),r['v'].tolist())); del r
def syms(x):
    c=cells(x); g=[c[4*i:4*i+4] for i in range(4)]; out=[]
    for t in range(8):
        h=g
        if t&1: h=[row_[::-1] for row_ in h]
        if t&2: h=h[::-1]
        if t&4: h=[list(q) for q in zip(*h)]
        out.append(pack([v for row_ in h for v in row_]))
    return out
def canon(x): return min(syms(x))
B=np.fromfile(sys.argv[2],dtype='<u8'); I=np.fromfile(sys.argv[3],dtype='<u8').reshape(-1,2)
arr={}; have=0; byk={}
for b,(key,x) in zip(B.tolist(),I.tolist()):
    g=key>>40; k=(key>>8)&0xFFFFFFFF; W=key&1
    v=V.get(canon(b)); ok=v is not None and v==v; have+=ok
    s=sum(1<<e for e in cells(b) if e); band=min((s-32512)//64,5); byk.setdefault(band,[0,0]); byk[band][0]+=1; byk[band][1]+=ok
    if g not in arr or k>arr[g][0]: arr[g]=(k,b,W)
print(f"probe boards with a kept value: {have} of {len(B)} ({have/len(B):.3f})")
for band,(n,h) in sorted(byk.items()): print(f"  tile sum {32512+64*band} to {32512+64*band+63 if band<5 else 'up'}: {h} of {n} kept ({h/max(n,1):.3f})")
NW,NL=3049,530; N=NW+NL; p=NW/N
vals={1:[],0:[]}; nk={1:0,0:0}
for g,(k,b,W) in arr.items():
    nk[W]+=1; v=V.get(canon(b))
    if v is not None and v==v: vals[W].append(v)
mw,ml=np.mean(vals[1]),np.mean(vals[0]); vw,vl=np.var(vals[1],ddof=1)/len(vals[1]),np.var(vals[0],ddof=1)/len(vals[0])
D=p*mw+(1-p)*ml-p; se=np.sqrt(p*p*vw+(1-p)**2*vl+(mw-1-ml)**2*p*(1-p)/N)
print(f"arrivals kept: won {len(vals[1])} of {nk[1]}, lost {len(vals[0])} of {nk[0]}")
print(f"V*(arrival): won games {mw:.4f} (sd {np.std(vals[1]):.4f}), lost games {ml:.4f} (sd {np.std(vals[0]):.4f})")
print(f"lemma gap D = {D:.4f} +- {se:.4f} (V* part {np.sqrt(p*p*vw+(1-p)**2*vl):.4f}, win-rate part {abs(mw-1-ml)*np.sqrt(p*(1-p)/N):.4f})")
