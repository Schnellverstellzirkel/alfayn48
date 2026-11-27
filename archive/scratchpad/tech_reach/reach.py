import numpy as np, glob, sys
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
def tsum(v): c=((v[:,None]>>sh)&np.uint64(15)).astype(np.int64); return np.where(c>0,1<<c,0).sum(1), c.max(1)
def games(files):
    out=[]
    for f in files:
        d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
        for a,e in zip(st,z):
            if e-a<4: continue
            g=d[a:e]; s,m=tsum(g[:6])
            step=2 if s[1]==s[0] else 1   # afterstate has the same tile sum as its board
            bs=g[::step]; s,m=tsum(bs)
            if s[0]>64: continue          # not from an empty board
            out.append((s.max(), m.max()>=15))
    return out
TH=[2048,4096,8192,12288,16384,20480,24576,28672,29696,30720,31744,32256,32512,32640]
sets={'ours rung 4':sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')), 'macroxue d8':sorted(glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin'))}
for name,fs in sets.items():
    G=games(fs); n=len(G); smax=np.array([g[0] for g in G]); won=np.array([g[1] for g in G])
    reach=[(smax>=t)|won for t in TH]
    print(f"== {name}: {n} games from empty, won {100*won.mean():.2f}% +- {100*won.std()/np.sqrt(n):.2f}")
    prev=np.ones(n,bool)
    line=[]
    for t,r in zip(TH,reach):
        lost=(prev&~r).sum(); line.append(f"{t}: reach {100*r.mean():.2f}% (lost in step {100*lost/n:.2f})"); prev=r
    lost=(prev&~won).sum(); line.append(f"32768: {100*won.mean():.2f}% (lost in step {100*lost/n:.2f})")
    print('\n'.join('   '+x for x in line))
