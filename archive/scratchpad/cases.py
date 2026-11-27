# cases.py A.out B.out DLOG OUT [N]: study boards for the techniques agent. Game pairs on the same start board and seed, lost by
# the base search (A) and won with the deeper search on crowded boards (B). The two games are the same up to the first board
# where the deeper search picks another move. The pairs where the base game died soonest after that board come first.
import sys, numpy as np
def cells(b): return [(b>>(4*i))&15 for i in range(16)]
def pack(c): return sum(v<<(4*i) for i,v in enumerate(c))
def sym(b,k):
    c=cells(b); o=[0]*16
    for r in range(4):
        for q in range(4):
            r2,c2=r,q
            if k&1: c2=3-c2
            if k&2: r2=3-r2
            if k&4: r2,c2=c2,r2
            o[4*r+q]=c[4*r2+c2]
    return pack(o)
def slide(row):   # toward index 0
    t=[v for v in row if v]; o=[]; i=0
    while i<len(t):
        if i+1<len(t) and t[i]==t[i+1]: o.append(t[i]+1); i+=2
        else: o.append(t[i]); i+=1
    return o+[0]*(4-len(o))
def mv(b,d):
    c=cells(b); o=[0]*16
    for j in range(4):
        idx=[4*j+i for i in range(4)] if d<2 else [4*i+j for i in range(4)]
        if d in (1,3): idx=idx[::-1]
        for i,v in zip(idx,slide([c[i] for i in idx])): o[i]=v
    return pack(o)
def canon(b):
    key=lambda x: tuple(cells(x)[:8]); k=max(range(8),key=lambda k:key(sym(b,k))); return k,sym(b,k)
def cdir(b,d,k):
    t=sym(mv(b,d),k); c=sym(b,k)
    for e in range(4):
        if mv(c,e)==t and t!=c: return e
    return -1
def show(b): c=cells(b); return ' / '.join(' '.join(f'{v:2d}' if v else ' .' for v in c[4*r:4*r+4]) for r in range(4))
def tsum(b): return sum(1<<v for v in cells(b) if v)
if __name__=='__main__':
    A=np.loadtxt(sys.argv[1],ndmin=2); B=np.loadtxt(sys.argv[2],ndmin=2); N=int(sys.argv[5]) if len(sys.argv)>5 else 30
    first={}
    for l in open(sys.argv[3]):
        g,m,b,d3,d4=l.split(); g=int(g)
        if g not in first: first[g]=(int(m),int(b,16),int(d3),int(d4))
    rows=[]
    for g,(m,b,d3,d4) in first.items():
        if g<len(A) and g<len(B) and A[g,0]==0 and B[g,0]==1: rows.append((int(A[g,2])-m,g,m,b,d3,d4,int(A[g,-1])))
    rows.sort(); nm=['left','right','up','down']
    with open(sys.argv[4],'w') as f:
        f.write("Boards where a deeper search changed the outcome (networks agent, 2026-11-17). Network f94 alone from the 31744 arrival boards, seed 3.\n")
        f.write("Each pair of games has the same start board and the same new tiles until the board below. There the 3-ply search and the\n")
        f.write("4-ply search (used on boards with one or no empty cell) pick different moves. The 3-ply game was lost, the 4-ply game made\n")
        f.write("the 32768. After the board the new tiles differ, so one pair is evidence and not proof; the pairs where the 3-ply game\n")
        f.write("died soonest come first. Boards are turned so that the two upper rows read largest (corner first); tiles as exponents\n")
        f.write(f"(11 = 2048). {len(rows)} such pairs in 3,686 games; the first {min(N,len(rows))} are listed.\n\n")
        for dm,g,m,b,d3,d4,last in rows[:N]:
            k,c=canon(b)
            f.write(f"game {g:4d}, move {m:3d}, tile sum {tsum(b)}: {show(c)}\n    3-ply plays {nm[cdir(b,d3,k)]}, 4-ply plays {nm[cdir(b,d4,k)]}; the 3-ply game died {dm} moves later at tile sum {last}\n")
    print(len(rows),'pairs; moves from the parting board to the death of the base game: quantiles 10/50/90',np.percentile([r[0] for r in rows],[10,50,90]))
