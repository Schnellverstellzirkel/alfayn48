import numpy as np, sys
b=np.fromfile(sys.argv[1],dtype=np.uint64); lo=int(sys.argv[3])
s=np.zeros(len(b),dtype=np.int64)
for i in range(16):
    e=((b>>np.uint64(4*i))&np.uint64(15)).astype(np.int64); s+=np.where(e>0,1<<e,0)
z=np.flatnonzero(b==0); st=np.concatenate(([0],z+1)); en=np.concatenate((z,[len(b)]))
out=[]; ng=0
for a,c in zip(st,en):
    if c<=a: continue
    g=b[a:c]; k=s[a:c]>=lo
    if not k.any(): continue
    out.append(g[k]); out.append(np.zeros(1,dtype=np.uint64)); ng+=1
np.concatenate(out).tofile(sys.argv[2]); print(ng,'games',sum(len(x) for x in out)-ng,'boards')
