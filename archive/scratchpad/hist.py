import numpy as np, sys, collections
M='/mnt/steamlibrary/g2048math/pools/'
w=np.fromfile(M+'trace_f94_3ply_16384.bin',dtype=np.uint64)
z=np.flatnonzero(w==0); st=np.concatenate(([0],z[:-1]+1)); en=z
def cells(b): return [(int(b)>>(4*i))&15 for i in range(16)]
def tsum(b): return sum((1<<e) for e in cells(b) if e)
fin=[]
for a,b in zip(st,en):
    if b<=a: continue
    c=cells(w[b-1]); fin.append((tsum(w[b-1]),max(c),sum(1 for x in c if x)))
n=len(fin); dead=[f for f in fin if f[1]<15]
print(n,'games,',len(dead),'lost,',sum(1 for f in dead if f[0]<31744),'below 31744')
h=collections.Counter((f[0]//256)*256 for f in dead if f[0]<31744)
for k in sorted(h): print('  %5d-%5d  %3d  %s'%(k,k+255,h[k],'#'*h[k]))
# distance past the last multiple of 512 / 1024 / 2048 / 4096
for m in (4096,2048,1024,512,256,128,64):
    near=sum(1 for f in dead if f[0]<31744 and (f[0]%m)<m//8)
    print('  deaths within the first eighth after a multiple of %d: %d of %d'%(m,near,sum(1 for f in dead if f[0]<31744)))
