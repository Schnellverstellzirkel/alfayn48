# deathrung.py TRACE...: for each traced game, the rung on which it died (the largest tile of the chain 16384..2 that is missing
# or doubled on the last board), and for each rung how the tile stood when it was made.
import sys, numpy as np, collections
def cells(x): x=int(x); return [(x>>(4*i))&15 for i in range(16)]
def building(c):
    for v in range(14,0,-1):
        if c.count(v)!=1: return v
    return 0
for f in sys.argv[1:]:
    b=np.fromfile(f,dtype=np.uint64); z=np.where(b==0)[0]; st=np.concatenate([[0],z[:-1]+1]); die=collections.Counter(); n=0; wins=0
    for s,e in zip(st,z):
        n+=1; c=cells(b[e-1])
        if c.count(14)>=2 or 15 in c: wins+=1; continue
        die[building(c)]+=1
    print(f.split('/')[-1],n,'games, won %.2f%%'%(100*wins/n),'| lost while building:',' '.join('%d: %.2f%%'%(1<<v,100*die[v]/n) for v in sorted(die,reverse=True)))
