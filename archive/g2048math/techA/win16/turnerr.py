# turnerr.py: the lost games whose turn move is under the best depth-6 survival by more than 0.02: who chose it, the sizes, and whether
# the survival-best move stays in the chooser's frame (arrangement of tiles >= 64 on its list, content half-sum <= 80, after some spawn).
import collections, sys, numpy as np
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from g import *
from arr_sym import canon
TAB={'0':'sq8y','1':'uni8q','2':'st11k','3':'uni6x','4':'st13c','5':'st12i','none':'none'}
def blkdir(t):
    import os; z=f'/mnt/steamlibrary/g2048math/blkz/{t}'; return z if os.path.exists(z+'/.done') else f'/mnt/steamlibrary/g2048math/blk/{t}'
LIST={t:set(int(x) for x in canon(np.fromfile(blkdir(t)+'/arr.bin','<u8'))) for t in ('st11k','st12i','st13c','uni6x')}
G={'st11k':6,'st12i':6,'st13c':6,'uni6x':6}; CAP={'st11k':31232,'st12i':29184,'st13c':25088,'uni6x':32848}
def arrg(b,g): return sum(((b>>(4*i))&15)<<(4*i) for i in range(16) if ((b>>(4*i))&15)>=g)
def cn(x): return int(canon(np.array([x],dtype=np.uint64))[0])
def inf(b,t): return tsum(b)<=CAP[t] and cn(arrg(b,G[t])) in LIST[t] and sum(1<<v for v in cells(b) if 0<v<G[t])//2<=80
def stays(a,t):
    c=cells(a); sp=[a|(v<<(4*i)) for i in range(16) if c[i]==0 for v in (1,2)]
    return sum(inf(x,t) for x in sp)/max(1,len(sp))
S={}; A={}
for l in open('tail_L.s6'):
    p=l.split(); S[(p[1],int(p[2]))]=(int(p[0],16),int(p[3]),p[4],[float(x) for x in p[6:10]],float(p[11]))
for l in open('tail_L.adv'):
    p=l.split(); A[(p[1],int(p[2]))]=(TAB[p[6]],p[7])
C=collections.Counter(); ex=[]
for l in open('turns_L.txt'):
    p=l.split(); g,kt=p[0],p[1]
    if kt=='None': continue
    kt=int(kt); b,s,pl,q,best=S[(g,kt)]; d=NAMES.index(pl)
    if q[d]>=best-0.02: continue
    t,m=A[(g,kt)]; bd=max(range(4),key=lambda j:q[j]); gap=best-q[d]
    if t=='none': key=('no table',)
    else:
        fr=stays(mv(b,bd),t) if t in LIST else None
        key=(t,'one move' if len(m)==1 else 'several','best move in the frame' if fr and fr>0 else 'best move LEAVES the frame')
    C[key]+=1; ex.append((g,kt,s,t,m,pl,round(q[d],3),NAMES[bd],round(best,3),key[-1],grid(b).replace('\n',' / ')))
for k,v in C.most_common(): print('  ',k,v)
gaps=sorted(e[8]-e[6] for e in ex); print('gap (best minus played S6): median %.3f, quartiles %.3f %.3f'%(gaps[len(gaps)//2],gaps[len(gaps)//4],gaps[3*len(gaps)//4]))
for e in ex[:14]: print('   ',e[:10]); print('      ',e[10])
