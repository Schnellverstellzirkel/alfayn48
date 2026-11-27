# techniques agent A: 2,000 of our boards with max tile 16384 and tile sum 28672 to 31743, spread evenly over the r4 traces of seeds 30009-30017.
import numpy as np, sys
M='/mnt/steamlibrary/g2048math/traces'; D='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_mx'
SH=np.arange(16,dtype=np.uint64)*np.uint64(4); POW=np.array([0]+[1<<k for k in range(1,16)],dtype=np.int64)
def sel(path):
    d=np.fromfile(path,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]; lens=z-st
    gid=np.repeat(np.arange(len(z)),lens+1); pos=np.arange(len(d))-st[gid]
    ok=(d!=0)&(pos%2==0)&(pos<lens[gid]-1); i=np.flatnonzero(ok)
    c=((d[i,None]>>SH)&np.uint64(15)).astype(np.uint8); ts=POW[c].sum(1); mx=c.max(1)
    k=(mx==14)&(ts>=28672)&(ts<31744); i=i[k]
    # legality check of the pairs: the afterstate must differ from the board
    assert (d[i]!=d[i+1]).all()
    return d, i, gid[i]
files=[f'{M}/r4_s{s}.bin' for s in range(30009,30018)]
tot=0; cnt=[]
for f in files: d,i,g=sel(f); cnt.append(len(i)); tot+=len(i)
stride=tot/2000; print(tot,'boards in the window, stride',round(stride,1))
out=open(f'{D}/boards.txt','w'); bo=open(f'{D}/mxin.txt','w'); n=0; acc=0
for fi,f in enumerate(files):
    d,i,g=sel(f)
    for j in range(len(i)):
        if acc>=n*stride and n<2000:
            out.write(f"{n} {30009+fi} {g[j]} {int(d[i[j]]):016x} {int(d[i[j]+1]):016x}\n"); bo.write(f"{int(d[i[j]]):016x}\n"); n+=1
        acc+=1
print(n,'boards written')
