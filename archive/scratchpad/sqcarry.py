# sqcarry.py: the squeeze before the 8192 near its boundary, with exact values (sq13_vals.txt) for every real board.
import numpy as np, sys, collections, random
exec(open('sqmiss.py').read().split("V={}")[0])
V={}
for l in open('sq13_vals.txt'):
    p=l.split(); V[int(p[0],16)]=(float(p[1]),[float(x) for x in p[2:6]],int(p[6]))
b=np.fromfile('sq13_games.bin',dtype=np.uint64); z=np.where(b==0)[0]; starts=np.concatenate([[0],z[:-1]+1])
NB=[[j for j in (i-4,i+4,i-1 if i%4 else -1,i+1 if i%4<3 else -1) if 0<=j<16] for i in range(16)]
def links(c):
    """consecutive chain pairs (v, v-1) from the 4096 down, both present once: list of (v-1, touching?)"""
    out=[]
    for v in range(12,1,-1):
        if c.count(v)!=1 or c.count(v-1)!=1: break
        out.append((v-1, c.index(v-1) in NB[c.index(v)]))
    return out
def lowbreak(c):
    """number of broken links among chain pairs below the 512 (the pair 1024-512 is the known row turn)"""
    return sum(1 for w,t in links(c) if w<=8 and not t)
# 1. exact value against the connection of the low end, in the last moves before the boundary
by=collections.defaultdict(list); bylen=collections.defaultdict(list)
for s,e in zip(starts,z):
    for i in range(s,e):
        k=int(b[i])
        if k not in V: continue
        c=cells(k); S=sum(1<<v for v in c if v)
        if 24544<=S<24576:
            L=links(c); by[lowbreak(c)].append(V[k][0]); bylen[len(L)].append(V[k][0])
print('boards with tile sum 24544 to 24574 (the last 16 moves before the boundary):')
for k in sorted(by): print(f"   {k} broken links under the 512: {len(by[k]):6d} boards, exact chance to make the 8192 {np.mean(by[k]):.4f}")
for k in sorted(bylen): print(f"   chain complete down to the {1<<(12-k)}: {len(bylen[k]):6d} boards, value {np.mean(bylen[k]):.4f}")
# 2. the network's costly moves in the last 100 of tile sum
rows=[]; tot=0.0; totall=0.0; games=0
for s,e in zip(starts,z):
    if e-s<2: continue
    games+=1
    for i in range(s,e-1):
        k=int(b[i])
        if k not in V: continue
        v,m,sy=V[k]; c0=cells(k); c=turn(c0,sy); nx=turn(cells(b[i+1]),sy); played=None
        for d in range(4):
            a=move(c,d)
            if a==c: continue
            diff=[j for j in range(16) if a[j]!=nx[j]]
            if len(diff)==1 and a[diff[0]]==0 and nx[diff[0]] in (1,2) and (played is None or m[d]>m[played]): played=d
        if played is None: continue
        r=v-m[played]; S=sum(1<<x for x in c0 if x); totall+=r
        if S>=24476:
            tot+=r
            if r>=0.03:
                fr=frame(c0); inv=[q for q in range(8) if turn(c,q)==c0][0]; best=int(np.argmax(m))
                if fr is None: continue
                cc=turn(c0,fr); ap=turn(turn(move(c,played),inv),fr); ab=turn(turn(move(c,best),inv),fr)
                rows.append((r,S,cc,ab,ap,m[best],m[played],lowbreak(ap)-lowbreak(ab),len(links(ap))-len(links(ab))))
print(f"{games} games. Exact loss of the network's moves in the whole squeeze: {100*totall/games:.2f} games per 100; in the last 100 of tile sum (24476 on): {100*tot/games:.2f}")
print(f"moves there that cost 0.03 or more: {len(rows)}, they carry {100*sum(r[0] for r in rows)/games:.2f} games per 100")
kinds=collections.Counter()
for r in rows: kinds['breaks a link of the low end that the best move keeps' if r[7]>0 else ('leaves the chain shorter than the best move' if r[8]<0 else 'other')]+=1
print(dict(kinds))
rows.sort(key=lambda x:-x[0]); random.seed(1)
for r,S,cc,ab,ap,mb,mp,db,dl in rows[:4]+random.sample(rows[4:],min(8,max(0,len(rows)-4))):
    print(f"  sum {S}: loss {r:.3f} (best {mb:.3f}, played {mp:.3f})"); print('      board ',fmt(cc)); print('      best  ',fmt(ab)); print('      played',fmt(ap))
