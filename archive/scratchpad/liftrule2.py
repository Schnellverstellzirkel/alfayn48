# the same rule in the squeeze before the 8192 (exact values sq13_vals.txt, f94 alone)
import numpy as np, collections
exec(open('sqmiss.py').read().split("V={}")[0])
V={}
for l in open('sq13_vals.txt'):
    p=l.split(); V[int(p[0],16)]=(float(p[1]),[float(x) for x in p[2:6]],int(p[6]))
b=np.fromfile('sq13_games.bin',dtype=np.uint64); z=np.where(b==0)[0]; starts=np.concatenate([[0],z[:-1]+1])
def fr2(c):
    for s in range(8):
        t=turn(c,s)
        if t[0]==14 and t[1]==12: return s
    return None
def bad(cc,a):
    r=a[4:8]
    if r==cc[4:8]: return False
    for i in range(4):
        if r[i] and r[i]!=cc[4+i]:
            for j in range(4):
                if j!=i and r[j]==r[i] and abs(i-j)>1: return True
    return False
R=[0,0,0.0,0.0,0]; games=0; ex=[]; big=[0,0,0.0]
for s,e in zip(starts,z):
    if e-s<2: continue
    games+=1
    for i in range(s,e-1):
        k=int(b[i])
        if k not in V: continue
        v,m,sy=V[k]; c0=cells(k); fr=fr2(c0)
        if fr is None: continue
        cc=turn(c0,fr)
        if cc[0:4]!=[14,12,11,10]: continue
        c=turn(c0,sy); inv=[q for q in range(8) if turn(c,q)==c0][0]; mv={}
        for d2 in range(4):
            if m[d2]<0: continue
            a=turn(turn(move(c,d2),inv),fr); d=[q for q in range(4) if move(cc,q)==a][0]; mv[d]=(m[d2],a)
        if 2 not in mv or not bad(cc,mv[2][1]): continue
        nx=turn(cells(b[i+1]),fr); played=None
        for d,(val,a) in mv.items():
            diff=[j for j in range(16) if a[j]!=nx[j]]
            if len(diff)==1 and a[diff[0]]==0 and nx[diff[0]] in (1,2) and (played is None or val>mv[played][0]): played=d
        if played is None: continue
        others=[mv[d][0] for d in mv if d!=2]
        if not others: continue
        R[0]+=1
        # only when the tile made is a 32 or more (large enough to matter)
        made=max(x for x,y in zip(mv[2][1][4:8],cc[4:8]) if x!=y)
        if played==2:
            R[1]+=1; R[2]+=max(others)-mv[2][0]; R[3]+=np.mean(others)-mv[2][0]; R[4]+=max(others)>mv[2][0]+1e-6
            if made>=5: big[0]+=1; big[1]+=max(others)-mv[2][0]; big[2]+=np.mean(others)-mv[2][0]
            if len(ex)<4 and max(others)-mv[2][0]>0.1: ex.append((cc,mv[2][0],max(others)))
print(f"squeeze before the 8192 ({games} games): the up move would break the rule on {R[0]} boards; the network plays it on {R[1]}; overruling gains {100*R[2]/games:+.2f} games per 100 with the best other move, {100*R[3]/games:+.2f} with the average other move; another move is better on {100*R[4]/max(R[1],1):.0f}%")
print(f"   only when the tile made is a 32 or more: {big[0]} moves, {100*big[1]/games:+.2f} with the best other move, {100*big[2]/games:+.2f} with the average")
for cc,a,bv in ex: print('    ',fmt(cc),'  up %.3f, best other %.3f'%(a,bv))
