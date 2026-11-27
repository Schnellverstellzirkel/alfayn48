import sys, collections, numpy as np
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/ubfeat_core.py').read())
def syms(cs):
    g=[[cs[4*r+c] for c in range(4)] for r in range(4)]; out=[]
    for t in range(2):
        for k in range(4):
            out.append([x for row in g for x in row]); g=[list(r) for r in zip(*g[::-1])]
        g=[row[::-1] for row in g]
    return out
def norm(cs):
    # 16384 at cell 0 and the 8192 at cell 1 (chain along row 0); else the 8192 nearest along row 0
    best=None
    for s in syms(cs):
        if s[0]==14:
            key=(s[1]==13, s[2]==12, s[3]==11)
            if best is None or key>best[0]: best=(key,s)
    return None if best is None else best[1]
def nmove(cs,d):
    a,_=move(cs,d); s0=norm(cs)
    if s0 is None: return '?'
    # find the transform used: try all and match on the board
    for s,sa in zip(syms(cs),syms(a)):
        if s==s0:
            for nd,name in enumerate('LRUD'):
                if move(s,nd)[0]==sa and sa!=s: return name
    return '?'
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'; nm=sys.argv[1]; rows=[l.split() for l in open(f'{S}/ub_{nm}.txt')]
za=np.loadtxt(f'{S}/ub_{nm}_A.out',ndmin=2)[:,0]; zb=np.loadtxt(f'{S}/ub_{nm}_B.out',ndmin=2)[:,0]
C=collections.defaultdict(lambda:[0,0.0,0.0])
F=collections.defaultdict(lambda:[0,0.0,0.0])
for x,a,b in zip(rows,za,zb):
    cs=cells(int(x[3],16)); bd,nd=int(x[5]),int(x[6])
    k=nmove(cs,bd)+'>'+nmove(cs,nd); c=C[k]; c[0]+=1; c[1]+=a; c[2]+=b
    s=norm(cs); sa=norm(move(cs,nd)[0]); ta=norm(move(cs,bd)[0])
    row0=s is not None and s[:4]==[14,13,12,11]
    srow=sa is not None and sa[:4]==[14,13,12,11]; trow=ta is not None and ta[:4]==[14,13,12,11]
    for key in ['row0 full chain '+str(row0), 'search keeps row0 '+str(srow)+' table keeps '+str(trow), 'search keeps corner '+str(sa is not None)]:
        f=F[key]; f[0]+=1; f[1]+=a; f[2]+=b
print('normalized (16384 top-left, chain along row 0): table>search  n  table win  search win  diff')
for k,(n,a,b) in sorted(C.items(), key=lambda t:-t[1][0]):
    if n>=30: print(f'{k:6s} {n:5d} {100*a/n:6.1f} {100*b/n:6.1f} {100*(b-a)/n:+6.1f} +- {100*np.sqrt(n)/n*0.25:.1f}')
for k,(n,a,b) in sorted(F.items()):
    print(f'{k:45s} {n:5d} {100*a/n:6.1f} {100*b/n:6.1f} {100*(b-a)/n:+6.1f}')
