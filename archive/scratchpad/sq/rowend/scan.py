# scan.py: in the frozen-row model, the states whose row 1 holds one adjacent pair that both Left and Right merge;
# which end should the pair merge toward (Right = toward c3, above the fixed 128)?
import numpy as np, sys
dt=np.dtype([('p','u1'),('h','<u2'),('x','<u4'),('v','<f4'),('q','<f4',(4,)),('r','<f4')])
a=np.fromfile('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/rowend/dump.bin',dtype=dt); x=a['x'].astype(np.int64)
c=np.zeros((len(a),8),dtype=np.int64); y=x.copy()
for i in range(8): c[:,i]=y%7; y//=7
r0=c[:,0:4]; r1=c[:,4:8]; q=a['q']; R=a['r']
L,Rt=q[:,0],q[:,1]
both=(L>=0)&(Rt>=0)
full1=(r1>0).all(1)
for pi,(i,j) in enumerate([(0,1),(1,2),(2,3)]):
    pair=(r1[:,i]==r1[:,j])&(r1[:,i]>0)
    # only one pair in row 1
    others=np.zeros(len(a),bool)
    for (k,l) in [(0,1),(1,2),(2,3)]:
        if (k,l)!=(i,j): others|=(r1[:,k]==r1[:,l])&(r1[:,k]>0)
    for name,sel in [("row 1 full",pair&~others&both&full1),("row 1 full, row 0 has an empty cell",pair&~others&both&full1&(r0==0).any(1))]:
        n=sel.sum(); w=R[sel].sum(); d=(L-Rt)[sel]; rr=R[sel]
        if n==0: continue
        print(f"pair at c{i}-c{j}, {name}: {n} states (visit mass {w:.4f}); Left better on {np.mean(d>1e-6)*100:.1f}% ({(rr*(d>1e-6)).sum()/max(w,1e-12)*100:.1f}% of mass), Right better on {np.mean(d<-1e-6)*100:.1f}% ({(rr*(d<-1e-6)).sum()/max(w,1e-12)*100:.1f}% of mass); mean L-R {d.mean():+.4f}, mass-weighted {(rr*d).sum()/max(w,1e-12):+.4f}")
# the repeating board's family: row 1 = a, b, p, p with a < b > p (8 64 16 16), split by where row 0's empty cell is
sel=(r1[:,2]==r1[:,3])&(r1[:,3]>0)&(r1[:,1]>r1[:,2])&(r1[:,0]<r1[:,1])&(r1[:,0]!=r1[:,2])&both&full1
print("row 1 = a b p p with a < b > p, a != p:", sel.sum())
for k in range(5):
    s2=sel&((r0==0).sum(1)==k)
    if s2.sum()==0: continue
    d=(L-Rt)[s2]; rr=R[s2]; w=rr.sum()
    print(f"  {k} empty cells in row 0: {s2.sum()} states, Left better {np.mean(d>1e-6)*100:.1f}% (mass {(rr*(d>1e-6)).sum()/max(w,1e-12)*100:.1f}%), mean L-R {d.mean():+.4f}")
for e0 in range(4):
    s2=sel&(r0[:,e0]==0)&((r0==0).sum(1)==1)
    if s2.sum()==0: continue
    d=(L-Rt)[s2]; print(f"  only empty cell of row 0 at c{e0}: {s2.sum()} states, Left better {np.mean(d>1e-6)*100:.1f}%, mean L-R {d.mean():+.4f}")
