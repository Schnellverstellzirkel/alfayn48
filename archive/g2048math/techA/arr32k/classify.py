# classify.py: shapes of the 32512 arrivals (arrivals.txt). Oriented so that the 16384 sits at r0c0 and the 4096 follows the
# 8192 along row 0 or column 0 (rows/columns swapped so the wall line is row 0). Classes:
#   line  = row 0 is 16384 8192 4096 2048
#   2048 out = row 0 starts 16384 8192 4096, the 2048 elsewhere (where; what sits at r0c3)
#   other = anything else
# Second row (r1, read from c0): the chain tiles 1024 512 256 present or absent, in order or not.
import numpy as np, sys
from collections import defaultdict
def cells(h): h=int(h,16); return [(h>>(4*i))&15 for i in range(16)]
def tr(c,k):
    g=[c[4*r:4*r+4] for r in range(4)]
    if k&1: g=[row[::-1] for row in g]
    if k&2: g=g[::-1]
    if k&4: g=[list(x) for x in zip(*g)]
    return sum(g,[])
def orient(c):
    for k in range(8):
        d=tr(c,k)
        if d[0]==14 and d[1]==13 and d[2]==12: return d
    for k in range(8):
        d=tr(c,k)
        if d[0]==14 and d[1]==13: return d
    for k in range(8):
        d=tr(c,k)
        if d[0]==14: return d
    return c
def cls(c):
    d=orient(c)
    if d[:4]==[14,13,12,11]: wall='line'
    elif d[:3]==[14,13,12]: wall=f"2048 at r{d.index(11)//4}c{d.index(11)%4}, r0c3={1<<d[3] if d[3] else 0}"
    else: wall='walls broken'
    r1=d[4:8]
    has={v:(v in d) for v in (10,9,8)}
    if wall=='line' or wall.startswith('2048'):
        if r1[0]==10 and r1[1]==9 and r1[2]==8: sec='r1 1024 512 256'
        elif r1[0]==10 and r1[1]==9: sec='r1 1024 512, '+('256 elsewhere' if has[8] else 'no 256')
        elif r1[0]==10: sec='r1 1024, '+('512 elsewhere' if has[9] else 'no 512')
        else: sec='1024 not at r1c0' if has[10] else 'no 1024'
    else: sec='-'
    return wall,sec,d
if __name__=='__main__':
    A=[l.split() for l in open('arrivals.txt')]
    T=defaultdict(list)
    for x in A:
        w,s,_=cls(cells(x[5])); T[(w,s)].append((float(x[3]),int(x[2])))
    n=len(A); print(n,'arrivals')
    for k,v in sorted(T.items(),key=lambda x:-len(x[1])):
        if len(v)<5: continue
        print(f"  {k[0]:32s} | {k[1]:28s}: {len(v):5d} ({len(v)/n:.3f}), value {np.mean([a for a,_ in v]):.4f}, win {np.mean([b for _,b in v]):.3f}, value lost to 0.8674: {sum(0.8674-a for a,_ in v)/n*100:.3f} points")
