import numpy as np
dt=np.dtype([('p','u1'),('h','<u2'),('x','<u4'),('v','<f4'),('q','<f4',(4,)),('r','<f4')])
a=np.fromfile('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/rowend/dump.bin',dtype=dt)
dig=[0,1,2,1,3,6,4,4]; x=sum(d*7**j for j,d in enumerate(dig))
i=np.flatnonzero(a['x']==x); print(x, i, a[i])
# row 0 permutations of the same board: which cell is empty matters?
for e in range(4):
    r0=[1,2,1]; r0.insert(e,0); dig=r0+[3,6,4,4]; x=sum(d*7**j for j,d in enumerate(dig)); j=np.flatnonzero(a['x']==x); print(e, r0, a['v'][j], a['q'][j])
