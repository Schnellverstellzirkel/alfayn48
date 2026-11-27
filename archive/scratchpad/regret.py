# regret.py G VALS [show]: exact regret of the moves our player made, against the free blocks optimum (blk --probe)
import numpy as np, sys
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
G=int(sys.argv[1]); vals=sys.argv[2]; show=int(sys.argv[3]) if len(sys.argv)>3 else 0
b=np.fromfile(S+'/trace31744.bin',dtype=np.uint64)
z=np.where(b==0)[0]; starts=np.concatenate([[0],z[:-1]+1]); ends=z
def cells(x): x=int(x); return [(x>>(4*i))&15 for i in range(16)]
def pack(c): return sum(v<<(4*i) for i,v in enumerate(c))
def line(l):
    t=[v for v in l if v]; o=[]; i=0
    while i<len(t):
        if i+1<len(t) and t[i]==t[i+1]: o.append(t[i]+1); i+=2
        else: o.append(t[i]); i+=1
    return o+[0]*(len(l)-len(o))
def move(c,d):
    o=[0]*16
    for k in range(4):
        idx=[4*k+j for j in range(4)] if d<2 else [4*j+k for j in range(4)]
        if d in (1,3): idx=idx[::-1]
        for i,v in zip(idx,line([c[i] for i in idx])): o[i]=v
    return o
def fmt(c): return ' / '.join(' '.join('%2s'%('.' if v==0 else v) for v in c[4*r:4*r+4]) for r in range(4))
V={}
for l in open(vals):
    p=l.split(); V[int(p[0],16)]=(float(p[1]),[float(x) for x in p[2:6]],int(p[6]))
def turn(c,s):
    o=[0]*16
    for r in range(4):
        for q in range(4):
            r2,c2=(q,r) if s&4 else (r,q)
            if s&1: c2=3-c2
            if s&2: r2=3-r2
            o[4*r2+c2]=c[4*r+q]
    return o
NAME='LRUD'
tot=dict(n=0,reg=0.0,games=0); rows=[]; blun=[]
for s,e in zip(starts,ends):
    s=int(s); e=int(e); won=cells(b[e-1]).count(14)>=2
    idx=[i for i in range(s,e) if int(b[i]) in V]
    if not idx: continue
    first=idx[0]; reg=0.0; n=0
    for i in idx:
        if i+1>=e: continue
        v,m,sy=V[int(b[i])]; c=turn(cells(b[i]),sy); nx=turn(cells(b[i+1]),sy); played=None
        for d in range(4):
            a=move(c,d)
            if a==c: continue
            diff=[j for j in range(16) if a[j]!=nx[j]]
            if len(diff)==1 and a[diff[0]]==0 and nx[diff[0]] in (1,2) and (played is None or m[d]>m[played]): played=d
        if played is None: continue
        r=v-m[played]; reg+=r; n+=1
        if r>0.03: blun.append((r,i,played,int(np.argmax(m)),v,m,won))
    rows.append((V[int(b[first])][0],reg,n,won,first))
    tot['n']+=n; tot['reg']+=reg; tot['games']+=1
rows=np.array([(a,r,n,w) for a,r,n,w,_ in rows])
print(f"G={G}: {len(rows)} games enter, {int(rows[:,2].sum())} moves scored")
print(f"  exact value at entry (free blocks optimum): mean {rows[:,0].mean():.4f}")
print(f"  games won in reality: {rows[:,3].mean():.4f}")
print(f"  value lost by our moves (sum of regrets per game): mean {rows[:,1].mean():.4f}  | in won games {rows[rows[:,3]==1,1].mean():.4f}, in lost games {rows[rows[:,3]==0,1].mean():.4f}")
print(f"  regret per move {rows[:,1].sum()/rows[:,2].sum():.5f}; moves with regret > 0.03: {len(blun)} ({100*len(blun)/rows[:,2].sum():.2f}%), they carry {sum(x[0] for x in blun)/rows[:,1].sum()*100:.0f}% of the regret")
blun.sort(key=lambda x:-x[0])
import random; random.seed(3)
pick=blun[:show//2]+random.sample(blun[show//2:],min(show-show//2,max(0,len(blun)-show//2))) if show else []
for r,i,pl,be,v,m,won in pick:
    print(f"regret {r:.3f} value {v:.3f} played {NAME[pl]} ({m[pl]:.3f}) best {NAME[be]} ({m[be]:.3f}) all {[round(x,3) for x in m]} {'won' if won else 'LOST'}")
    sy=V[int(b[i])][2]; print('   ',fmt(turn(cells(b[i]),sy))); print('  ->',fmt(turn(cells(b[i+1]),sy)))
