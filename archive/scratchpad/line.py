# chain.py: the chain of large tiles in the traced games from 31744 (f94 at 3-ply): when does it break, who breaks it, what follows
import numpy as np, sys
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
b=np.fromfile(S+'/trace31744.bin',dtype=np.uint64)
z=np.where(b==0)[0]; starts=np.concatenate([[0],z[:-1]+1]); ends=z
def cells(x): x=int(x); return [(x>>(4*i))&15 for i in range(16)]
def line(l):
    t=[v for v in l if v]; o=[]; i=0
    while i<len(t):
        if i+1<len(t) and t[i]==t[i+1]: o.append(t[i]+1); i+=2
        else: o.append(t[i]); i+=1
    return o+[0]*(len(l)-len(o))
def move(c,d):
    o=[0]*16
    for k in range(4):
        idx=[4*k+j for j in range(4)] if d<2 else [4*j+k for j in range(4)]
        if d in (1,3): idx=idx[::-1]
        for i,v in zip(idx,line([c[i] for i in idx])): o[i]=v
    return o
def fmt(c): return ' / '.join(' '.join('%2s'%('.' if v==0 else v) for v in c[4*r:4*r+4]) for r in range(4))
def adj(i,j): return abs(i//4-j//4)+abs(i%4-j%4)==1
def chain_len(c):
    # number of tiles 14,13,... that form a path of neighbours, each value present exactly once
    n=0; prev=None
    for v in range(14,0,-1):
        if c.count(v)!=1: break
        p=c.index(v)
        if prev is not None and not adj(prev,p): break
        n+=1; prev=p
    return n
LINES=[[0,1,2,3],[12,13,14,15],[0,4,8,12],[3,7,11,15]]
def topline(c):
    # 1 when 14 13 12 11 fill one edge line in order (either direction)
    for L in LINES:
        v=[c[i] for i in L]
        if v==[14,13,12,11] or v==[11,12,13,14]: return 1
    return 0
def tsum(c): return sum(1<<v for v in c if v)
def need(c):
    # tiles 14.. down that the tile sum says must exist as single tiles: the binary digits of the sum from the top
    s=tsum(c); n=0
    for v in range(14,0,-1):
        if s>=(1<<v) and c.count(v)==1: n+=1; s-=1<<v
        else: break
    return n
stats=dict(won=[0,0],lost=[0,0]); first_break=[]; rec=[]; examples=[]
for s,e in zip(starts,ends):
    s=int(s); e=int(e); cs=[cells(b[i]) for i in range(s,e)]; won=cs[-1].count(14)>=2
    broke=None
    for t,c in enumerate(cs):
        if cs[-1].count(14)>=2 and t==len(cs)-1: break
        if need(c)>=4 and not topline(c):       # the four largest are single tiles and do not fill an edge line in order
            broke=t; break
    k='won' if won else 'lost'; stats[k][0]+=1
    if broke is not None:
        stats[k][1]+=1; first_break.append((won,len(cs)-broke,tsum(cs[broke])))
        # who broke it: the move from broke-1 to broke; was there a legal move that kept the chain?
        if broke>0:
            c0=cs[broke-1]; keep=0; legal=0
            for d in range(4):
                a=move(c0,d)
                if a==c0: continue
                legal+=1
                if topline(a): keep+=1
            rec.append((won,legal,keep,tsum(c0)))
            if len(examples)<400: examples.append((won,legal,keep,c0,cs[broke],len(cs)-broke))
print('games',stats)
for k in ('won','lost'):
    n,br=stats[k]; print(f"  {k}: {n} games, the line of the four largest tiles broke in {br} ({100*br/n:.1f}%)")
fb=np.array(first_break,dtype=float); rc=np.array([(w,l,k,t) for w,l,k,t in rec],dtype=float)
nb=len(fb); print(f"after a break: {int((fb[:,0]==0).sum())} of {nb} games lost ({100*(fb[:,0]==0).mean():.1f}%); without a break: {stats['lost'][0]-stats['lost'][1]} of {stats['won'][0]+stats['lost'][0]-nb} lost ({100*(stats['lost'][0]-stats['lost'][1])/(stats['won'][0]+stats['lost'][0]-nb):.1f}%)")
print("moves from the break to the end of the game (lost games): median %.0f, quartiles %.0f %.0f"%tuple(np.percentile(fb[fb[:,0]==0,1],[50,25,75])))
print("tile sum at the break: quartiles",np.percentile(fb[:,2],[10,25,50,75,90]))
forced=(rc[:,2]==0); print(f"the breaking move: forced (no legal move kept the chain) in {int(forced.sum())} of {len(rc)} ({100*forced.mean():.1f}%); chosen although another move kept it: {int((~forced).sum())}")
for nm,m in (('forced',forced),('chosen',~forced)):
    if m.sum(): print(f"   {nm}: lost {100*(rc[m,0]==0).mean():.1f}% of {int(m.sum())} games; legal moves at that board: mean {rc[m,1].mean():.2f}")
import random; random.seed(int(sys.argv[1]) if len(sys.argv)>1 else 1)
for won,legal,keep,c0,c1,left in random.sample(examples,min(int(sys.argv[2]) if len(sys.argv)>2 else 10,len(examples))):
    print(f"{'won ' if won else 'LOST'} legal {legal} keeping {keep}, {left} moves before the end, sum {tsum(c0)}"); print('   ',fmt(c0)); print('  ->',fmt(c1))
