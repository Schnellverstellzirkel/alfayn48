# full two-row snake frames: rows 0 and 1 (some symmetry) hold 8 distinct tiles of 64 or more, row 0 decreasing
# left to right, row 1 increasing left to right with its last tile under row 0's last (a snake), the region rows 2-3 free.
import numpy as np, glob, sys, collections
sys.path.insert(0, sys.argv[1]); from lib import SY
which=sys.argv[2]
files={'ours':sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'))[:6],'d8':sorted(glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin'))}[which]
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); SYA=np.array(SY)
ep=collections.Counter(); dead=collections.Counter(); games=0; per=[]
for f in files:
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]
        if len(g)<6: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
        B=c[0::2] if s[0]==s[1] else c
        if B.max()<14: continue
        games+=1; Q=B[:,SYA]                      # boards x 8 symmetries x 16
        r0=Q[:,:,0:4]; r1=Q[:,:,4:8]
        ok=(r0[:,:,0]>r0[:,:,1])&(r0[:,:,1]>r0[:,:,2])&(r0[:,:,2]>r0[:,:,3])&(r0[:,:,3]>r1[:,:,3])&(r1[:,:,3]>r1[:,:,2])&(r1[:,:,2]>r1[:,:,1])&(r1[:,:,1]>r1[:,:,0])&(r1[:,:,0]>=6)
        reg=Q[:,:,8:16].max(2); ok&=reg<r1[:,:,0]
        inf=ok.any(1); n_ep=0
        k=np.flatnonzero(inf[1:]&~inf[:-1])+1; k=np.r_[[0] if inf[0] else [], k].astype(int)
        for t in k:
            sm=int(np.where(B[t]>0,1<<B[t],0).sum()); top=int(B[t].max()); key=(top, sm//2048*2048); ep[key]+=1; n_ep+=1
        if inf[-1] and B.max()<15:
            t=k[-1]; sm=int(np.where(B[t]>0,1<<B[t],0).sum()); dead[(int(B[t].max()), sm//2048*2048)]+=1
        per.append(n_ep)
print(which, games, "games with a 16384; frame entries per game: mean", round(np.mean(per),2))
tot_e=sum(v for k,v in ep.items() if k[0]>=14); tot_d=sum(v for k,v in dead.items() if k[0]>=14)
print(f"  after the 16384: {tot_e} frame entries, {tot_d} games died inside a frame ({100*tot_d/games:.2f}% of games), death share per entry {100*tot_d/max(tot_e,1):.2f}%")
for k in sorted(ep):
    if k[0]>=14 and ep[k]>=20: print(f"   frame entry at tile sum {k[1]}-{k[1]+2047}: {ep[k]} entries, died inside {dead[k]} ({100*dead[k]/ep[k]:.2f}%)")
