# pair.py A B: paired difference of the win flag (first column) of two luck game files with the same starts
import sys, numpy as np
a=np.array([float(l.split()[0]) for l in open(sys.argv[1])]); b=np.array([float(l.split()[0]) for l in open(sys.argv[2])]); n=min(len(a),len(b)); a=a[:n]; b=b[:n]; d=a-b
print(f"{n} games: {100*a.mean():.2f}% against {100*b.mean():.2f}%, paired {100*d.mean():+.2f} +- {100*d.std(ddof=1)/np.sqrt(n):.2f} ({int((d>0).sum())} gained, {int((d<0).sum())} lost)")
