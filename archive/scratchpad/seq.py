import numpy as np, sys
M='/mnt/steamlibrary/g2048math/pools/'
w=np.fromfile(M+'trace_f94_3ply_16384.bin',dtype=np.uint64)
z=np.flatnonzero(w==0); st=np.concatenate(([0],z[:-1]+1)); en=z
gi=int(sys.argv[1]); lo=int(sys.argv[2]); hi=int(sys.argv[3]); per=int(sys.argv[4]) if len(sys.argv)>4 else 12
def cells(b): return [(int(b)>>(4*i))&15 for i in range(16)]
def tsum(b): return sum((1<<e) for e in cells(b) if e)
def show(b):
    c=cells(b); return [' '.join('%2d'%c[4*r+k] if c[4*r+k] else ' .' for k in range(4)) for r in range(4)]
games=[w[a:b] for a,b in zip(st,en) if b>a]
g=games[gi]; sel=[b for b in g if lo<=tsum(b)<hi]
print('game',gi,'final sum',tsum(g[-1]),'max',max(cells(g[-1])),'| boards shown',len(sel))
for k in range(0,len(sel),per):
    part=sel[k:k+per]
    print('   '.join('%-11s'%('s%d'%tsum(b)) for b in part))
    rows=[show(b) for b in part]
    for r in range(4): print('   '.join(x[r] for x in rows))
    print()
