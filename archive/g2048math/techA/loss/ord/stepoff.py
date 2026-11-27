# stepoff.py TRACE OUT DUMP (tech A, 2026-11-25; coordinator: test the 2048 step-off). Base trace b x b x ... 0 per game. From the 31744
# arrival on (1024..16384 present), every board with a full wall (16384 8192 4096 2048 along a line from a corner) where our played move
# moves the 2048 off the wall while another legal move keeps all four wall cells. Oriented frame (16384 on cell 0, wall on row 0).
# The alternative is the first wall-keeping move in the order U, L, R. DUMP: game won k sum board played alt altmove.
import sys, numpy as np
exec(open('/mnt/steamlibrary/g2048math/techA/loss/lfmake.py').read().split("K=int(sys.argv[2])")[0].split("import sys, struct")[1])
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/loss/tup'); from orient import MAPS, apply
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
d=np.fromfile(sys.argv[1],'<u8'); won=[l.startswith('1') for l in open(sys.argv[2])]
z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]; out=open(sys.argv[3],'w'); n=0; nfull=0
def full(c): return c[0]==14 and c[1]==13 and c[2]==12 and c[3]==11
for gi,(a0,e0) in enumerate(zip(st,z)):
    g=d[a0:e0]; G=g[0::2]; X=g[1::2]
    c=((G[:,None]>>sh)&np.uint64(15)).astype(np.int8)
    ok=np.all([(c==k).any(1) for k in range(10,15)],axis=0)&(c.max(1)<15); i0=np.flatnonzero(ok)
    if len(i0)==0: continue
    for k in range(i0[0],len(X)):
        rk=c[k]
        if rk.max()>=15: break
        b=int(G[k]); x=int(X[k])
        if x==0: continue
        for mp in MAPS:
            ob=apply(mp,b); oc=cells(ob)
            if full(oc): break
        else: continue
        nfull+=1; ox=apply(mp,x)
        if cells(ox)[3]==11: continue
        alt=None
        for dd in 'ULR':
            y=mv(ob,dd)
            if y!=ob and full(cells(y)): alt=(dd,y); break
        if alt is None: continue
        s=sum(1<<e for e in oc if e); n+=1
        out.write(f"{gi} {int(won[gi])} {len(X)-1-k} {s} {ob:016x} {ox:016x} {alt[1]:016x} {alt[0]}\n")
print(f"full-wall boards from the 31744 arrival on: {nfull}; step-offs with a wall-keeping alternative: {n}")
