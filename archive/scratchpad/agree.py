# agree.py SCOREFILE: does a deeper search agree with the proposer's changes? (lines: clog fields | four scores)
import sys, numpy as np
R=[]
for l in open(sys.argv[1]):
    a,b=l.split('|'); x=a.split(); sc=[float(v) for v in b.split()]
    R.append((int(x[2]),int(x[3]),float(x[5])-float(x[4]),sc))
d0=np.array([r[0] for r in R]); d1=np.array([r[1] for r in R]); m=np.array([r[2] for r in R]); sc=np.array([r[3] for r in R])
am=np.nanargmax(sc,1); i=np.arange(len(R)); diff=sc[i,d1]-sc[i,d0]
print(f"{len(R)} changed boards: the deeper search picks the proposed move {100*(am==d1).mean():.1f}%, the 3-ply move {100*(am==d0).mean():.1f}%, another {100*((am!=d0)&(am!=d1)).mean():.1f}%; deep value of the proposed move minus the 3-ply move: mean {diff.mean():+.0f} +- {diff.std()/np.sqrt(len(R)):.0f}, positive in {100*(diff>0).mean():.1f}%")
q=np.percentile(m,[0,25,50,75,90,100])
for k in range(5):
    s=(m>=q[k])&(m<=q[k+1]) if k==4 else (m>=q[k])&(m<q[k+1])
    print(f"  margin {q[k]:6.0f} to {q[k+1]:6.0f}: {s.sum():4d} boards, deep search agrees with the proposal {100*(diff[s]>0).mean():.0f}%, mean deep difference {diff[s].mean():+.0f} +- {diff[s].std()/np.sqrt(s.sum()):.0f}")
