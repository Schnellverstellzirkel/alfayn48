#!/usr/bin/env python3
"""runs/breaks.py TRACE LUCKFILE: when does the top line break (trace from `luck --trace`, same games as LUCKFILE)?
Top line = the four largest tiles on one edge line in order. A break = intact on one board, not intact on the next.
For each break: how many legal moves the board had, how many of them keep the top line, and the fate of the game."""
import sys, struct, collections
data=open(sys.argv[1],'rb').read(); words=struct.unpack('<%dQ'%(len(data)//8),data)
games=[]; cur=[]
for w in words:
    if w==0: games.append(cur); cur=[]
    else: cur.append(w)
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
def intact(cs):
    top=sorted(cs,reverse=True)[:4]
    if len(set(top))<4: return None            # two equal big tiles: a cascade is under way
    for p in perms:
        if all(cs[p.index(i)]==top[i] for i in range(4)): return True
    return False
def slide(line):
    t=[x for x in line if x]; o=[]; i=0
    while i<len(t):
        if i+1<len(t) and t[i]==t[i+1]: o.append(t[i]+1); i+=2
        else: o.append(t[i]); i+=1
    return o+[0]*(4-len(o))
def move(cs,d):
    o=cs[:]
    for i in range(4):
        idx=[4*i+c for c in range(4)] if d==0 else [4*i+3-c for c in range(4)] if d==1 else [4*r+i for r in range(4)] if d==2 else [4*(3-r)+i for r in range(4)]
        new=slide([cs[j] for j in idx])
        for j,v in zip(idx,new): o[j]=v
    return o
ev=collections.Counter(); per=collections.Counter(); nb=0; gb=[0,0]; life=[]
for gi,g in enumerate(games):
    state=None; k=0; t0=None
    for t in range(len(g)-1):
        cs=cells(g[t]); a=intact(cs)
        if a is None: continue
        if a is True:
            n=cells(g[t+1]); b=intact(n)
            if b is False:
                legal=[d for d in range(4) if move(cs,d)!=cs]
                keep=[d for d in legal if intact(move(cs,d)) in (True,None)]
                ev[(len(legal),len(keep),won[gi])]+=1; k+=1; nb+=1; t0=t
        if a is True and t0 is not None and state is False: life.append(t-t0); t0=None
        state=a
    per[(min(k,6),won[gi])]+=1
tot=sum(ev.values())
print('%d games, %d breaks of the top line'%(len(games),nb))
forced=sum(n for (l,k,w),n in ev.items() if k==0); print('forced (no legal move keeps the top line): %d (%.1f%%) | chosen while a keeping move existed: %d (%.1f%%)'%(forced,100*forced/tot,tot-forced,100*(tot-forced)/tot))
for w in (1,0):
    f=sum(n for (l,k,ww),n in ev.items() if k==0 and ww==w); c=sum(n for (l,k,ww),n in ev.items() if k>0 and ww==w)
    print('  in %s games: %d forced, %d chosen'%('won' if w else 'lost',f,c))
print('breaks per game (0..6+): won',[per[(i,1)] for i in range(7)],'lost',[per[(i,0)] for i in range(7)])
for i in range(7):
    a,b=per[(i,1)],per[(i,0)]
    if a+b: print('   %d breaks: %4d games, %.1f%% won'%(i,a+b,100*a/(a+b)))
if life:
    life.sort(); print('boards until the top line is intact again: median %d, 90%% %d, mean %.1f (%d repairs)'%(life[len(life)//2],life[int(len(life)*0.9)],sum(life)/len(life),len(life)))
