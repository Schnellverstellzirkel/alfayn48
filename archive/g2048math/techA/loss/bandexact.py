# bandexact.py KEEP BAND OUT (tech A, 2026-11-25): exact value of the clear and of the keep for each line of strayband's dump, from the
# union's kept values (as unionloss.py: a move's value is the mean over its spawn boards, 2 at 0.9 and 4 at 0.1 per empty cell, of
# their kept values; a 32768 on the afterstate is worth 1). Missing or NaN spawn boards are left out of the mean and counted.
# OUT lines: the band line, then vclear vkeep missclear misskeep (shares of spawn mass missing; v is nan when all is missing).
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
def val_after(z):
    c=cells(z)
    if max(c)>=15: return 1.0, 0.0
    emp=[i for i in range(16) if c[i]==0]; tot=0.0; w=0.0; miss=0.0
    for i in emp:
        for e,p in ((1,0.9),(2,0.1)):
            v=V.get(min(syms(z|(e<<(4*i)))))
            if v is None or v!=v: miss+=p; continue
            tot+=p*v; w+=p
    return (tot/w if w>0 else float('nan')), miss/len(emp)
with open(sys.argv[3],'w') as o:
    for l in open(sys.argv[2]):
        x=l.split(); vc,mc=val_after(int(x[6],16)); vk,mk=val_after(int(x[7],16))
        o.write(f"{l.strip()} {vc:.6f} {vk:.6f} {mc:.3f} {mk:.3f}\n")
