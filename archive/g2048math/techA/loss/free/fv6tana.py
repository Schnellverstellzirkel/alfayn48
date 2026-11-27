# fv6tana.py: traced fv6 replay (K 16). Per arm: win rate; when the 2048 first leaves r0c3 unmerged (keep arm) and whether it
# comes back; tile sum at death; for lost games the rows at death; how the arm makes the 1024 (where it is born).
import numpy as np, sys
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/loss/tup'); from orient import cells
from collections import Counter, defaultdict
B=[l.split() for l in open('fv6t/boards.txt')]; K=16
t=lambda c:' '.join(f"{1<<v if v else '.'}" for v in c)
for arm in ('alt','played'):
    d=np.fromfile(f'fv6t/tr_{arm}.tr','<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    won=[l.startswith('1') for l in open(f'fv6t/out_{arm}.out')]
    print(f"== {arm}: {len(st)} games, win {np.mean(won):.4f}")
    off=Counter(); back=Counter(); dsum=Counter(); drow=Counter(); born=Counter(); bornw=defaultdict(list); mv=Counter()
    for gi in range(len(st)):
        g=d[st[gi]:z[gi]]; G=g[0::2]
        c=((G[:,None]>>(np.arange(16,dtype=np.uint64)*np.uint64(4)))&np.uint64(15)).astype(np.int64)
        ok=(c[:,0]==14)&(c[:,1]==13)&(c[:,2]==12)
        has=(c==11).any(1); at3=c[:,3]==11
        # first board where the 2048 exists but not on c3 while row 0 head is intact
        k1=np.flatnonzero(has&~at3)
        f=k1[0] if len(k1) else None
        off['off r0c3 at some point' if f is not None else 'never off']+=1
        if f is not None: back['back on r0c3 later' if at3[f:].any() else 'never back']+=1
        # the 1024 birth cell: first board with 2^10 present
        k10=np.flatnonzero((c==10).any(1))
        if len(k10): cb=int(np.flatnonzero(c[k10[0]]==10)[0]); born[cb]+=1; bornw[cb].append(won[gi])
        if not won[gi]:
            e=c[-1]; s=sum(1<<v for v in e if v); dsum[s//256*256]+=1; drow[t(e[0:4])+' / '+t(e[4:8])]+=1
    print("  2048 off r0c3:",dict(off),dict(back))
    print("  cell where the 1024 is born: games, win:",{k:(born[k],round(np.mean(bornw[k]),3)) for k in sorted(born)})
    print("  lost games, tile sum at death (256 bins):",sorted(dsum.items()))
    print("  lost games, rows 0-1 at death:"); [print(f"     {n:4d} {k}") for k,n in drow.most_common(8)]
