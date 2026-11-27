"""offv.py OUTPREFIX TRACE...: per game, played moves at tile sum >= 28672 from a board whose 16384 sits in a corner with
16384, 8192, 4096, 2048 along an edge from it, to an afterstate whose 16384 is in no corner (no 32768 made).
Writes OUTPREFIX_ev.txt (game, t, b, x, next board) and a control sample OUTPREFIX_ct.txt (same condition, corner kept)."""
import sys, numpy as np
out=sys.argv[1]; SH=np.arange(16,dtype=np.uint64)*np.uint64(4)
# the 8 chains from a corner: cell lists
lines=[[0,1,2,3],[0,4,8,12],[3,2,1,0],[3,7,11,15],[12,13,14,15],[12,8,4,0],[15,14,13,12],[15,11,7,3]]
CORN=[0,3,12,15]; rng=np.random.default_rng(5)
ev=open(out+'_ev.txt','w'); ct=open(out+'_ct.txt','w'); G=W=E=EG=EW=L=0
for f in sys.argv[2:]:
    d=np.fromfile(f,dtype='<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    c=np.empty((len(d),16),np.int8)
    for k in range(16): c[:,k]=((d>>SH[k])&np.uint64(15)).astype(np.int8)
    ts=np.zeros(len(d),np.int32)
    for k in range(16): ck=c[:,k].astype(np.int32); ts+=np.where(ck>0,np.left_shift(1,ck),0)
    chain=np.zeros(len(d),bool)
    for ln in lines: chain|=(c[:,ln[0]]==14)&(c[:,ln[1]]==13)&(c[:,ln[2]]==12)&(c[:,ln[3]]==11)
    inc=np.zeros(len(d),bool)
    for k in CORN: inc|=c[:,k]==14
    has15=(c==15).any(1)
    for gi,(a,b) in enumerate(zip(st,z)):
        G+=1; won=bool(has15[a:b].any()); W+=won; hit=False
        for i in range(a,b-1,2):
            if ts[i]<28672 or not chain[i]: continue
            L+=1; x=i+1; nx=i+2 if i+2<b else -1
            if not inc[x] and not has15[x]:
                E+=1; hit=True; ev.write(f'{G} {i-a} {d[i]:016x} {d[x]:016x} {d[nx]:016x} {int(won)} {ts[i]}\n' if nx>=0 else f'{G} {i-a} {d[i]:016x} {d[x]:016x} 0 {int(won)} {ts[i]}\n')
            elif inc[x] and rng.random()<0.002 and nx>=0:
                ct.write(f'{G} {i-a} {d[i]:016x} {d[x]:016x} {d[nx]:016x} {int(won)} {ts[i]}\n')
        EG+=hit; EW+=won and hit
print(f'{G} games, win {W/G:.4f} | chain-row boards at 28672+: {L/G:.1f} a game | off-corner moves {E/G:.4f} a game in {EG} games, those games win {EW/max(EG,1):.3f}, others {(W-EW)/max(G-EG,1):.3f}')
