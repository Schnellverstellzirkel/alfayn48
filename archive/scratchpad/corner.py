"""corner.py [--max N] NAME=TRACE[,TRACE...] ...: on --tracex traces (b0 x0 b1 x1 ... 0, every game to its end or the
32768), per band of the tile sum of the afterstate x from 16384 to 24575 (1024 wide): the share of afterstates whose
16384 (the largest tile) is in a corner, on an edge cell, or inside; and the share with the second largest tile next
to it (orthogonal). Only boards that hold a 16384 and no 32768. --max N: at most N games per name."""
import sys, numpy as np
CORNER={0,3,12,15}; EDGE={1,2,4,8,7,11,13,14}
def nb(i): r,c=divmod(i,4); return [4*(r+dr)+(c+dc) for dr,dc in ((1,0),(-1,0),(0,1),(0,-1)) if 0<=r+dr<4 and 0<=c+dc<4]
NB=[nb(i) for i in range(16)]
args=sys.argv[1:]; mx=None
if args and args[0]=='--max': mx=int(args[1]); args=args[2:]
lo,hi,w=16384,24576,1024; nbd=(hi-lo)//w
print("band start  " + "  ".join(f"{lo+k*w:>5}" for k in range(nbd)))
for spec in args:
    name,fs=spec.split('=',1); n=np.zeros(nbd); co=np.zeros(nbd); ed=np.zeros(nbd); sec=np.zeros(nbd); g=0
    for f in fs.split(','):
        wds=np.fromfile(f,dtype=np.uint64); z=np.flatnonzero(wds==0); st=np.concatenate([[0],z[:-1]+1])
        for a,e in zip(st,z):
            if mx and g>=mx: break
            g+=1; xs=wds[a+1:e:2]
            # vectorised cells
            c=((xs[:,None]>>(4*np.arange(16,dtype=np.uint64)))&np.uint64(15)).astype(np.int64)
            mxv=c.max(1); keep=(mxv==14)
            if not keep.any(): continue
            c=c[keep]; s=np.where(c>0,1<<c,0).sum(1); band=(s-lo)//w; ok=(band>=0)&(band<nbd); c=c[ok]; band=band[ok]
            pos=c.argmax(1); c2=np.where(c==14,0,c); sv=c2.max(1)
            secn=np.array([any(c2[j,k]==sv[j] for k in NB[pos[j]]) for j in range(len(pos))])
            for j,b in enumerate(band):
                n[b]+=1; co[b]+=pos[j] in CORNER; ed[b]+=pos[j] in EDGE; sec[b]+=secn[j]
        if mx and g>=mx: break
    print(f"{name:10} games {g}")
    print("  corner %  " + "  ".join(f"{100*co[k]/max(n[k],1):5.1f}" for k in range(nbd)))
    print("  edge %    " + "  ".join(f"{100*ed[k]/max(n[k],1):5.1f}" for k in range(nbd)))
    print("  2nd next% " + "  ".join(f"{100*sec[k]/max(n[k],1):5.1f}" for k in range(nbd)))
    print("  boards    " + "  ".join(f"{int(n[k]):5}" for k in range(nbd)))
