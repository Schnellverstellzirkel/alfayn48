# canonical boards (max tuple over the 8 symmetries, so the 16384 sits at cell 0 when cornered) of a u64 pool slice
import numpy as np, sys
sys.path.insert(0, sys.argv[1]); from lib import SY
P=np.fromfile(sys.argv[2],'<u8')[int(sys.argv[3]):int(sys.argv[4])]; sh=np.arange(16,dtype=np.uint64)*np.uint64(4); SYA=np.array(SY)
out=[]
for b in P:
    c=((np.uint64(b)>>sh)&np.uint64(15)).astype(np.int64); q=max(tuple(int(x) for x in c[p]) for p in SYA)
    out.append(sum(v<<(4*i) for i,v in enumerate(q)))
np.array(out,dtype='<u8').tofile(sys.argv[5]); print(len(out))
