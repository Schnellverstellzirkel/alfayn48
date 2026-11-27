# mkkeys.py OUT MISS... : the distinct missing leaves of the line solves that lie in uni8q's frame (the probe can value only those).
import numpy as np, sys
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from frame import inframe
out=sys.argv[1]; ks=[]
for f in sys.argv[2:]:
    m=np.unique(np.fromfile(f,'<u8')); f2=np.zeros(len(m),bool)
    for i in range(0,len(m),2_000_000): f2[i:i+2_000_000]=inframe(m[i:i+2_000_000])
    print(f, len(m),'distinct,',f2.sum(),'in the frame'); ks.append(m[f2])
k=np.unique(np.concatenate(ks)); k.astype('<u8').tofile(out); print(len(k),'keys to',out)
