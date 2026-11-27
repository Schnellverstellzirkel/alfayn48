# our 4x4 boards at stage starts: first board to move with tile sum >= S (16384 on the board, in the corner, row 0 along
# the top in the canonical frame). Is there a legal move that pulls one or more row-0 big tiles out of row 0 (into the
# open region) while the 16384 stays at (0,0)? Which columns, at how many empty cells, and what our player played.
import numpy as np, glob, sys, collections
sys.path.insert(0, sys.argv[1]); from lib import SY, mv
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); SYA=np.array(SY)
for S in (20736,24832,28928,31000):
    n=0; T=collections.Counter(); P=collections.Counter(); E=collections.Counter()
    for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'))[:6]:
        d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
        for a0,e0 in zip(st,z):
            g=d[a0:e0]
            if len(g)<6: continue
            c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1)
            if s[0]!=s[1]: continue
            Bd=c[0::2]; Af=c[1::2]; sB=np.where(Bd>0,1<<Bd,0).sum(1)
            k=np.flatnonzero((sB>=S)&(Bd.max(1)==14))
            if len(k)==0 or k[0]>=len(Af): continue
            t=k[0]; b=Bd[t]; q,p=max((tuple(int(x) for x in b[pp]),pp) for pp in SYA); q=list(q)
            if q[0]!=14 or q[1]<q[4]: continue
            n+=1; emp=q.count(0); qa=[int(x) for x in Af[t][p]]
            big=[j for j in range(1,4) if q[j]>=10]
            opts=[]
            for dd in 'LRUD':
                a=mv(q,dd)
                if a==q or a[0]!=14: continue
                moved=[j for j in big if a[j]!=q[j]]
                if moved: opts.append((dd,tuple(moved)))
            key='open (5+ empty)' if emp>=5 else 'tight (0-4 empty)'
            E[key]+=1
            if opts: T[(key,tuple(sorted(set(o[0] for o in opts))))]+=1
            pl=[dd for dd in 'LRUD' if mv(q,dd)==qa]; pl=pl[0] if pl else '?'
            if opts and pl in [o[0] for o in opts]: P[key]+=1
    print(f"at sum {S}: {n} boards | {dict(E)}")
    for key in E:
        has=sum(v for kk,v in T.items() if kk[0]==key)
        print(f"   {key}: a corner-keeping move that pulls a row-0 big tile out exists on {100*has/E[key]:.1f}% ({has}); our player plays one on {P[key]} boards | by move: {[(kk[1],v) for kk,v in T.most_common() if kk[0]==key][:4]}")
