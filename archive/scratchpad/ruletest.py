# gambitmiss.py VALS: the network's games against the exact table, by gambit.
# A move is loud when it displaces a tile of 1024 or more; a gambit is named by which large tiles it displaces (frame: 14 in the
# corner, 13 next to it in the top row). Declined = the table's best move is loud and the network played a quiet move.
# Unsound = the network played loud and a quiet move was better. Regret in wins per 100 games.
import numpy as np, sys, collections, random
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
src=open(S+'/regret.py').read().split("NAME='LRUD'")[0].replace("G=int(sys.argv[1]); vals=sys.argv[2]; show=int(sys.argv[3]) if len(sys.argv)>3 else 0","vals=sys.argv[1]")
exec(src)
def frame(c):
    for s in range(8):
        t=turn(c,s)
        if t[0]==14 and t[1]==13: return s
    return None
def building(c):
    for v in range(14,0,-1):
        if c.count(v)!=1: return v
    return 0
def moved(c,a): return tuple(x for x in range(10,15) if c.count(x)==1 and a.count(x)==1 and c.index(x)!=a.index(x))
def name(c,a,fr,sy):
    # c, a in the table's turned frame; convert to the standard frame for the name
    inv=[q for q in range(8) if turn(turn([i for i in range(16)],sy),q)==[i for i in range(16)]][0]
    c0=turn(c,inv); a0=turn(a,inv); cc=turn(c0,fr); aa=turn(a0,fr); mv=moved(cc,aa)
    d=[k for k in range(4) if move(cc,k)==aa]; d='LRUD'[d[0]] if d else '?'
    std=cc[0:4]==[14,13,12,11]
    if not std: return 'top row already broken, '+d
    if mv==(10,) and d in 'LR': return 'second-row slide'
    if 14 in mv and len(mv)<=2 and d=='D': return 'corner drop (16384 leaves the corner)'
    if mv==(11,) and d=='D': return '2048 drop (far column)'
    if len(mv)>=4 and d=='D': return 'row drop (whole top row)'
    if d in 'LR' and 14 in mv: return 'top-row slide'
    return 'other '+d+' '+str(mv)

NB=[[j for j in (i-4,i+4,i-1 if i%4 else -1,i+1 if i%4<3 else -1) if 0<=j<16] for i in range(16)]
def merges(c,a): return [v for v in range(2,15) for _ in range(max(0,a.count(v)-c.count(v)))]
def adj(a,v):
    p=[i for i in range(16) if a[i]==v]; return len(p)==2 and p[1] in NB[p[0]]
def tail(a,rung):
    return a.index(rung+1) if a.count(rung+1)==1 else None
# each rule: (cc, list of (dir, afterstate) quiet legal, rung) -> set of dirs it forbids (when at least one move stays allowed)
def r_hole(cc,ql,rung):   # the only hole left must not touch the small end of the chain
    bad=set()
    for d,a in ql:
        t=tail(a,rung); e=[i for i in range(16) if a[i]==0]
        if t is not None and len(e)==1 and e[0] in NB[t]: bad.add(d)
    return bad
def r_hole2(cc,ql,rung):  # every hole left touches the small end of the chain (one or two holes)
    bad=set()
    for d,a in ql:
        t=tail(a,rung); e=[i for i in range(16) if a[i]==0]
        if t is not None and 1<=len(e)<=2 and all(x in NB[t] for x in e): bad.add(d)
    return bad
def r_finish(cc,ql,rung): # a merge that makes a twin of an existing tile must put it next to its twin when another move does
    good=set(); bad=set()
    for d,a in ql:
        for v in set(merges(cc,a)):
            if v>=4 and a.count(v)==2: (good if adj(a,v) else bad).add((d,v))
    out=set()
    for d,v in bad:
        if any(v2==v for d2,v2 in good): out.add(d)
    return out
def r_pair(cc,ql,rung):   # on a board left full, the move must leave a pair of equal tiles touching when another move does
    def haspair(a): return any(a[i] and a[j]==a[i] for i in range(16) for j in NB[i])
    full=[(d,a) for d,a in ql if a.count(0)<=1]
    if len(full)!=len(ql): return set()
    g=[d for d,a in ql if haspair(a)]
    return set(d for d,a in ql if d not in g) if g else set()
RULES=[('single hole next to the chain end',r_hole),('all holes (1 or 2) next to the chain end',r_hole2),('finish toward the twin',r_finish),('full board: leave a pair',r_pair)]
res={n:[0,0,0.0,0,0.0] for n,_ in RULES}; games=0
for s,e in zip(starts,ends):
    s=int(s); e=int(e); games+=1
    for i in range(s,e-1):
        k=int(b[i])
        if k not in V: continue
        v,m,sy=V[k]; c0=cells(k); fr=frame(c0)
        if fr is None: continue
        cc=turn(c0,fr)
        if cc[0:4]!=[14,13,12,11]: continue
        if sum(1<<x for x in cc if x)>=32764: continue
        c=turn(c0,sy); nx=turn(cells(b[i+1]),sy); played=None
        for d in range(4):
            a=move(c,d)
            if a==c: continue
            diff=[j for j in range(16) if a[j]!=nx[j]]
            if len(diff)==1 and a[diff[0]]==0 and nx[diff[0]] in (1,2) and (played is None or m[d]>m[played]): played=d
        if played is None: continue
        inv=[q for q in range(8) if turn(c,q)==c0][0]; rung=building(cc)
        ql=[]; pstd=None
        for d in range(4):
            a=move(c,d)
            if a==c or moved(c,a): continue
            ast=turn(turn(a,inv),fr); ql.append((d,ast))
        if played not in [d for d,_ in ql] or len(ql)<2: continue
        for n,f in RULES:
            bad=f(cc,ql,rung)
            if not bad or len(bad)==len(ql): continue
            R=res[n]; R[0]+=1
            if played in bad:
                # the rule overrules: the network's best allowed move is unknown offline, so two readings:
                allowed=[d for d,_ in ql if d not in bad]
                R[1]+=1; R[2]+=np.mean([m[d] for d in allowed])-m[played]; R[3]+=sum(1 for d in allowed if m[d]>m[played]+1e-9)>0; R[4]+=max(m[d] for d in allowed)-m[played]
print(games,'games')
for n,_ in RULES:
    f,o,g,w,gb=res[n]
    print(f"{n:42s} fires on {f:6d} boards; the network breaks it {o:5d} times; overruling gains {100*g/games:+.2f} wins per 100 games (mean allowed move), {100*gb/games:+.2f} (best allowed move); an allowed move is better in {100*w/max(o,1):.0f}%")
