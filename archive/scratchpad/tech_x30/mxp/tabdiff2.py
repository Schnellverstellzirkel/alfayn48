# table move against d8 search alone on the same boards: agreement by band, and the disagreements as play
import numpy as np, sys, collections
sys.path.insert(0, sys.argv[1]); from lib import SY, mv
X=sys.argv[1]; M=np.load(X+'/mxp/all.txt.meta.npy'); P=np.load(X+'/mxp/strat.idx.npy'); S=np.load(X+'/mxp/tabsel.npy')
L=[]
for j in ('00','01','02'): L+=[l.split() for l in open(f'{X}/mxp/tabsel_part{j}.so')]
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); SYA=np.array(SY)
def un(v): return [int((int(v)>>(4*i))&15) for i in range(16)]
LK={}
for j in ('00','01','02'):
    for l in open(f'{X}/mxp/strat_part{j}.lk'): a=l.replace('\x08','').split(); LK[int(a[0],16)]=int(a[1],16)
E=[0,8192,16384]+list(range(17408,32769,1024))
def feats(q,qa):
    top=max(q); big=[i for i in range(16) if q[i]>=top-3]
    corner_exit= q[0]==top and qa[0]!=top
    moved_big=sum(1 for v in set(q[i] for i in big) if [i for i in range(16) if q[i]==v]!=[i for i in range(16) if qa[i]==v])
    merges=sum(1 for x in q if x)-sum(1 for x in qa if x)
    # 2x2 block: the 4 largest values in cells 0,1,4,5
    t4=sorted(qa,reverse=True)[:4]; blk=sorted([qa[0],qa[1],qa[4],qa[5]],reverse=True)==t4
    row=sorted(qa[0:4],reverse=True)==t4
    return corner_exit, moved_big, merges, 16-sum(1 for x in qa if x), blk, row
agree=collections.defaultdict(lambda:[0,0]); pairs=collections.defaultdict(collections.Counter); F=collections.defaultdict(lambda:np.zeros(10)); ex=collections.defaultdict(list); G=collections.Counter(); G2=collections.Counter(); G3=collections.Counter()
for k,l in zip(S,L):
    b=int(l[0],16); sa=int(l[1],16); ta=LK[b]; s=int(M[P[k],1]); band=max(i for i in range(len(E)-1) if s>=E[i])
    bb=un(b); q,p=max((tuple(bb[i] for i in pp),pp) for pp in SYA); q=list(q)
    qt=[un(ta)[i] for i in p]; qs=[un(sa)[i] for i in p]
    dt=[d for d in 'LRUD' if mv(q,d)==qt]; ds=[d for d in 'LRUD' if mv(q,d)==qs]; dt=dt[0] if dt else '?'; ds=ds[0] if ds else '?'
    agree[band][0]+=1; agree[band][1]+=int(ta==sa)
    if ta!=sa:
        pairs[band][dt+'>'+ds]+=1
        ft=feats(q,qt); fs=feats(q,qs)
        F[band]+=[1,ft[0],fs[0],ft[1],fs[1],ft[3],fs[3],ft[4],fs[4],ft[2]-fs[2]]
        G['toward' if dt in 'LU' else 'away', 'toward' if ds in 'LU' else 'away']+=1
        dm=ft[2]-fs[2]; de=ft[3]-fs[3]; G2[('more merges' if dm>0 else 'same merges' if dm==0 else 'fewer merges')]+=1; G3[('more empty' if de>0 else 'same empty' if de==0 else 'fewer empty')]+=1
        if len(ex[band])<2: ex[band].append(' / '.join(' '.join(f'{x:2d}' if x else ' .' for x in q[r*4:r*4+4]) for r in range(4))+f'  table {dt} search {ds}')
for i in []:
    n,a=agree[i]; f=F[i]; m=max(f[0],1)
    print(f"{E[i]:5d}-{E[i+1]:5d}: agree {100*a/n:5.1f}% (n {n}) | disagreements: table/search corner exit {100*f[1]/m:.0f}/{100*f[2]/m:.0f}% | big tiles moved {f[3]/m:.2f}/{f[4]/m:.2f} | empty after {f[5]/m:.2f}/{f[6]/m:.2f} | 2x2 block after {100*f[7]/m:.0f}/{100*f[8]/m:.0f}% | merges table-search {f[9]/m:+.2f} | table>search {pairs[i].most_common(4)}")
n=sum(G.values()); print('disagreements',n); print({k:f'{100*v/n:.1f}%' for k,v in G.items()}); print({k:f'{100*v/n:.1f}%' for k,v in G2.items()}); print({k:f'{100*v/n:.1f}%' for k,v in G3.items()})
