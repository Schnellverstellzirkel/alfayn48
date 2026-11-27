import numpy as np, sys, collections
M='/mnt/steamlibrary/g2048math/pools/'
w=np.fromfile(M+'trace_f94_3ply_16384.bin',dtype=np.uint64)
z=np.flatnonzero(w==0); st=np.concatenate(([0],z[:-1]+1)); en=z
G=int(sys.argv[1]); BACK=int(sys.argv[2])   # look at the first board with tile sum >= X - BACK
perms=[]
for t in range(8):
    p=[0]*16
    for r in range(4):
        for c in range(4):
            a,b=r,c
            if t&1: a,b=b,a
            if t&2: b=3-b
            if t&4: a=3-a
            p[4*r+c]=4*a+b
    perms.append(p)
def cells(b): return [(int(b)>>(4*i))&15 for i in range(16)]
def tsum(b): return sum((1<<e) for e in cells(b) if e)
def key(b):
    e=cells(b); best=None
    for p in perms:
        f=[0]*16
        for i in range(16):
            if e[i]>=G: f[p[i]]=e[i]
        k=tuple(-x for x in f)
        if best is None or k<best: best=k
    return tuple(-x for x in best)
def draw(k): return ' / '.join(' '.join(('%2d'%x if x else ' .') for x in k[4*r:4*r+4]) for r in range(4))
S=np.zeros(len(w),dtype=np.int64)
for i in range(16):
    e=((w>>np.uint64(4*i))&np.uint64(15)).astype(np.int64); S+=np.where(e>0,1<<e,0)
for X in (24576,28672,30720,31744):
    cnt=collections.Counter(); dth=collections.Counter(); n=0; nd=0; free=collections.Counter(); fd=collections.Counter()
    for a,b in zip(st,en):
        if b<=a: continue
        s=S[a:b]; j=int(np.searchsorted(s,X-BACK))
        if j>=b-a or s[j]>=X: continue
        fs=s[-1]; died = fs < X+256   # dies before or just after the crossing
        k=key(w[a+j]); cnt[k]+=1; dth[k]+=int(died); n+=1; nd+=int(died)
        nt=sum(1 for x in cells(w[a+j]) if x); free[nt]+=1; fd[nt]+=int(died)
    print('crossing %d: %d games reach tile sum %d, %d of them (%.2f%%) die before %d'%(X,n,X-BACK,nd,100*nd/n,X+256))
    print('   by number of tiles on that board: '+'  '.join('%d tiles %d games %.1f%%'%(t,free[t],100*fd[t]/free[t]) for t in sorted(free)))
    for k,c in cnt.most_common(8): print('   %s   %4d games (%4.1f%%)  die %.2f%%'%(draw(k),c,100*c/n,100*dth[k]/c))
    rest=n-sum(c for _,c in cnt.most_common(8)); rd=nd-sum(dth[k] for k,_ in cnt.most_common(8))
    print('   other placements (%d kinds): %d games (%.1f%%)  die %.2f%%'%(len(cnt)-8,rest,100*rest/n,100*rd/max(rest,1)))
