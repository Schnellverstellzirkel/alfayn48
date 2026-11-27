# g.py: game access for the 32512 arrival study (base traces, seeds 1 to 3). board(k), after(k), move name, python moves.
import numpy as np
TR='/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_{}'
_cache={}
def games(seed):
    if seed not in _cache:
        d=np.fromfile(TR.format(seed)+'.tr','<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
        won=[l.startswith('1') for l in open(TR.format(seed)+'.out')]
        _cache[seed]=(d,st,z,won)
    return _cache[seed]
def game(seed,gi):
    d,st,z,won=games(seed); a,e=st[gi],z[gi]; return [int(x) for x in d[a:e:2]],[int(x) for x in d[a+1:e:2]],won[gi]
def cells(b): return [(b>>(4*i))&15 for i in range(16)]
def pack(c): return sum(v<<(4*i) for i,v in enumerate(c))
def _left(row):
    t=[v for v in row if v]; o=[]; i=0
    while i<len(t):
        if i+1<len(t) and t[i]==t[i+1]: o.append(t[i]+1); i+=2
        else: o.append(t[i]); i+=1
    return o+[0]*(4-len(o))
NAMES='LRUD'
def mv(b,d):
    c=cells(b); g=[c[4*r:4*r+4] for r in range(4)]
    if d==0: g=[_left(r) for r in g]
    elif d==1: g=[_left(r[::-1])[::-1] for r in g]
    else:
        t=[list(x) for x in zip(*g)]
        t=[_left(r) for r in t] if d==2 else [_left(r[::-1])[::-1] for r in t]
        g=[list(x) for x in zip(*t)]
    return pack(sum(g,[]))
def legal(b): return [d for d in range(4) if mv(b,d)!=b]
def which(b,a):
    for d in range(4):
        if mv(b,d)==a: return NAMES[d]
    return '?'
def tsum(b): return sum(1<<v for v in cells(b) if v)
def grid(b):
    c=cells(b); return ' / '.join(' '.join(f"{1<<v if v else '.'}" for v in c[4*r:4*r+4]) for r in range(4))
def rows(b):
    c=cells(b); return [' '.join(f"{(1<<v) if v else '.':>5}" for v in c[4*r:4*r+4]) for r in range(4)]
LINES=[]   # the 8 wall lines: (corner, next, next, slot) cells
for r0,dr,c0,dc in ((0,0,0,1),(0,0,3,-1),(3,0,0,1),(3,0,3,-1)):
    LINES.append(tuple(4*r0+c0+dc*i for i in range(4)))
for c0,r0,dr in ((0,0,1),(0,3,-1),(3,0,1),(3,3,-1)):
    LINES.append(tuple(4*(r0+dr*i)+c0 for i in range(4)))
def wall(b):
    """the wall line (4 cells) holding 16384 8192 4096 from its corner, or None"""
    c=cells(b)
    for L in LINES:
        if c[L[0]]==14 and c[L[1]]==13 and c[L[2]]==12: return L
    return None
