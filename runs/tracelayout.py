#!/usr/bin/env python3
"""runs/tracelayout.py TRACE [LUCKFILE]: where the chain tiles sit in real games (trace from `luck --trace`).
For each level G (blocks = tiles 2^G and above, pairwise distinct): share of boards whose four largest tiles fill one
edge line in order (after one of the 8 symmetries), and the layouts of the other blocks. With LUCKFILE (same games,
same order) the shares are split by won and lost games."""
import sys, struct, collections
data=open(sys.argv[1],'rb').read(); words=struct.unpack('<%dQ'%(len(data)//8),data)
games=[]; cur=[]
for w in words:
    if w==0: games.append(cur); cur=[]
    else: cur.append(w)
won=None
if len(sys.argv)>2:
    rows=[l.split() for l in open(sys.argv[2]) if l.strip() and l[0].isdigit()]; won=[int(r[0]) for r in rows]; assert len(won)==len(games)
perms=[]
for t in range(8):
    p=[0]*16
    for r in range(4):
        for c in range(4):
            a,b=r,c
            if t&1: a,b=b,a
            if t&2: b=3-b
            if t&4: a=3-a
            p[4*r+c]=4*a+b
    perms.append(p)
def cells(b): return [(b>>(4*i))&15 for i in range(16)]
def orient(cs):
    """the board turned so that the four largest tiles are cells 0..3 in decreasing order, or None"""
    top=sorted(cs,reverse=True)[:4]
    for p in perms:
        o=[0]*16
        for i in range(16): o[p[i]]=cs[i]
        if o[:4]==top: return o
    return None
for G in (8,9,7):
    tot=0; intact=0; lay=collections.Counter(); bygame=[0,0,0,0]  # won intact, won total, lost intact, lost total
    broken_games=[0,0]
    for gi,g in enumerate(games):
        gb=False
        for b in g:
            cs=cells(b); big=[e for e in cs if e>=G]
            if len(big)<5 or len(set(big))!=len(big): continue
            tot+=1; o=orient(cs)
            if won is not None: bygame[1 if won[gi] else 3]+=1
            if o is None: gb=True; continue
            intact+=1
            if won is not None: bygame[0 if won[gi] else 2]+=1
            rest=tuple(i for i in range(4,16) if o[i]>=G)
            # is the rest in snake order (row 1 right to left, row 2 left to right, ...)?
            lay[(len(big),rest)]+=1
        if won is not None and gb: broken_games[0 if won[gi] else 1]+=1
    print('level %d (blocks = distinct tiles of %d and above): %d boards, top line intact on %.2f%%'%(G,1<<G,tot,100*intact/max(tot,1)))
    if won is not None:
        print('   won games: intact on %.2f%% of their boards | lost games: %.2f%% | games with a broken top line at least once: %d won, %d lost'%(100*bygame[0]/max(bygame[1],1),100*bygame[2]/max(bygame[3],1),broken_games[0],broken_games[1]))
    for k in sorted(set(x[0] for x in lay)):
        items=[(n,r) for (kk,r),n in lay.items() if kk==k]; items.sort(reverse=True); s=sum(n for n,_ in items)
        cum=0; line=[]
        for n,r in items[:12]: cum+=n; line.append('%s %.1f%%'%(','.join(map(str,r)),100*n/s))
        need=0; c2=0
        for n,r in items:
            c2+=n; need+=1
            if c2>=0.999*s: break
        print('   %d blocks: %d boards, %d layouts of the lower blocks, %d layouts hold 99.9%% | most used (cells): %s'%(k,s,len(items),need,' | '.join(line)))
