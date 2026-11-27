# lastreg.py VALS...: the exact regret of the LAST move of every lost game (the move is recomputed with mvals)
import sys
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
def load(f):
    d={}
    for l in open(f):
        p=l.split(); d[int(p[0],16)]=(float(p[1]),[float(x) for x in p[2:6]],int(p[6]))
    return d
def cells(x): return [(x>>(4*i))&15 for i in range(16)]
def pack(c): return sum(v<<(4*i) for i,v in enumerate(c))
def turn(c,s):
    o=[0]*16
    for r in range(4):
        for q in range(4):
            r2,c2=(q,r) if s&4 else (r,q)
            if s&1: c2=3-c2
            if s&2: r2=3-r2
            o[4*r2+c2]=c[4*r+q]
    return o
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
def parse(s): return [0 if t=='.' else int(t) for t in s.replace('/',' ').split()]
# the player's move on every last board
games=[]; cur=None
for l in open(S+'/lastmoves.txt'):
    if l.startswith('board'): cur=[parse(l[5:]),[]]; games.append(cur)
    else:
        sc=float(l.split('3-ply')[1].split()[0]); aft=parse(l.split('after')[1]); cur[1].append((sc,aft))
def tsum(c): return sum(1<<v for v in c if v)
NAME='LRUD'
for f in sys.argv[1:]:
    V=load(f); n=0; tot=0.0; big=[]; inside=0
    for c0,mv in games:
        k=pack(c0)
        if k not in V or not mv: continue
        inside+=1; v,m,sy=V[k]; c=turn(c0,sy); aft=turn(max(mv)[1],sy)
        pl=[d for d in range(4) if move(c,d)==aft]
        if not pl: continue
        pl=pl[0]; r=v-m[pl]; n+=1; tot+=r
        if r>0.05: big.append((r,v,m,pl,c))
    print(f"{f.split('/')[-1]}: {inside} last boards in the table, value before the last move: regret of the last move summed {tot:.1f} wins over {n} deaths, {len(big)} deaths with a last-move regret above 0.05 (sum {sum(x[0] for x in big):.1f})")
    big.sort(key=lambda x:-x[0])
    for r,v,m,pl,c in big[:int(8)]:
        be=max(range(4),key=lambda i:m[i]); print(f"   regret {r:.3f}: played {NAME[pl]} {m[pl]:.3f}, best {NAME[be]} {m[be]:.3f}  sum {tsum(c)}  {fmt(c)}")
