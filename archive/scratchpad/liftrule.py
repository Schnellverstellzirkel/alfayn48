# liftrule.py: one rule from the valve theory, tested with exact values: an up move must not create in the second row a tile
# whose twin stands in the second row without touching it (two equal tiles at distance in the row that only receives).
import numpy as np, collections
src=open('regret.py').read().split("NAME='LRUD'")[0].replace("G=int(sys.argv[1]); vals=sys.argv[2]; show=int(sys.argv[3]) if len(sys.argv)>3 else 0","vals='uni8a_vals.txt'")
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
def bad(cc,a):
    r=a[4:8]
    if r==cc[4:8]: return False
    for i in range(4):
        if r[i] and r[i]!=cc[4+i]:      # a cell of the second row that changed
            for j in range(4):
                if j!=i and r[j]==r[i] and abs(i-j)>1: return True
    return False
res=collections.defaultdict(lambda:[0,0,0.0,0.0,0]); games=collections.Counter(); ex=[]
for s,e in zip(starts,ends):
    s=int(s); e=int(e); seen=set()
    for i in range(s,e-1):
        k=int(b[i])
        if k not in V: continue
        v,m,sy=V[k]; c0=cells(k); G=building(c0)
        if G not in (9,8,7): continue
        fr=frame(c0)
        if fr is None: continue
        cc=turn(c0,fr)
        if cc[0:4]!=[14,13,12,11]: continue
        seen.add(G); c=turn(c0,sy); inv=[q for q in range(8) if turn(c,q)==c0][0]; mv={}
        for d2 in range(4):
            if m[d2]<0: continue
            a=turn(turn(move(c,d2),inv),fr); d=[q for q in range(4) if move(cc,q)==a][0]; mv[d]=(m[d2],a)
        if 2 not in mv or not bad(cc,mv[2][1]): continue
        nx=turn(cells(b[i+1]),fr); played=None
        for d,(val,a) in mv.items():
            diff=[j for j in range(16) if a[j]!=nx[j]]
            if len(diff)==1 and a[diff[0]]==0 and nx[diff[0]] in (1,2) and (played is None or val>mv[played][0]): played=d
        if played is None: continue
        R=res[G]; R[0]+=1; others=[mv[d][0] for d in mv if d!=2]
        if not others: continue
        if played==2:
            R[1]+=1; R[2]+=max(others)-mv[2][0]; R[3]+=np.mean(others)-mv[2][0]; R[4]+= max(others)>mv[2][0]+1e-6
            if len(ex)<4 and max(others)-mv[2][0]>0.1: ex.append((cc,mv[2][0],max(others)))
    for G in seen: games[G]+=1
for G in (9,8,7):
    f,o,gb,gm,w=res[G]
    print(f"rung of the {1<<G} ({games[G]} games): the up move would break the rule on {f} boards; the network plays it on {o}; overruling gains {100*gb/games[G]:+.2f} wins per 100 games with the best other move, {100*gm/games[G]:+.2f} with the average other move; another move is better on {100*w/max(o,1):.0f}% of them")
for cc,a,bv in ex: print('    ',fmt(cc),'  up %.3f, best other %.3f'%(a,bv))
