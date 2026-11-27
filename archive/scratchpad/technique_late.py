# technique.py TRACE NAME: how a player plays the last stage, in board terms (canonical frame: 16384 top-left, 8192 to its right)
import numpy as np, sys, collections
b=np.fromfile(sys.argv[1],dtype=np.uint64); name=sys.argv[2]; maxg=int(sys.argv[3]) if len(sys.argv)>3 else 1500
z=np.where(b==0)[0]; starts=np.concatenate([[0],z[:-1]+1]); ends=z
def cells(x): x=int(x); return [(x>>(4*i))&15 for i in range(16)]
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
def frame(c):
    for s in range(8):
        t=turn(c,s)
        if t[0]==14 and t[1]==13: return s
    return None
def building(c):
    for v in range(14,0,-1):
        if c.count(v)!=1: return v
    return 0
def adj(i,j): return abs(i//4-j//4)+abs(i%4-j%4)==1
def has_pair(c):
    for i in range(16):
        if c[i]==0 or c[i]>=10: continue
        if i%4<3 and c[i+1]==c[i]: return True
        if i<12 and c[i+4]==c[i]: return True
    return False
def npairs(c): return sum(1 for i in range(16) if c[i] and ((i%4<3 and c[i+1]==c[i]) or (i<12 and c[i+4]==c[i])))
NAME='LRUD'; R=collections.defaultdict(lambda: collections.Counter()); made=collections.defaultdict(lambda: collections.Counter())
games=0
for s,e in zip(starts,ends):
    if games>=maxg: break
    games+=1; s=int(s); e=int(e); cs=[cells(b[i]) for i in range(s,e)]
    for t in range(len(cs)-1):
        c=cs[t]; fr=frame(c); rung=building(c); r=R[rung]; r['boards']+=1
        if fr is None: r['no frame']+=1; continue
        c=turn(c,fr); nx=turn(cs[t+1],fr); played=None
        for d in range(4):
            a=move(c,d)
            if a==c: continue
            diff=[j for j in range(16) if a[j]!=nx[j]]
            if len(diff)==1 and a[diff[0]]==0 and nx[diff[0]] in (1,2): played=d; break
        if played is None: continue
        r['moves']+=1; r[NAME[played]]+=1; r['empty']+=c.count(0)
        a=move(c,played)
        if c[2]==12 and c[3]==11:
            r['top row whole']+=1
            if any(a[i]!=c[i] for i in range(4)): r['breaks the top row']+=1
            if 10 in c and c.count(10)==1:
                p=c.index(10); r['1024 under 16384 (parallel)' if p==4 else '1024 under 2048 (snake)' if p==7 else '1024 elsewhere']+=1
                # second row moved?
                if p in (4,7) and any(a[i]!=c[i] and c[i]>=7 for i in range(4,8)): r['shifts a chain tile of the second row']+=1
        if has_pair(c):
            r['could merge']+=1
            if npairs(a)<npairs(c) or sum(1 for v in a if v)<sum(1 for v in c if v): r['merged']+=1
        legal=[d for d in range(4) if move(c,d)!=c]; r['legal moves']+=len(legal)
        if len(legal)==1: r['forced (one legal move)']+=1
        # the tile of this rung appears: where, and is it next to the chain tile above it
        if nx.count(rung)==1 and c.count(rung)==0 and rung>=6:
            p=nx.index(rung); up=nx.index(rung+1) if nx.count(rung+1)==1 else None
            made[rung][(p//4,p%4)]+=1; made[rung]['next to the tile above' if up is not None and adj(p,up) else 'not next to it']+=1
print(f"=== {name}: {games} games")
for rung in (7,6,5,4):
    r=R[rung]; m=max(r['moves'],1)
    print(f"-- while building the {1<<rung}: {r['moves']} moves; left {100*r['L']/m:.0f}%, right {100*r['R']/m:.0f}%, up {100*r['U']/m:.0f}%, down {100*r['D']/m:.0f}%; empty cells {r['empty']/m:.2f}; legal moves {r['legal moves']/m:.2f}; forced {100*r['forced (one legal move)']/m:.2f}%")
    tw=max(r['top row whole'],1)
    print(f"   top row whole on {100*r['top row whole']/m:.1f}% of the boards; a move breaks it {1000*r['breaks the top row']/tw:.1f} times per 1000 moves; 1024: parallel {100*r['1024 under 16384 (parallel)']/tw:.0f}%, snake {100*r['1024 under 2048 (snake)']/tw:.0f}%, elsewhere {100*r['1024 elsewhere']/tw:.0f}%; a move shifts the second row {1000*r['shifts a chain tile of the second row']/tw:.1f} per 1000")
    print(f"   when two equal small tiles touch, the move merges {100*r['merged']/max(r['could merge'],1):.0f}% of the time ({100*r['could merge']/m:.0f}% of the boards have such a pair)")
    mm=made[rung]; tot=mm['next to the tile above']+mm['not next to it']
    if tot:
        top=sorted([(v,k) for k,v in mm.items() if isinstance(k,tuple)],reverse=True)[:4]
        print(f"   the {1<<rung} is made next to the {1<<(rung+1)} in {100*mm['next to the tile above']/tot:.0f}% of {tot} cases; cells (row, column): "+", ".join(f"{k} {100*v/tot:.0f}%" for v,k in top))
