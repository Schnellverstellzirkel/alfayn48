# bands.py: where each table answers (dispatcher emulation, disp.py): share of boards by tile-sum band, and the wall tiles
# (the n largest, as values) most often seen when it answers. Input: the disp.txt files (game k table) and their traces.
import sys, numpy as np
from collections import Counter, defaultdict
BANDS=[0,8192,16384,24576,28672,30720,31744,32256,32768,99999]
NW={'4442f_2048':3,'free12_2048':4,'free11_512':5,'free11_2048':5}
def run(txt,traces):
    A={}
    for l in open(txt):
        g,k,t=l.split(); A[(int(g),int(k))]=t
    H=defaultdict(Counter); WT=defaultdict(Counter); tot=Counter(); gid=0
    for tf in traces:
        d=np.fromfile(tf,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
        for a0,e0 in zip(st,z):
            G=d[a0:e0][0::2]
            for k in range(len(G)):
                c=[(int(G[k])>>(4*i))&15 for i in range(16)]; s=sum(1<<v for v in c if v)
                b=next(i for i in range(len(BANDS)-1) if BANDS[i]<=s<BANDS[i+1]); tot[b]+=1
                t=A.get((gid,k))
                H[b][t or 'search']+=1
                if t: WT[t][' '.join(str(1<<v) for v in sorted(c,reverse=True)[:NW[t]])]+=1
            gid+=1
    print(txt)
    for b in sorted(tot):
        print(f"  sum {BANDS[b]:5d}-{BANDS[b+1]:5d}: {tot[b]:8d} boards ({tot[b]/sum(tot.values()):.3f}); ",
              ', '.join(f"{t} {n/tot[b]:.3f}" for t,n in H[b].most_common()))
    for t in WT: print("  walls when",t,"answers:",[(w,round(n/sum(WT[t].values()),3)) for w,n in WT[t].most_common(6)])
run('rerd_disp.txt',['rerd_0.trace','rerd_1.trace'])
run('reree_disp.txt',['reree_0.trace','reree_1.trace','reree_2.trace','reree_3.trace'])
