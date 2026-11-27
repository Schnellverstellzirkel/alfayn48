# topmoves.py KEEP BOARDS IDX HEX... (tech A): for each listed board, every legal move's exact value (as unionloss.py, MAXMISS 0.3)
# and the move our player played, with the board drawn.
import sys, os, numpy as np
os.environ.setdefault('MAXMISS','0.3')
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
MM=float(os.environ['MAXMISS'])
def val_after(z):
    c=cells(z)
    if max(c)>=15: return 1.0, 0.0
    emp=[i for i in range(16) if c[i]==0]; tot=w=miss=0.0
    for i in emp:
        for e,p in ((1,0.9),(2,0.1)):
            v=V.get(min(syms(z|(e<<(4*i)))))
            if v is None or v!=v: miss+=p; continue
            tot+=p*v; w+=p
    return (tot/w if w else float('nan')), miss/len(emp)
B=np.fromfile(sys.argv[2],dtype='<u8'); I=np.fromfile(sys.argv[3],dtype='<u8').reshape(-1,2)
played={}
for b,(key,x) in zip(B.tolist(),I.tolist()): played.setdefault(b,x)
def s(v): return '.' if v==0 else str(1<<v)
for h in sys.argv[4:]:
    b=int(h,16); c=cells(b); print(h, '|', ' / '.join(' '.join(s(c[4*q+k]) for k in range(4)) for q in range(4)))
    for d in 'LRUD':
        z=mv(b,d)
        if z==b: continue
        v,m=val_after(z); print(f"    {d}: {v:.4f} (missing {m:.2f}){'  <- played' if played.get(b)==z else ''}")
