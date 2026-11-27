import numpy as np, glob
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
def fins(files):
    n=0; fin=[]
    for f in files:
        d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
        for a0,e0 in zip(st,z):
            g=d[a0:e0]
            if len(g)<2: continue
            c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1); n+=1
            fin.append(10**6 if c.max()>=15 else int(s.max()))
    return n,np.array(fin)
O=fins(sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'))); D=fins(sorted(glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin')))
E=list(range(28672,32768,512))+[32768]
print("band | ours: reach, lost of reach | d8: reach, lost of reach")
for a,b in zip(E[:-1],E[1:]):
    r=[]
    for n,f in (O,D):
        reach=(f>=a).sum(); lost=((f>=a)&(f<b)).sum(); r.append(f"{100*reach/n:5.1f}% {100*lost/max(reach,1):5.2f}% ({lost})")
    print(f"{a}-{b} | {r[0]} | {r[1]}")
