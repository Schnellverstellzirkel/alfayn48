# probe_notab.py PROBE.txt: uni6x frame values of the no-table full boards (low and top paths) against the played move.
import sys, numpy as np, collections
from g import *
from arr_sym import fsym
F=lambda b,k: int(fsym(np.uint64(b),k))
def mapped(b,vals,tn):
    bt=F(b,tn); out={}
    for d in legal(b):
        at=F(mv(b,d),tn); m=[dd for dd in range(4) if mv(bt,dd)==at and mv(bt,dd)!=bt]
        if len(m)!=1: return None
        out[d]=vals[m[0]]
    return out
P={}
for l in open(sys.argv[1]):
    p=l.split(); P[int(p[0],16)]=(float(p[1]),[float(x) for x in p[2:6]],int(p[6]))
for fn in ('path_low_notab.txt','path_top_notab.txt'):
    C=collections.Counter(); ex=[]
    for l in open(fn):
        g,hx,s,m=l.split(); b=int(hx,16)
        if b not in P: C['not located']+=1; continue
        v,vals,tn=P[b]; mm=mapped(b,vals,tn)
        if mm is None: C['map failed']+=1; continue
        d=NAMES.index(m); best=max(mm.values()); vp=mm[d]
        if best<=0: C['value 0 (all moves 0 in the frame)']+=1
        elif best-vp<=2e-4: C['played move within 2e-4 of the best']+=1
        else: C['played move under the best by more than 2e-4']+=1; ex.append((g,s,m,round(vp,5),{NAMES[k]:round(x,5) for k,x in mm.items()}))
    print('==',fn, dict(C))
    for e in ex[:10]: print('   ',e)
