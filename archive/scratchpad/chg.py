# chg.py A.out B.out CLOG: where the proposer changed the move, and what followed (plain outcomes, paired with A by game)
import sys, numpy as np
A=np.loadtxt(sys.argv[1],ndmin=2); B=np.loadtxt(sys.argv[2],ndmin=2); n=len(B); za=A[:n,0]; zb=B[:,0]
g=[];bd=[];m=[];pat=[]
for l in open(sys.argv[3]):
    x=l.split(); g.append(int(x[0])); bd.append(int(x[1],16)); m.append(float(x[5])-float(x[4])); pat.append(int(x[6]) if len(x)>6 else 99)
g=np.array(g); m=np.array(m); bd=np.array(bd,dtype=np.uint64)
def tsum(b): return sum((1<<((int(b)>>(4*i))&15)) for i in range(16) if (int(b)>>(4*i))&15)
def emp(b): return sum(1 for i in range(16) if (int(b)>>(4*i))&15==0)
ts=np.array([tsum(b) for b in bd]); em=np.array([emp(b) for b in bd])
cnt=np.bincount(g,minlength=n)
print(f"{len(g)} changes, {len(g)/n:.1f} per game; margin quantiles 10/50/90/99: {np.percentile(m,[10,50,90,99]).round(0)}; empty cells 0/1/2: {[int((em==k).sum()) for k in (0,1,2)]}")
print("games by number of changes (quartiles): win rate B, win rate A on the same games")
q=np.percentile(cnt,[25,50,75]); edges=[-1,q[0],q[1],q[2],1e9]
for i in range(4):
    k=(cnt>edges[i])&(cnt<=edges[i+1]); print(f"  changes in ({edges[i]:.0f}, {edges[i+1]:.0f}]: {k.sum()} games, B {100*zb[k].mean():.1f}%, A {100*za[k].mean():.1f}%")
# the last change of each lost game of B: how close to the death (tile sum of the last board is the last column)
lost=np.where(zb==0)[0]; last=B[:,-1]
gap=[]; 
for i in lost:
    k=np.where(g==i)[0]
    if len(k): gap.append(last[i]-ts[k[-1]])
gap=np.array(gap); print(f"lost games of B: {len(lost)}, with a change {len(gap)}; tile sum between the last change and the death: quantiles 10/50/90 {np.percentile(gap,[10,50,90]).round(0)}; within 16: {100*(gap<=16).mean():.1f}%, within 64: {100*(gap<=64).mean():.1f}%")
# per stage: changes per game
for lo,hi in ((31744,32256),(32256,32512),(32512,32640),(32640,32768)):
    k=(ts>=lo)&(ts<hi); print(f"  tile sum {lo} to {hi}: {k.sum()/n:.1f} changes per game, median margin {np.median(m[k]) if k.any() else 0:.0f}")
# pairs: lost in B and won in A, by the size of the largest margin among the changes of the game
for name,k in (("B lost, A won",(zb==0)&(za==1)),("B won, A lost",(zb==1)&(za==0))):
    print(f"  {name}: {k.sum()} games, mean changes {cnt[k].mean():.1f}")
