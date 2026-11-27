# gaps.py: decisions of our lost root games where our move is fully held in free12 round 0, against the best fully held move.
# Writes gaps.txt (gap > 0.001): gap gid moves_to_death ours best V_L(ours) V_L(best) frame rel(ours) rel(best) board
# frame: 'line' = 16384 8192 4096 2048 on one edge line, else 'broken'; rel = move relative to the wall edge: in (toward), out
# (away), along.
import re, sys
from collections import defaultdict, Counter
board={}
for l in open('probe_late.txt'):
    if l.startswith('#'): continue
    g,m,mv,af,b=l.split(); board[(g,m)]=b
D=defaultdict(dict)
for l in open('r0.txt'):
    if not l.startswith('probe '): continue
    g,m,mv,af,vl,vu,h=re.match(r'probe (\S+) (\S+) (\S+) ([0-9a-f]+): V_L ([\d.]+) V_U ([\d.]+) held ([\d.]+)',l).groups(); D[(g,m)][mv]=(float(vl),float(vu),float(h))
def cells(h): h=int(h,16); return [(h>>(4*i))&15 for i in range(16)]
def frame(c):
    pos=[c.index(v) for v in (14,13,12,11)]; rs={p//4 for p in pos}; cs={p%4 for p in pos}
    if len(rs)==1 and list(rs)[0] in (0,3): return 'line', ('U' if list(rs)[0]==0 else 'D')
    if len(cs)==1 and list(cs)[0] in (0,3): return 'line', ('L' if list(cs)[0]==0 else 'R')
    return 'broken', None
opp={'U':'D','D':'U','L':'R','R':'L'}
def rel(m,t):
    if t is None: return m
    return 'in' if m==t else 'out' if m==opp[t] else 'along'
out=open('gaps.txt','w'); C=Counter()
for (g,m),mv in D.items():
    o=[k for k in mv if k.endswith('*')][0]
    if mv[o][2]<0.999: continue
    hm={k:v for k,v in mv.items() if v[2]>=0.999}; best=max(hm,key=lambda k:hm[k][0]); gap=hm[best][0]-mv[o][0]
    if gap<=0.001: continue
    c=cells(board[(g,m)]); fr,t=frame(c)
    C[(fr,rel(o[0],t),rel(best[0],t),gap>0.01)]+=1
    out.write(f"{gap:.4f} {g} {m} {o[0]} {best[0]} {mv[o][0]:.4f} {hm[best][0]:.4f} {fr} {rel(o[0],t)} {rel(best[0],t)} {board[(g,m)]}\n")
for k,v in sorted(C.items(),key=lambda x:-x[1]): print(k,v)
