# cascread.py (tech A 2026-11-26): read the cascade rollouts (casc/merge_*.out against casc/wait_*.out, K 96 paired games per board of
# casc_boards.txt), merge minus wait per board, by class (forward, reverse) and by the board features of cascfeat.py: the merge move
# toward the chain wall, the pair at the tail (tail and feeder equal), the empty cells after the wait move.
import numpy as np, sys, os, collections
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/free11')
from f11lib import mv, cells
W='/mnt/steamlibrary/g2048math/techA/free11'; D=W+'/casc'; K=96
B=[l.split() for l in open(f'{W}/casc_boards.txt')]
def arm(a):
    x=[]
    for f in range(0,24000,4000):
        p=f'{D}/s5_{a}_{f}.out'
        if not os.path.exists(p): return None
        x+= [l.startswith('1') for l in open(p)]
    return np.array(x,float)
m,w=arm('merge'),arm('wait')
if m is None or w is None:
    # partial read: the chunks present in both arms (each chunk holds whole boards only when 4000 % 96 == 0, which is false: 41.67 boards a chunk), so use whole boards of the common prefix
    xs=[]
    for a in ('merge','wait'):
        x=[]
        for f in range(0,24000,4000):
            p=f'{D}/s5_{a}_{f}.out'
            if not os.path.exists(p): break
            x+=[l.startswith('1') for l in open(p)]
        xs.append(x)
    n=min(len(xs[0]),len(xs[1]))//K
    if n==0: sys.exit('no chunk is in for both arms')
    print(f'PARTIAL READ: the first {n} boards of {len(B)}'); m=np.array(xs[0][:n*K],float); w=np.array(xs[1][:n*K],float); B=B[:n]
d=(m-w).reshape(len(B),K)
def snake(b):
    c=lambda i:(b>>(4*i))&15; mi=max(range(16),key=lambda i:(c(i),-i)); r,cc=divmod(mi,4)
    if r not in (0,3) or cc not in (0,3): return list(range(16)),3,'?'
    dr=1 if r==0 else -1; dc=1 if cc==0 else -1; at=lambda x,y:x*4+y; rows=c(at(r,cc+dc))>=c(at(r+dr,cc)); p=[]
    for k in range(4):
        line=[at(r+dr*k,cc+dc*j) if rows else at(r+dr*j,cc+dc*k) for j in range(4)]
        if k%2: line=line[::-1]
        p+=line
    h=0; v=10
    for q in p[4:]:
        if c(q) and c(q)+1==v: h+=1; v=c(q)
        else: break
    return p,3+h,(('U' if r==0 else 'D') if rows else ('L' if cc==0 else 'R'))
F=[]
for x in B:
    b=int(x[1],16); p,tl,wall=snake(b); c=cells(b); ew=sum(1 for v in cells(mv(b,x[6])) if v==0)
    F.append(dict(cls=x[0],mwall=x[4]==wall,pairtail=c[p[tl]]==c[p[tl+1]] if tl+1<16 else False,ew3=ew<=3,pair=int(x[8])))
def show(lab,sel):
    s=np.array(sel)
    if s.sum()==0: return
    x=d[s].ravel(); print(f'   {lab:58s} {s.sum():4d} boards  merge minus wait {x.mean():+.4f} +- {x.std(ddof=1)/np.sqrt(len(x)):.4f}')
print(f'merge arm {m.mean():.4f}, wait arm {w.mean():.4f} over {len(m)} games each')
for cl in ('forward','reverse'):
    print('==',cl); I=[f['cls']==cl for f in F]; show('all',I)
    show('merge toward the wall',[a and f['mwall'] for a,f in zip(I,F)]); show('wait toward the wall',[a and not f['mwall'] for a,f in zip(I,F)])
    show('pair at the tail',[a and f['pairtail'] for a,f in zip(I,F)]); show('pair off the tail',[a and not f['pairtail'] for a,f in zip(I,F)])
    show('merge toward the wall, pair at the tail',[a and f['mwall'] and f['pairtail'] for a,f in zip(I,F)])
    show('merge toward the wall, pair at the tail, wait leaves 3 or fewer',[a and f['mwall'] and f['pairtail'] and f['ew3'] for a,f in zip(I,F)])
    for pv in (64,128,256,512): show(f'pair {pv}',[a and f['pair']==pv for a,f in zip(I,F)])
print('== every board: gate "merge toward the wall and pair at the tail"')
show('gate holds',[f['mwall'] and f['pairtail'] for f in F]); show('gate fails',[not (f['mwall'] and f['pairtail']) for f in F])
mm=d.mean(1); o=np.argsort(-mm)
print('boards where merging gains most:'); [print('  ',' '.join(B[j][:8]),f'{mm[j]:+.3f}') for j in o[:8]]
print('boards where waiting gains most:'); [print('  ',' '.join(B[j][:8]),f'{mm[j]:+.3f}') for j in o[-8:]]
