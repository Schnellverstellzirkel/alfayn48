# lfmake.py LOSSFIND_OUT K OUTDIR: live-player rollouts of every legal move of lossfind's boards (tech A, 2026-11-24).
# Writes OUTDIR/pool_{L,R,U,D}.bin: entry j*K+i is the afterstate of board j under that move (u64 LE; for an illegal move the
# board's first legal afterstate, ignored by the reader), and OUTDIR/boards.txt: j game k hex played legal-moves.
# player.sh with --pafter and the same seed on each pool plays game g from that afterstate with spawn stream g: paired across moves.
import sys, struct
def cells(x): return [(x>>(4*i))&15 for i in range(16)]
def pack(c): return sum(v<<(4*i) for i,v in enumerate(c))
def row(r):
    t=[v for v in r if v]; o=[]; i=0
    while i<len(t):
        if i+1<len(t) and t[i]==t[i+1]: o.append(t[i]+1); i+=2
        else: o.append(t[i]); i+=1
    return o+[0]*(4-len(o))
def mv(x,d):
    c=cells(x); g=[c[4*r:4*r+4] for r in range(4)]
    if d=='L': g=[row(r) for r in g]
    elif d=='R': g=[row(r[::-1])[::-1] for r in g]
    else:
        cols=[[g[r][q] for r in range(4)] for q in range(4)]
        cols=[row(cl) if d=='U' else row(cl[::-1])[::-1] for cl in cols]
        g=[[cols[q][r] for q in range(4)] for r in range(4)]
    return pack([v for r in g for v in r])
K=int(sys.argv[2]); O=sys.argv[3]; B=[]
for l in open(sys.argv[1]):
    if not l.startswith('game '): continue
    f=l.split(); g=int(f[1]); k=int(f[3]); h=int(f[4],16)
    pl=[t for t in l.split('|')[1].split() if t.endswith('*')]; pl=pl[0][0] if pl else '-'
    legal=[d for d in 'LRUD' if mv(h,d)!=h]; B.append((g,k,h,pl,legal))
for d in 'LRUD':
    with open(f"{O}/pool_{d}.bin",'wb') as f:
        for (g,k,h,pl,legal) in B:
            z=mv(h,d) if d in legal else mv(h,legal[0])
            f.write(struct.pack('<Q',z)*K)
with open(f"{O}/boards.txt",'w') as f:
    for j,(g,k,h,pl,legal) in enumerate(B): f.write(f"{j} {g} {k} {h:016x} {pl} {''.join(legal)}\n")
print(len(B),"boards,",len(B)*K,"games per pool")
