import numpy as np
dt=np.dtype([('p','u1'),('h','<u2'),('x','<u4'),('v','<f4'),('q','<f4',(4,)),('r','<f4')])
a=np.fromfile('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/rowend/dump.bin',dtype=dt); x=a['x'].astype(np.int64); c=np.zeros((len(a),8),dtype=np.int64); y=x.copy()
for i in range(8): c[:,i]=y%7; y//=7
r0=c[:,0:4]; r1=c[:,4:8]; L=a['q'][:,0]; R=a['q'][:,1]; v=a['v']
fam=(r1[:,2]==r1[:,3])&(r1[:,3]>0)&(r1[:,1]>r1[:,2])&(r1[:,0]<r1[:,1])&(r1[:,0]!=r1[:,2])&(L>=0)&(R>=0)&((r0==0).sum(1)==1)
# row 0 tiles in order (the empty cell removed), and whether row 0 holds a pair
r0t=np.sort(np.where(r0==0,99,np.arange(4)[None,:]),axis=1)[:,:3]
r0v=np.take_along_axis(r0,r0t,axis=1)
pair0=(r0v[:,0]==r0v[:,1])|(r0v[:,1]==r0v[:,2])
d=L-R
print("family: row 1 = a b p p (a < b > p, a != p), row 0 three tiles and one empty:", fam.sum())
for gap in range(1,6):
    s=fam&(r1[:,1]-r1[:,2]-1==gap-1)
    if s.sum(): print(f"  b - (p+1) = {gap-1}: {s.sum()} states, Left better {np.mean(d[s]>1e-6)*100:.1f}%, mean L-R {d[s].mean():+.4f}, mean value {v[s].mean():.3f}")
for pr in [False,True]:
    s=fam&(pair0==pr); print(f"  row 0 {'has' if pr else 'has no'} pair: {s.sum()} states, Left better {np.mean(d[s]>1e-6)*100:.1f}%, mean L-R {d[s].mean():+.4f}")
# the row-0 tile above c3 after Right is r0v[:,2]; after Left the c3 column is empty. Split by the last row-0 tile vs the merged tile p+1
for k in range(0,7):
    s=fam&(r1[:,2]+1-r0v[:,2]==k)
    if s.sum()>100: print(f"  (p+1) - (last row-0 tile) = {k}: {s.sum()} states, Left better {np.mean(d[s]>1e-6)*100:.1f}%, mean L-R {d[s].mean():+.4f}")
s=fam&(v<0.4); print(f"  boards of value under 0.4: {s.sum()}, Left better {np.mean(d[s]>1e-6)*100:.1f}%, mean L-R {d[s].mean():+.4f}")
s=fam&(v>=0.4); print(f"  boards of value 0.4 or more: {s.sum()}, Left better {np.mean(d[s]>1e-6)*100:.1f}%, mean L-R {d[s].mean():+.4f}")
tot=(r0.sum(1)*0)
hs=np.where(c>0,2**c,0).sum(1); 
for lo,hi in [(0,96),(96,112),(112,120),(120,200)]:
    s=fam&(hs>=lo)&(hs<hi)
    if s.sum(): print(f"  free sum {lo}-{hi-1}: {s.sum()} states, Left better {np.mean(d[s]>1e-6)*100:.1f}%, mean L-R {d[s].mean():+.4f}, mean value {v[s].mean():.3f}")
