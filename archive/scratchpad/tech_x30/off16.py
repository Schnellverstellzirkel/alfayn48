import numpy as np, glob, collections, sys
sys.path.insert(0, sys.argv[1]); from lib import SY
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
def show(b): return ' / '.join(' '.join(f'{x:2d}' if x else ' .' for x in b[r*4:r*4+4]) for r in range(4))
def canon(b):
    best=None
    for p in SY:
        q=b[p]; k=tuple(int(x) for x in q)
        if q[0]==b.max() and (best is None or k>best): best=k
    return list(best) if best else [int(x) for x in b]
cat=collections.defaultdict(lambda:[0,0]); ex=collections.defaultdict(list); first=collections.defaultdict(lambda:[0,0])
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')):
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a,e in zip(st,z):
        g=d[a:e]
        if len(g)<6: continue
        c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
        if s[0]!=s[1] or s[0]>64: continue
        B=c[0::2]; sB=s[0::2]; k=np.flatnonzero(sB>=16384)
        if len(k)==0: continue
        i0=int(k[0]); b=canon(B[i0]); won=bool(c.max()>=15); died=(not won) and c.max()<14 or (not won and s.max()<16700)
        std = b[:8]==[13,12,11,10,6,7,8,9]
        if b[0]==14: key='16384 already made'
        elif std: key='standard frame'
        elif b[0]==13 and b[1:4]==[12,11,10]: key='row 0 = 13 12 11 10, row 1 other'
        elif b[0]==13 and b[1:3]==[12,11]: key='row 0 = 13 12 11 x'
        elif b[0]==13 and b[1]==12: key='row 0 = 13 12 x x'
        elif b[0]==13: key='8192 in corner, 4096 not next'
        else: key='8192 not in a corner'
        cat[key][int(died)]+=1
        if died and len(ex[key])<3: ex[key].append(show(b))
        # first board in the 8192 era where the 8192 is not in a corner
        j=np.flatnonzero((c[0::2].max(1)==13))
        if len(j):
            bad=[t for t in j if B[t].argmax() not in (0,3,12,15)]
            first['8192 left the corner' if bad else '8192 stayed in a corner'][int(died)]+=1
for k,(a,b) in sorted(cat.items(), key=lambda x:-sum(x[1])): print(f"{k}: n {a+b}, died near the build {b} ({100*b/(a+b):.1f}%)", ' | '.join(ex[k][:2]))
for k,(a,b) in first.items(): print(f"{k}: n {a+b}, died {b} ({100*b/(a+b):.1f}%)")
