# allev.py: every one of the 9,660 valued arrivals: does the game lose the 2048 wall slot between 31744 and the arrival,
# at what tile sum; mean arrival value and win of each group. Writes allev.txt (seed gi won v0 lostslot sum_at_loss).
from events import *
import numpy as np
out=open('allev.txt','w'); R=[]
for x in A:
    e=scan(x); R.append((float(x[3]),int(x[2]),e is not None, e['sum'] if e else 0))
    out.write(f"{x[0]} {x[1]} {x[2]} {x[3]} {int(e is not None)} {e['sum'] if e else 0}\n")
R=np.array(R); v,w,l,s=R.T; l=l.astype(bool)
print(f"all {len(v)}: value {v.mean():.4f} win {w.mean():.4f}")
print(f"slot lost {l.sum()} ({l.mean():.3f}): value {v[l].mean():.4f} win {w[l].mean():.4f}; kept {(~l).sum()}: value {v[~l].mean():.4f} win {w[~l].mean():.4f}")
print(f"value lost to the kept mean by the slot-loss games: {((v[~l].mean()-v[l]).sum()/len(v))*100:.3f} points")
for a,b in ((31744,32000),(32000,32256),(32256,32320),(32320,32512)):
    m=l&(s>=a)&(s<b); print(f"  lost at {a} to {b}: {m.sum()} value {v[m].mean():.4f} win {w[m].mean():.3f}")
