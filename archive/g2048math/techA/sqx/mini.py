# mini.py SHAPE MODEL [START] (tech A 2026-11-27, task 2): exact value of the last build as a small game. The 7 large tiles (16384 ... 256)
# stand still; the 9 other cells must make a 256 (win at the move that makes it). Spawn 2 with 0.9, 4 with 0.1, uniform over empty cells.
# SHAPE strip: large tiles on row 0 and r1c0 r1c1 r1c2 (our snake; free = r1c3 and rows 2 and 3).
# SHAPE square: large tiles on row 0 and r1c0 r2c0 r3c0 (free = the 3x3 square).
# MODEL frozen: a move is legal only if no large tile moves in the real game (lower bound: no excursions).
# MODEL walls: every move is legal and the large tiles are walls (upper bound: an excursion always returns for free).
# START empty | t128 (a 128 on the cell next to the 256: r1c3 for the strip, r1c1 for the square).
import sys
sys.setrecursionlimit(100000)
SHAPE,MODEL=sys.argv[1],sys.argv[2]; START=sys.argv[3] if len(sys.argv)>3 else 'empty'
big={'strip':[0,1,2,3,4,5,6],'square':[0,1,2,3,4,8,12]}[SHAPE]; free=[i for i in range(16) if i not in big]
W=15  # wall marker in a line
def slide(line):
    # slide a 4-cell line toward index 0; walls (W) stand still, tiles merge once; returns the new line
    out=list(line); seg=[]; res=[]; i=0
    def flush(seg,start):
        t=[v for v in seg if v]; o=[]; j=0
        while j<len(t):
            if j+1<len(t) and t[j]==t[j+1]: o.append(t[j]+1); j+=2
            else: o.append(t[j]); j+=1
        return o+[0]*(len(seg)-len(o))
    start=0
    for i in range(5):
        if i==4 or line[i]==W:
            if i>start: out[start:i]=flush(line[start:i],start)
            start=i+1
    return tuple(out)
SL={}
def sl(line):
    r=SL.get(line)
    if r is None: r=SL[line]=slide(line)
    return r
LINES={'L':[[r*4+c for c in range(4)] for r in range(4)],'R':[[r*4+3-c for c in range(4)] for r in range(4)],
       'U':[[r*4+c for r in range(4)] for c in range(4)],'D':[[(3-r)*4+c for r in range(4)] for c in range(4)]}
bigset=set(big)
def move(b,d):
    # b: tuple of 16 (large cells hold W). walls model: slide with walls. frozen model: the same result, but the move is illegal
    # if in the real game a large tile would move: a line whose real slide (large tiles as distinct tiles, never merging) shifts one.
    nb=list(b); ok=True
    for ln in LINES[d]:
        cur=tuple(b[i] for i in ln); new=sl(cur)
        if MODEL=='frozen' and any(v==W for v in cur):
            # real slide: large tiles are tiles that never merge; they stay only if every cell before them (toward index 0) stays filled
            real=[v if v!=W else 100+k for k,v in enumerate(cur)]; t=[v for v in real if v]; o=[]; j=0
            while j<len(t):
                if j+1<len(t) and t[j]==t[j+1] and t[j]<100: o.append(t[j]+1); j+=2
                else: o.append(t[j]); j+=1
            o+= [0]*(4-len(o))
            if any((real[k]>=100)!=(o[k]>=100) for k in range(4)): ok=False
        for i,v in zip(ln,new): nb[i]=v
    nb=tuple(nb)
    return (nb if nb!=b else None), ok
V={}
def val(b):
    r=V.get(b)
    if r is not None: return r
    best=0.0
    for d in 'LURD':
        a,ok=move(b,d)
        if a is None or not ok: continue
        if any(a[i]==8 for i in free): best=1.0; break
        e=[i for i in free if a[i]==0]; s=0.0
        for i in e:
            l=list(a); l[i]=1; s+=0.9*val(tuple(l)); l[i]=2; s+=0.1*val(tuple(l))
        s/=len(e)
        if s>best: best=s
    V[b]=best; return best
b0=[W if i in bigset else 0 for i in range(16)]
if START=='t128': b0[{'strip':7,'square':5}[SHAPE]]=7
e=[i for i in free if b0[i]==0]; s=0.0
for i in e:
    l=list(b0); l[i]=1; s+=0.9*val(tuple(l)); l[i]=2; s+=0.1*val(tuple(l))
print(f'{SHAPE} {MODEL} start {START}: P(256 made) = {s/len(e):.5f} | {len(V)} states')
