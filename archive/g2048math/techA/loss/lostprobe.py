# lostprobe.py TRACE OUT OUTPREFIX NWON: probe list for the union re-solve (tech A, 2026-11-24). Every board to move with tile sum
# 32512 or more (and under 32848, the union's cap) of every lost game, and of the first NWON won games for comparison.
# Writes OUTPREFIX.bin (u64 LE boards to move, as played) and OUTPREFIX.idx (u64 per board: game << 40 | moves-before-end << 8 | won,
# then the played afterstate as a second u64).
import sys, numpy as np
won=[l.startswith('1') for l in open(sys.argv[2])]; O=sys.argv[3]; NW=int(sys.argv[4])
sh=np.arange(0,64,4,dtype=np.uint64); fb=open(O+'.bin','wb'); fi=open(O+'.idx','wb'); nw=0; nb=[0,0]; ng=[0,0]
f=open(sys.argv[1],'rb'); rest=np.zeros(0,dtype=np.uint64); g=0
while True:
    ch=np.fromfile(f,dtype=np.uint64,count=1<<22)
    if len(ch)==0: break
    a=np.concatenate([rest,ch]); z=np.flatnonzero(a==0); st=0
    for e in z:
        w=a[st:e]; st=e+1; W=won[g]
        if len(w) and (not W or nw<NW):
            bs=w[0::2]; xs=w[1::2]; c=((bs[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
            sel=np.flatnonzero((s>=32512)&(s<32848)&(np.arange(len(bs))<len(xs)))
            if len(sel):
                if W: nw+=1
                n=len(bs); bs[sel].astype('<u8').tofile(fb)
                idx=np.empty(2*len(sel),dtype=np.uint64); idx[0::2]=(np.uint64(g)<<np.uint64(40))|((np.uint64(n-1)-sel.astype(np.uint64))<<np.uint64(8))|np.uint64(W); idx[1::2]=xs[sel]
                idx.astype('<u8').tofile(fi); nb[W]+=len(sel); ng[W]+=1
        g+=1
    rest=a[st:].copy()
print(f"lostprobe: lost games {ng[0]} with {nb[0]} boards, won games {ng[1]} with {nb[1]} boards")
