# concept.py: the network's moves against the exact table in the rungs of the 256 and the 128, sorted by what the move does
# to the second row (the row that only receives): lift = up changes the second row; slide = left/right changes it;
# below = only the rows under it change; down.
import numpy as np, collections, random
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
def kind(cc,a,d):
    if d==3: return 'down'
    ch=a[4:8]!=cc[4:8]
    if d==2: return 'lift into the second row' if ch else 'up, under the second row only'
    return 'slide or merge in the second row' if ch else 'left or right under the second row'
for G in (10,9):
    games=0; M=collections.defaultdict(lambda:[0,0.0]); use=collections.Counter(); useT=collections.Counter(); n=0; ex=collections.defaultdict(list)
    for s,e in zip(starts,ends):
        s=int(s); e=int(e); ing=False
        for i in range(s,e-1):
            k=int(b[i])
            if k not in V: continue
            v,m,sy=V[k]; c0=cells(k)
            if building(c0)!=G: continue
            fr=frame(c0)
            if fr is None: continue
            cc=turn(c0,fr)
            if cc[0:4]!=[14,13,12,11]: continue
            ing=True; c=turn(c0,sy); inv=[q for q in range(8) if turn(c,q)==c0][0]; mv={}
            for d2 in range(4):
                if m[d2]<0: continue
                a=turn(turn(move(c,d2),inv),fr); d=[q for q in range(4) if move(cc,q)==a][0]; mv[d]=(m[d2],a)
            nx=turn(cells(b[i+1]),fr); played=None
            for d,(val,a) in mv.items():
                diff=[j for j in range(16) if a[j]!=nx[j]]
                if len(diff)==1 and a[diff[0]]==0 and nx[diff[0]] in (1,2) and (played is None or val>mv[played][0]): played=d
            if played is None: continue
            best=max(mv,key=lambda d:mv[d][0]); n+=1
            kp=kind(cc,mv[played][1],played); kb=kind(cc,mv[best][1],best); use[kp]+=1; useT[kb]+=1
            r=v-mv[played][0]
            if r>=0.002:
                M[(kp,kb)][0]+=1; M[(kp,kb)][1]+=r
                if r>0.05: ex[(kp,kb)].append((r,cc,mv[best][1],mv[played][1]))
        games+=ing
    print(f"=== rung of the {1<<G}: {games} games, {n} moves")
    print('   what the moves do: network '+', '.join(f"{k} {100*v/n:.1f}%" for k,v in use.most_common()))
    print('                      table   '+', '.join(f"{k} {100*v/n:.1f}%" for k,v in useT.most_common()))
    tot=sum(x[1] for x in M.values()); print(f"   exact loss of the network: {100*tot/games:.2f} wins per 100 games of this rung; by (network's move -> table's move):")
    for (kp,kb),(cnt,rg) in sorted(M.items(),key=lambda x:-x[1][1])[:7]: print(f"      {100*rg/games:5.2f}  {cnt:5d} moves  network: {kp:36s} table: {kb}")
    random.seed(1)
    for key in sorted(M,key=lambda k:-M[k][1])[:2]:
        for r,cc,ab,ap in random.sample(ex[key],min(2,len(ex[key]))):
            print(f"      example ({key[0]} -> {key[1]}), loss {r:.3f}: {fmt(cc)}"); print('            table  ',fmt(ab)); print('            network',fmt(ap))
