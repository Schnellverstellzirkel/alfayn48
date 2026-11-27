# disagree.py VALS [N]: boards of the network's games where the exact table prefers another move by 0.01 or more:
# what the table's move does and what the network's move does, in board terms
import numpy as np, sys, collections, random
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
src=open(S+'/regret.py').read(); sys.argv=[sys.argv[0],'8',sys.argv[1]]+sys.argv[2:]
exec(src.split("NAME='LRUD'")[0].replace("show=int(sys.argv[3]) if len(sys.argv)>3 else 0","show=0"))
N=int(sys.argv[3]) if len(sys.argv)>3 else 0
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
def dist(i,j): return abs(i//4-j//4)+abs(i%4-j%4)
def npairs(c): return sum(1 for i in range(16) if c[i] and c[i]<10 and ((i%4<3 and c[i+1]==c[i]) or (i<12 and c[i+4]==c[i])))
def feats(c,a,rung):
    # c before, a after the move (no spawn). tail = the chain tile above the one being built
    f={}
    tail=a.index(rung+1) if a.count(rung+1)==1 else None
    small=[(v,i) for i,v in enumerate(a) if 0<v<=rung]
    f['merges']=sum(1 for v in c if v)-sum(1 for v in a if v)
    f['empty']=a.count(0)
    f['pairs in hand']=npairs(a)
    if tail is not None and small:
        w=max(v for v,_ in small); bi=[i for v,i in small if v==w]
        f['builder next to the chain end']=int(any(adj(i,tail) for i in bi))
        f['a smaller tile sits next to the chain end, the builder does not']=int((not any(adj(i,tail) for i in bi)) and any(adj(i,tail) for v,i in small if v<w))
        f['builder distance to the chain end']=min(dist(i,tail) for i in bi)
        f['free cell next to the chain end']=int(any(a[j]==0 and adj(j,tail) for j in range(16)))
    f['moves a chain tile']=int(any(v>rung and c.count(v)==1 and a.count(v)==1 and a.index(v)!=c.index(v) for v in range(rung+1,15)))
    f['makes the chain tile']=int(a.count(rung)==1 and c.count(rung)==0) if rung<10 else 0
    return f
NAMEC=['left (toward the 16384 corner)','right','up (toward the top row)','down']
seen=set()
tot=collections.defaultdict(lambda: [collections.Counter(),collections.Counter(),0,0.0]); dirs=collections.defaultdict(lambda: [collections.Counter(),collections.Counter()]); ex=collections.defaultdict(list)
for s,e in zip(starts,ends):
    s=int(s); e=int(e)
    for i in range(s,e-1):
        k=int(b[i])
        if k not in V: continue
        v,m,sy=V[k]; c0=cells(k); fr=frame(c0)
        if fr is None: continue
        ct=turn(c0,sy); nxt=turn(cells(b[i+1]),sy); played=None
        for d in range(4):
            a=move(ct,d)
            if a==ct: continue
            diff=[j for j in range(16) if a[j]!=nxt[j]]
            if len(diff)==1 and a[diff[0]]==0 and nxt[diff[0]] in (1,2) and (played is None or m[d]>m[played]): played=d
        if played is None: continue
        best=int(np.argmax(m)); r=v-m[played]
        if r<0.01: continue
        rung=building(c0)
        cc0=turn(c0,fr)
        std=cc0[0:4]==[14,13,12,11] and cc0[4]==10 and (rung==9 or cc0[5]==9) and (rung>=8 or cc0[6]==8)
        if not std or k in seen: continue
        seen.add(k)
        # afterstates in the canonical frame: undo the table's turn, apply the frame turn
        def canon_after(d):
            a=move(ct,d); inv=[q for q in range(8) if turn(turn(ct,q),0)==c0][0]; return turn(turn(a,inv),fr)
        cc=turn(c0,fr); ab=canon_after(best); ap=canon_after(played)
        fb=feats(cc,ab,rung); fp=feats(cc,ap,rung); T=tot[rung]; T[2]+=1; T[3]+=r
        for kf,x in fb.items(): T[0][kf]+=x
        for kf,x in fp.items(): T[1][kf]+=x
        def dirname(a):
            for d in range(4):
                if move(cc,d)==a: return NAMEC[d]
            return '?'
        dirs[rung][0][dirname(ab)]+=1; dirs[rung][1][dirname(ap)]+=1
        if len(ex[rung])<400: ex[rung].append((r,v,cc,ab,ap,dirname(ab),dirname(ap)))
for rung in (9,8,7):
    T=tot[rung]; n=T[2]
    if not n: continue
    print(f"=== while building the {1<<rung}: {n} distinct boards in the standard arrangement where the exact table prefers another move by 0.01 or more (they cost {T[3]:.0f} wins)")
    print("   what the move does                                                   table's move | network's move")
    for kf in ['merges','empty','pairs in hand','builder next to the chain end','builder distance to the chain end','a smaller tile sits next to the chain end, the builder does not','free cell next to the chain end','moves a chain tile','makes the chain tile']:
        print(f"   {kf:66s} {T[0][kf]/n:8.2f} | {T[1][kf]/n:8.2f}")
    print("   direction: table "+", ".join(f"{k} {100*c/n:.0f}%" for k,c in dirs[rung][0].most_common())+" || network "+", ".join(f"{k} {100*c/n:.0f}%" for k,c in dirs[rung][1].most_common()))
    random.seed(4)
    for r,v,cc,ab,ap,db,dp in random.sample(ex[rung],min(N,len(ex[rung]))):
        print(f"   example (costs {r:.3f} of {v:.3f}):  {fmt(cc)}"); print(f"       table   {db:32s} -> {fmt(ab)}"); print(f"       network {dp:32s} -> {fmt(ap)}")
