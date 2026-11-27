#!/usr/bin/env python3
"""runs/tbdeaths.py TRACE LUCKFILE SPEC...: for the lost games of a traced run with frames (luck --tb --trace), where
the last boards were: inside a frame (and which), or outside. Also the share of all boards inside a frame."""
import sys, struct, collections
trace, luck, specs = sys.argv[1], sys.argv[2], sys.argv[3:]
data=open(trace,'rb').read(); words=struct.unpack('<%dQ'%(len(data)//8),data)
games=[]; cur=[]
for w in words:
    if w==0: games.append(cur); cur=[]
    else: cur.append(w)
rows=[l.split() for l in open(luck) if l.strip() and l[0].isdigit()]; won=[int(r[0]) for r in rows]; assert len(won)==len(games)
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
frames=[]
for s in specs:
    L=open(s).read().split('\n'); g=int(L[0]); kept=set(int(x.split()[1],16) for x in L[2:] if x.strip()); frames.append((s.split('/')[-1][:-4],g,kept,len(L[1].split())))
cache={}
def where(b):
    r=cache.get(b)
    if r is not None: return r
    r='outside'
    for name,g,kept,k in frames:
        big=[((b>>(4*i))&15,i) for i in range(16) if ((b>>(4*i))&15)>=g]
        if len(big)!=k: continue
        for p in perms:
            x=0
            for e,i in big: x|=e<<(4*p[i])
            if x in kept: r=name; break
        if r!='outside': break
    cache[b]=r; return r
tot=collections.Counter(); last=collections.Counter(); run=collections.Counter(); n=0
for gi,g in enumerate(games):
    ws=[where(b) for b in g]
    for w in ws: tot['in' if w!='outside' else 'out']+=1
    if won[gi] or not ws: continue
    n+=1; last[ws[-1]]+=1
    # how long had the game been outside (or inside) when it died
    k=1
    while k<len(ws) and (ws[-k-1]=='outside')==(ws[-1]=='outside'): k+=1
    run[('outside' if ws[-1]=='outside' else 'inside', min(k,64)//8)]+=1
print('%d games, %d lost | boards inside a frame: %.1f%%'%(len(games),n,100*tot['in']/(tot['in']+tot['out'])))
for w,c in last.most_common(): print('   last board to move %-34s %4d deaths (%.1f%%)'%(w,c,100*c/n))
for side in ('inside','outside'):
    print('   died %s after a stretch of 0-7, 8-15, ... 56-63, 64+ boards on that side:'%side,[run[(side,i)] for i in range(9)])
