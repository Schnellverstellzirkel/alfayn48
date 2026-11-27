# record standalone moves against ours on our boards, by band, in our canonical frame (16384 at cell 0, row 0 = chain)
import numpy as np, sys, collections
X=sys.argv[1]; sys.path.insert(0,X); from lib import SY, mv
P=np.fromfile(X+'/rp.bin','<u8'); I=np.loadtxt(X+'/rp.idx',dtype=int)
L=[l.split() for l in open(X+'/'+(sys.argv[2] if len(sys.argv)>2 else 'rp.out'))]
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); SYA=np.array(SY)
def dec(b): return [int(x) for x in ((np.uint64(b)>>sh)&np.uint64(15))]
D='LRUD'
def feat(q,a):  # q canonical board, a canonical afterstate
    return dict(corner=a[0]==14, row0=sum(1 for j in range(4) if a[j]!=q[j] and q[j]>=10)>0, emp=a.count(0))
bands=sorted(set(I[:,0])); R=collections.defaultdict(collections.Counter); T=collections.defaultdict(list)
for l in L:
    k=int(l[0]); our,th,src,dep=l[1],l[2],l[3],int(l[4]); sc=[int(x) for x in l[8:12]]; dt=float(l[12])
    b=dec(P[k]); band=I[k,0]
    q,p=max((tuple(b[pp] for pp in perm),perm) for perm in SYA); q=list(q)
    # canonical directions of both moves
    def cdir(d): 
        a=mv(b,d); ca=[a[pp] for pp in p]
        for cd in D:
            if mv(q,cd)==ca: return cd,ca
        return '?',ca
    co,ao=cdir(our); ct,at=cdir(th)
    r=R[band]; r['n']+=1; r['src_'+('L3' if src.startswith('L3') else 'search')]+=1; T[band].append((dep,dt))
    if our==th: r['same']+=1; continue
    so=sc[D.index(our)]; st=sc[D.index(th)]; gap=st-so
    r['diff']+=1
    if gap<=max(8,abs(st)*0.005): r['near_tie']+=1; continue
    fo=feat(q,ao); ft=feat(q,at)
    r[f'their {ct} ours {co}']+=1
    if fo['corner'] and not ft['corner']: r['they leave corner']+=1
    if ft['corner'] and not fo['corner']: r['we leave corner']+=1
    if ft['row0'] and not fo['row0']: r['they move a row-0 big tile']+=1
    if fo['row0'] and not ft['row0']: r['we move a row-0 big tile']+=1
    if ft['emp']>fo['emp']: r['their move merges more']+=1
    if ft['emp']<fo['emp']: r['our move merges more']+=1
for band in bands:
    r=R[band]; n=r['n']
    if not n: continue
    dd=np.array(T[band]); print(f"band {band}: {n} boards | same move {100*r['same']/n:.1f}% | different with near-tie scores {100*r['near_tie']/n:.1f}% | clear difference {100*(r['diff']-r['near_tie'])/n:.1f}% | L3 {r['src_L3']} | depth median {np.median(dd[:,0]):.0f} | s/move {dd[:,1].mean():.3f}")
    rest=[(k,v) for k,v in r.most_common() if k not in ('n','same','diff','near_tie','src_L3','src_search')]
    print('    ',rest[:12])
