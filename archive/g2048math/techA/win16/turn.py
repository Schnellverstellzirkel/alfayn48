# turn.py: per lost game, the turn (the last board of the last 40 whose best move has depth-6 survival >= 0.9), what followed it,
# the depth-6 errors (played move under the best by more than 0.02) and who chose them (the first advising table's mask).
import collections, sys
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from g import *
TAB={'0':'sq8y','1':'uni8q','2':'st11k','3':'uni6x','4':'st13c','5':'st12i','none':'none'}
S=collections.defaultdict(dict); A={}
for l in open('tail_L.s6'):
    p=l.split(); gid=p[1]; k=int(p[2]); q=[float(x) for x in p[6:10]]; S[gid][k]=(int(p[0],16),int(p[3]),p[4],q,float(p[11]))
for l in open('tail_L.adv'):
    p=l.split(); A[(p[1],int(p[2]))]=(TAB[p[6]],p[7])
def who(gid,k,pl):
    t,m=A[(gid,k)]
    if t=='none': return 'no table'
    if pl not in m: return t+' outside'
    return t+(' one move' if len(m)==1 else ' several')
C=collections.Counter(); E=collections.Counter(); rows=[]
for gid,d in S.items():
    ks=sorted(d); good=[k for k in ks if d[k][4]>=0.9 and d[k][2]!='?']
    kt=good[-1] if good else None
    errs=[(k,d[k]) for k in ks if d[k][2]!='?' and d[k][3][NAMES.index(d[k][2])]<d[k][4]-0.02]
    for k,x in errs: E[(who(gid,k,x[2]),'after the turn' if kt is not None and k>kt else 'at or before the turn')]+=1
    if kt is None: C['no board of the last 40 at 0.9']+=1; rows.append((gid,None,None,None,len(errs))); continue
    b,s,pl,q,best=d[kt]; qp=q[NAMES.index(pl)]; nxt=d.get(kt+1)
    kind='turn move under the best by more than 0.02 (move)' if qp<best-0.02 else 'turn move at the best, the spawn after it fell (spawn)'
    C[(kind, 'turn in the last 6' if kt>=-6 else 'turn 7 to 39 before the end')]+=1
    rows.append((gid,kt,s,who(gid,kt,pl),len(errs)))
for k,v in sorted(C.items(),key=str): print('  ',k,v)
print('depth-6 errors in the last 40 moves (played under the best by > 0.02), by chooser:')
for k,v in E.most_common(): print('  ',k,v)
open('turns_L.txt','w').write(''.join(f'{g} {kt} {s} {w} {n}\n' for g,kt,s,w,n in rows))
