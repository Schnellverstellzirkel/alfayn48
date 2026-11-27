# losses by band of the final tile sum, as % of all games started from empty. Ours (rung-4 traces) against d8.
import numpy as np, glob, sys
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
E=[0,4096,8192,12288,14336,16384,20480,24576,28672,29696,30720,31744,32256,32768]
def run(files):
    n=0; won=0; fin=[]; starts=[]
    for f in files:
        d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
        for a0,e0 in zip(st,z):
            g=d[a0:e0]
            if len(g)<2: continue
            c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
            n+=1; starts.append(int(s[0]))
            if c.max()>=15: won+=1
            else: fin.append(int(s.max()))
    return n,won,np.array(fin),np.array(starts)
R={}
for nm,fs in (('ours',sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'))),('d8',sorted(glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin')))):
    n,w,fin,st=run(fs); R[nm]=(n,w,fin); print(f"{nm}: {n} games, start sum max {st.max()}, won {100*w/n:.2f}%")
print(f"{'band':>13} | {'ours lost %':>11} | {'d8 lost %':>9} | gap (+ = we lose more)")
tot=0
for a,b in zip(E[:-1],E[1:]):
    o=[100*((R[k][2]>=a)&(R[k][2]<b)).sum()/R[k][0] for k in ('ours','d8')]
    se=[100*np.sqrt(max(((R[k][2]>=a)&(R[k][2]<b)).sum(),1))/R[k][0] for k in ('ours','d8')]
    tot+=o[0]-o[1]; print(f"{a:>6}-{b:<6} | {o[0]:6.2f} +- {se[0]:.2f} | {o[1]:5.2f} +- {se[1]:.2f} | {o[0]-o[1]:+.2f}  (sum {tot:+.2f})")
