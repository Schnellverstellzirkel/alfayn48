# pair3.py A B: paired comparison of two luck game files from an empty board (same seed): reach of each tile sum and the win
import sys, numpy as np
A=np.loadtxt(sys.argv[1],ndmin=2); B=np.loadtxt(sys.argv[2],ndmin=2); n=min(len(A),len(B)); A=A[:n]; B=B[:n]
def line(name,a,b):
    d=a.astype(float)-b; print(f"  {name:22s} {100*a.mean():6.2f}% against {100*b.mean():6.2f}%, paired {100*d.mean():+.2f} +- {100*d.std(ddof=1)/np.sqrt(n):.2f} ({int((d>0).sum())} gained, {int((d<0).sum())} lost)")
print(n,'games'); wa=A[:,0]>0; wb=B[:,0]>0
for s in (15360,16896,24064,25600,27648,29696,30720,31744): line(f"reach {s}",wa|(A[:,-1]>=s),wb|(B[:,-1]>=s))
line('make the 32768',wa,wb)
